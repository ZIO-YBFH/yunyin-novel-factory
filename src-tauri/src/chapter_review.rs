use crate::{
    keyring_store::SystemKeyringVault,
    model_binding_store::ModelBindingStore,
    novel_design::{NovelDesign, NovelDesignStore},
    novel_outline::{NovelOutline, NovelOutlineStore},
    novel_setting::{NovelSetting, NovelSettingStore},
    openai_compatible::{send_chat_completion, ChatCompletionRequest, OutputTokenParamMode},
    project_store::{Project, ProjectStore, StoreError},
    provider_store::{ProviderStore, ProviderStoreError},
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};
use thiserror::Error;

const REVIEW_STATUS: &str = "review";
const CHAPTER_REVIEW_MODULE: &str = "chapter_review";
const DEFAULT_REVIEW_TIMEOUT_SECONDS: u32 = 120;

#[derive(Debug, Error)]
pub enum ChapterReviewError {
    #[error("请先打开项目。")]
    ProjectRequired,
    #[error("章节号必须是正整数。")]
    InvalidChapterNumber,
    #[error("缺少对应章节草稿 Markdown。")]
    DraftMarkdownRequired,
    #[error("缺少对应章节草稿 JSON。")]
    DraftMetadataRequired,
    #[error("请先完成并保存小说设计。")]
    NovelDesignRequired,
    #[error("请先完成并保存项目设定。")]
    NovelSettingRequired,
    #[error("请先完成并保存大纲蓝图。")]
    NovelOutlineRequired,
    #[error("Provider 没有 API Key，请先在 API 设置中保存 API Key。")]
    MissingApiKey,
    #[error("系统凭据服务不可用，无法安全读取 API Key。")]
    KeyringUnavailable,
    #[error("模型返回空内容。")]
    EmptyResponse,
    #[error("模型返回格式无法解析，请重试或调整输入。")]
    ParseFailed,
    #[error("项目错误: {0}")]
    ProjectStore(#[from] StoreError),
    #[error("Provider 错误: {0}")]
    ProviderStore(#[from] ProviderStoreError),
    #[error("模块绑定错误: {0}")]
    ModelBinding(String),
    #[error("小说设计读取错误: {0}")]
    NovelDesignRead(String),
    #[error("项目设定读取错误: {0}")]
    NovelSettingRead(String),
    #[error("大纲蓝图读取错误: {0}")]
    NovelOutlineRead(String),
    #[error("{0}")]
    ApiRequest(String),
    #[error("文件保存失败: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON 错误: {0}")]
    Json(#[from] serde_json::Error),
}

pub type ChapterReviewResult<T> = Result<T, ChapterReviewError>;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ChapterReviewMode {
    Standard,
    Conservative,
}

impl Default for ChapterReviewMode {
    fn default() -> Self {
        Self::Standard
    }
}

impl ChapterReviewMode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Conservative => "conservative",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct ChapterReview {
    pub chapter_number: i64,
    pub title: String,
    pub source_draft_file: String,
    pub review_mode: String,
    pub status: String,
    pub overall_result: String,
    pub summary: String,
    pub continuity_issues: String,
    pub character_issues: String,
    pub plot_issues: String,
    pub pacing_issues: String,
    pub style_issues: String,
    pub logic_issues: String,
    pub forbidden_issues: String,
    pub outline_alignment: String,
    pub revision_suggestions: String,
    pub positive_notes: String,
    pub reviewed_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveChapterReviewInput {
    pub project_id: String,
    pub review: ChapterReview,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateChapterReviewInput {
    pub project_id: String,
    pub chapter_number: i64,
    #[serde(default)]
    pub review_mode: ChapterReviewMode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChapterReviewGenerationResult {
    pub review: Option<ChapterReview>,
    pub raw_response: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChapterDraftMetadata {
    chapter_number: i64,
    title: String,
    target_words: i64,
    user_requirement: String,
    generation_mode: String,
    status: String,
    content_file: String,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, Clone)]
struct ChapterReviewSource {
    project: Project,
    design: NovelDesign,
    setting: NovelSetting,
    outline: NovelOutline,
    draft_metadata: ChapterDraftMetadata,
    draft_content: String,
    source_draft_file: String,
}

pub struct ChapterReviewStore {
    data_root: PathBuf,
}

impl ChapterReviewStore {
    pub fn new(data_root: impl AsRef<Path>) -> Self {
        Self {
            data_root: data_root.as_ref().to_path_buf(),
        }
    }

    pub fn save_chapter_review(
        &self,
        input: SaveChapterReviewInput,
    ) -> ChapterReviewResult<ChapterReview> {
        let project_id = input.project_id.trim();
        if project_id.is_empty() {
            return Err(ChapterReviewError::ProjectRequired);
        }
        let source =
            load_chapter_review_source(&self.data_root, project_id, input.review.chapter_number)?;
        let stem = chapter_file_stem(input.review.chapter_number)?;
        let mut review = input.review;
        review.chapter_number = source.draft_metadata.chapter_number;
        review.title = if review.title.trim().is_empty() {
            source.draft_metadata.title
        } else {
            review.title.trim().to_string()
        };
        review.source_draft_file = source.source_draft_file;
        review.review_mode = normalize_review_mode_label(&review.review_mode);
        review.status = REVIEW_STATUS.to_string();
        review.reviewed_at = Utc::now().to_rfc3339();

        let review_path = source
            .project
            .root_path
            .join("drafts")
            .join(format!("{stem}.review.json"));
        fs::write(
            review_path,
            format!("{}\n", serde_json::to_string_pretty(&review)?),
        )?;

        Ok(review)
    }

    pub fn get_chapter_review(
        &self,
        project_id: &str,
        chapter_number: i64,
    ) -> ChapterReviewResult<Option<ChapterReview>> {
        let project_id = project_id.trim();
        if project_id.is_empty() {
            return Err(ChapterReviewError::ProjectRequired);
        }
        let source = load_chapter_review_source(&self.data_root, project_id, chapter_number)?;
        let stem = chapter_file_stem(chapter_number)?;
        let review_path = source
            .project
            .root_path
            .join("drafts")
            .join(format!("{stem}.review.json"));
        if !review_path.exists() {
            return Ok(None);
        }
        Ok(Some(serde_json::from_str(&fs::read_to_string(
            review_path,
        )?)?))
    }
}

#[tauri::command]
pub fn get_chapter_review(
    project_id: String,
    chapter_number: i64,
) -> Result<Option<ChapterReview>, String> {
    chapter_review_store()?
        .get_chapter_review(&project_id, chapter_number)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn save_chapter_review(input: SaveChapterReviewInput) -> Result<ChapterReview, String> {
    chapter_review_store()?
        .save_chapter_review(input)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn generate_chapter_review(
    input: GenerateChapterReviewInput,
) -> Result<ChapterReviewGenerationResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let data_root = ProjectStore::active_data_root().map_err(|error| error.to_string())?;
        generate_chapter_review_with_data_root(data_root, input).map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| format!("章节质检后台任务失败: {error}"))?
}

fn generate_chapter_review_with_data_root(
    data_root: PathBuf,
    input: GenerateChapterReviewInput,
) -> ChapterReviewResult<ChapterReviewGenerationResult> {
    let project_id = input.project_id.trim();
    if project_id.is_empty() {
        return Err(ChapterReviewError::ProjectRequired);
    }
    let source = load_chapter_review_source(&data_root, project_id, input.chapter_number)?;

    let binding_store = ModelBindingStore::new(&data_root)
        .map_err(|error| ChapterReviewError::ModelBinding(error.to_string()))?;
    let provider = binding_store
        .resolve_model_binding(CHAPTER_REVIEW_MODULE)
        .map_err(|error| ChapterReviewError::ModelBinding(error.to_string()))?;
    if !provider.has_api_key {
        return Err(ChapterReviewError::MissingApiKey);
    }

    let provider_store = ProviderStore::new(&data_root, SystemKeyringVault)?;
    let api_key = provider_store
        .read_api_key(&provider.provider_id)
        .map_err(|_| ChapterReviewError::KeyringUnavailable)?;

    let review_mode = input.review_mode;
    let output_token_param_mode = match review_mode {
        ChapterReviewMode::Standard => provider.output_token_param_mode,
        ChapterReviewMode::Conservative => OutputTokenParamMode::None,
    };
    let include_sampling_params = review_mode == ChapterReviewMode::Standard;
    let timeout_seconds = effective_review_timeout_seconds(provider.timeout_seconds);

    let raw_response = send_chat_completion(ChatCompletionRequest {
        provider_name: provider.name,
        base_url: provider.base_url,
        api_key,
        model: provider.model,
        system_prompt: chapter_review_system_prompt(review_mode),
        user_prompt: chapter_review_user_prompt(&source, review_mode),
        max_tokens: provider.max_output.max(1),
        output_token_param_mode,
        include_temperature: include_sampling_params,
        include_top_p: include_sampling_params,
        temperature: provider.temperature,
        top_p: provider.top_p,
        timeout_seconds,
    })
    .map_err(|error| {
        ChapterReviewError::ApiRequest(review_generation_api_error(error, timeout_seconds))
    })?;

    if raw_response.trim().is_empty() {
        return Err(ChapterReviewError::EmptyResponse);
    }

    match parse_chapter_review_json(&raw_response) {
        Ok(mut review) => {
            review.chapter_number = source.draft_metadata.chapter_number;
            if review.title.trim().is_empty() {
                review.title = source.draft_metadata.title;
            }
            review.source_draft_file = source.source_draft_file;
            review.review_mode = review_mode.as_str().to_string();
            review.status = REVIEW_STATUS.to_string();
            review.reviewed_at = Utc::now().to_rfc3339();
            Ok(ChapterReviewGenerationResult {
                review: Some(review),
                raw_response: None,
                error: None,
            })
        }
        Err(error) => Ok(ChapterReviewGenerationResult {
            review: None,
            raw_response: Some(raw_response),
            error: Some(error.to_string()),
        }),
    }
}

fn chapter_review_store() -> Result<ChapterReviewStore, String> {
    let data_root = ProjectStore::active_data_root().map_err(|error| error.to_string())?;
    Ok(ChapterReviewStore::new(data_root))
}

fn chapter_file_stem(chapter_number: i64) -> ChapterReviewResult<String> {
    if chapter_number <= 0 {
        return Err(ChapterReviewError::InvalidChapterNumber);
    }
    Ok(format!("chapter-{chapter_number:04}"))
}

fn load_chapter_review_source(
    data_root: impl AsRef<Path>,
    project_id: &str,
    chapter_number: i64,
) -> ChapterReviewResult<ChapterReviewSource> {
    let stem = chapter_file_stem(chapter_number)?;
    let data_root = data_root.as_ref();
    let project = ProjectStore::new(data_root)?.open_project(project_id)?;
    let design = require_saved_novel_design(data_root, project_id)?;
    let setting = require_saved_novel_setting(data_root, project_id)?;
    let outline = require_saved_novel_outline(data_root, project_id)?;

    let drafts_dir = project.root_path.join("drafts");
    let draft_md_path = drafts_dir.join(format!("{stem}.md"));
    let draft_json_path = drafts_dir.join(format!("{stem}.json"));
    if !draft_md_path.exists() {
        return Err(ChapterReviewError::DraftMarkdownRequired);
    }
    if !draft_json_path.exists() {
        return Err(ChapterReviewError::DraftMetadataRequired);
    }

    let draft_content = fs::read_to_string(&draft_md_path)?;
    let draft_metadata: ChapterDraftMetadata =
        serde_json::from_str(&fs::read_to_string(draft_json_path)?)?;
    Ok(ChapterReviewSource {
        project,
        design,
        setting,
        outline,
        draft_metadata,
        draft_content,
        source_draft_file: format!("{stem}.md"),
    })
}

fn require_saved_novel_design(
    data_root: impl AsRef<Path>,
    project_id: &str,
) -> ChapterReviewResult<NovelDesign> {
    NovelDesignStore::new(data_root)
        .get_novel_design(project_id)
        .map_err(|error| ChapterReviewError::NovelDesignRead(error.to_string()))?
        .ok_or(ChapterReviewError::NovelDesignRequired)
}

fn require_saved_novel_setting(
    data_root: impl AsRef<Path>,
    project_id: &str,
) -> ChapterReviewResult<NovelSetting> {
    NovelSettingStore::new(data_root)
        .get_novel_setting(project_id)
        .map_err(|error| ChapterReviewError::NovelSettingRead(error.to_string()))?
        .ok_or(ChapterReviewError::NovelSettingRequired)
}

fn require_saved_novel_outline(
    data_root: impl AsRef<Path>,
    project_id: &str,
) -> ChapterReviewResult<NovelOutline> {
    NovelOutlineStore::new(data_root)
        .get_novel_outline(project_id)
        .map_err(|error| ChapterReviewError::NovelOutlineRead(error.to_string()))?
        .ok_or(ChapterReviewError::NovelOutlineRequired)
}

fn normalize_review_mode_label(value: &str) -> String {
    match value {
        "conservative" => "conservative".to_string(),
        _ => "standard".to_string(),
    }
}

fn effective_review_timeout_seconds(timeout_seconds: u32) -> u32 {
    if timeout_seconds == 0 {
        DEFAULT_REVIEW_TIMEOUT_SECONDS
    } else {
        timeout_seconds
    }
}

fn review_generation_api_error(error: String, timeout_seconds: u32) -> String {
    if error.contains("请求超时") {
        let diagnostic = error
            .find("脱敏诊断信息：")
            .map(|index| format!("\n\n{}", &error[index..]))
            .unwrap_or_default();
        format!(
            "章节质检请求超时。当前 timeout 为 {timeout_seconds} 秒，可在 API 设置中调整为 120 或 180 秒后重试。"
        ) + &diagnostic
    } else {
        error
    }
}

fn chapter_review_system_prompt(mode: ChapterReviewMode) -> String {
    match mode {
        ChapterReviewMode::Standard => [
            "你是中文长篇网文章节质检助手。只返回 JSON 对象，不要 Markdown，不要解释。",
            "你只检查草稿，不改写正文，不生成新正文，不生成场景卡，不写正史入库结论。",
            "必须检查：本章目标、是否承接大纲方向、是否偏离小说设计、是否违背项目设定、人物是否写崩、世界规则是否破坏、开头钩子、爽点、结尾悬念、节奏、逻辑、禁止事项、是否误写成大纲/场景卡/解释说明，并给出具体修改建议和正向评价。",
            "字段必须包含：chapterNumber, title, sourceDraftFile, reviewMode, status, overallResult, summary, continuityIssues, characterIssues, plotIssues, pacingIssues, styleIssues, logicIssues, forbiddenIssues, outlineAlignment, revisionSuggestions, positiveNotes, reviewedAt。所有问题字段用字符串。",
        ]
        .join("\n"),
        ChapterReviewMode::Conservative => [
            "只返回 JSON，不要解释，不要 Markdown。",
            "检查章节草稿质量，不改写正文。每个字段短文本，优先保证 JSON 可解析。",
            "字段必须齐全：chapterNumber,title,sourceDraftFile,reviewMode,status,overallResult,summary,continuityIssues,characterIssues,plotIssues,pacingIssues,styleIssues,logicIssues,forbiddenIssues,outlineAlignment,revisionSuggestions,positiveNotes,reviewedAt。",
        ]
        .join("\n"),
    }
}

fn chapter_review_user_prompt(source: &ChapterReviewSource, mode: ChapterReviewMode) -> String {
    let scale = match mode {
        ChapterReviewMode::Standard => 1usize,
        ChapterReviewMode::Conservative => 2,
    };
    format!(
        "请质检第 {} 章草稿。只输出 JSON。\n\n项目基础信息：\n- 项目名：{}\n- 类型：{}\n- 简介：{}\n\n草稿元信息：\n- 标题：{}\n- 目标字数：{}\n- 用户创作要求：{}\n- 草稿文件：{}\n\n小说设计摘要：\n{}\n\n项目设定摘要：\n{}\n\n大纲蓝图摘要：\n{}\n\n待质检正文草稿：\n{}\n\n硬性要求：不要改写正文，不要输出正文，不要写入正史；只给结构化质检报告。",
        source.draft_metadata.chapter_number,
        compact_text(&source.project.name, 80),
        compact_text(&source.project.genre, 80),
        compact_text(&source.project.summary, 160 / scale),
        compact_text(&source.draft_metadata.title, 80),
        source.draft_metadata.target_words,
        compact_text(&source.draft_metadata.user_requirement, 300 / scale),
        source.source_draft_file,
        novel_design_brief(&source.design, scale),
        novel_setting_brief(&source.setting, scale),
        novel_outline_brief(&source.outline, scale),
        compact_text(&source.draft_content, 5000 / scale),
    )
}

fn novel_design_brief(design: &NovelDesign, scale: usize) -> String {
    [
        ("idea", design.idea.as_str(), 160usize / scale),
        ("genre", design.genre.as_str(), 80 / scale),
        ("sellingPoint", design.selling_point.as_str(), 120 / scale),
        ("readerPromise", design.reader_promise.as_str(), 120 / scale),
        ("openingHook", design.opening_hook.as_str(), 120 / scale),
        ("coreConflict", design.core_conflict.as_str(), 140 / scale),
        ("protagonist", design.protagonist.as_str(), 120 / scale),
        ("worldRules", design.world_rules.as_str(), 140 / scale),
        (
            "forbiddenRules",
            design.forbidden_rules.as_str(),
            120 / scale,
        ),
    ]
    .into_iter()
    .map(|(label, value, limit)| format!("- {label}: {}", compact_text(value, limit)))
    .collect::<Vec<_>>()
    .join("\n")
}

fn novel_setting_brief(setting: &NovelSetting, scale: usize) -> String {
    [
        (
            "worldOverview",
            setting.world_overview.as_str(),
            140usize / scale,
        ),
        ("coreRules", setting.core_rules.as_str(), 140 / scale),
        (
            "protagonistDetail",
            setting.protagonist_detail.as_str(),
            120 / scale,
        ),
        (
            "antagonistDetail",
            setting.antagonist_detail.as_str(),
            120 / scale,
        ),
        (
            "mainPlotDirection",
            setting.main_plot_direction.as_str(),
            140 / scale,
        ),
        (
            "continuityRules",
            setting.continuity_rules.as_str(),
            140 / scale,
        ),
        (
            "characterNoBreakRules",
            setting.character_no_break_rules.as_str(),
            120 / scale,
        ),
        (
            "worldNoBreakRules",
            setting.world_no_break_rules.as_str(),
            120 / scale,
        ),
        (
            "forbiddenRules",
            setting.forbidden_rules.as_str(),
            120 / scale,
        ),
    ]
    .into_iter()
    .map(|(label, value, limit)| format!("- {label}: {}", compact_text(value, limit)))
    .collect::<Vec<_>>()
    .join("\n")
}

fn novel_outline_brief(outline: &NovelOutline, scale: usize) -> String {
    [
        (
            "first30ChaptersOutline",
            outline.first30_chapters_outline.as_str(),
            180usize / scale,
        ),
        (
            "next5ChaptersDetailedOutline",
            outline.next5_chapters_detailed_outline.as_str(),
            220 / scale,
        ),
        (
            "nextChapterDirection",
            outline.next_chapter_direction.as_str(),
            160 / scale,
        ),
        (
            "keyPayoffPlan",
            outline.key_payoff_plan.as_str(),
            120 / scale,
        ),
        (
            "foreshadowingPlan",
            outline.foreshadowing_plan.as_str(),
            120 / scale,
        ),
        (
            "continuityConstraints",
            outline.continuity_constraints.as_str(),
            140 / scale,
        ),
        (
            "blueprintSummaryForWriting",
            outline.blueprint_summary_for_writing.as_str(),
            140 / scale,
        ),
    ]
    .into_iter()
    .map(|(label, value, limit)| format!("- {label}: {}", compact_text(value, limit)))
    .collect::<Vec<_>>()
    .join("\n")
}

fn compact_text(value: &str, max_chars: usize) -> String {
    let normalized = value.split_whitespace().collect::<Vec<_>>().join(" ");
    let normalized = normalized.trim();
    if normalized.is_empty() {
        return "未填写".to_string();
    }
    if normalized.chars().count() <= max_chars {
        return normalized.to_string();
    }

    let mut truncated = normalized.chars().take(max_chars).collect::<String>();
    truncated.push_str("...");
    truncated
}

fn parse_chapter_review_json(text: &str) -> ChapterReviewResult<ChapterReview> {
    if let Ok(review) = serde_json::from_str::<ChapterReview>(text.trim()) {
        return Ok(review);
    }

    if let Some(block) = extract_json_code_block(text) {
        if let Ok(review) = serde_json::from_str::<ChapterReview>(&block) {
            return Ok(review);
        }
    }

    if let Some(object) = extract_first_json_object(text) {
        if let Ok(review) = serde_json::from_str::<ChapterReview>(&object) {
            return Ok(review);
        }
    }

    Err(ChapterReviewError::ParseFailed)
}

fn extract_json_code_block(text: &str) -> Option<String> {
    let start = text.find("```json").or_else(|| text.find("```JSON"))?;
    let after_start = &text[start..];
    let content_start = after_start.find('\n').map(|index| start + index + 1)?;
    let rest = &text[content_start..];
    let end = rest.find("```")?;
    Some(rest[..end].trim().to_string())
}

fn extract_first_json_object(text: &str) -> Option<String> {
    let start = text.find('{')?;
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escape_next = false;

    for (offset, character) in text[start..].char_indices() {
        if escape_next {
            escape_next = false;
            continue;
        }

        if in_string {
            match character {
                '\\' => escape_next = true,
                '"' => in_string = false,
                _ => {}
            }
            continue;
        }

        match character {
            '"' => in_string = true,
            '{' => depth += 1,
            '}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    let end = start + offset + character.len_utf8();
                    return Some(text[start..end].trim().to_string());
                }
            }
            _ => {}
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        chapter_draft::{ChapterDraft, ChapterDraftStore, SaveChapterDraftInput},
        novel_design::{NovelDesign, NovelDesignStore},
        novel_outline::{NovelOutline, NovelOutlineStore},
        novel_setting::{NovelSetting, NovelSettingStore},
        project_store::{CreateProjectInput, ProjectStore},
    };

    fn sample_review() -> ChapterReview {
        ChapterReview {
            chapter_number: 1,
            title: "第一章 裂缝事故".to_string(),
            source_draft_file: "chapter-0001.md".to_string(),
            review_mode: "standard".to_string(),
            status: "review".to_string(),
            overall_result: "可修改后继续推进。".to_string(),
            summary: "本章完成开篇事故与主角出手。".to_string(),
            continuity_issues: "暂无明显连续性问题。".to_string(),
            character_issues: "主角动机需要再明确。".to_string(),
            plot_issues: "冲突成立。".to_string(),
            pacing_issues: "中段略慢。".to_string(),
            style_issues: "文风基本统一。".to_string(),
            logic_issues: "代价机制需要补一句。".to_string(),
            forbidden_issues: "未出现禁止事项。".to_string(),
            outline_alignment: "承接下一章方向。".to_string(),
            revision_suggestions: "强化开头钩子，压缩说明。".to_string(),
            positive_notes: "爽点清晰，结尾有悬念。".to_string(),
            reviewed_at: String::new(),
        }
    }

    fn sample_draft() -> ChapterDraft {
        ChapterDraft {
            chapter_number: 1,
            title: "第一章 裂缝事故".to_string(),
            target_words: 2500,
            user_requirement: "强化开篇钩子。".to_string(),
            generation_mode: "standard".to_string(),
            status: "draft".to_string(),
            content_file: "chapter-0001.md".to_string(),
            content: "# 第一章 裂缝事故\n\n裂天城的清晨被一声碎响劈开。".to_string(),
            created_at: String::new(),
            updated_at: String::new(),
        }
    }

    fn sample_design() -> NovelDesign {
        NovelDesign {
            idea: "少年补天".to_string(),
            genre: "玄幻".to_string(),
            selling_point: "用记忆修补天幕。".to_string(),
            ..NovelDesign::default()
        }
    }

    fn sample_setting() -> NovelSetting {
        NovelSetting {
            design_source_summary: "少年补天。".to_string(),
            world_overview: "天幕破碎，符师修补世界。".to_string(),
            core_rules: "补天必须消耗记忆。".to_string(),
            protagonist_detail: "底层符师。".to_string(),
            antagonist_detail: "天工世家。".to_string(),
            supporting_characters: "失忆医师。".to_string(),
            factions: "符师盟。".to_string(),
            key_locations: "裂天城。".to_string(),
            opening_situation: "裂缝事故爆发。".to_string(),
            main_plot_direction: "寻找补天真相。".to_string(),
            relationship_dynamics: "同伴互救。".to_string(),
            style_guide: "节奏清晰。".to_string(),
            continuity_rules: "规则必须有代价。".to_string(),
            character_no_break_rules: "主角不能无故冷血。".to_string(),
            world_no_break_rules: "不能无代价升级。".to_string(),
            forbidden_rules: "不要写成大纲。".to_string(),
            updated_at: String::new(),
        }
    }

    fn sample_outline() -> NovelOutline {
        NovelOutline {
            design_source_summary: "少年补天。".to_string(),
            setting_source_summary: "符师世界。".to_string(),
            whole_book_mainline: "主角寻找补天真相。".to_string(),
            volume_structure: "第一阶段裂天城。".to_string(),
            first30_chapters_outline: "前 30 章建立危机。".to_string(),
            next5_chapters_detailed_outline: "第一章裂缝事故。".to_string(),
            next_chapter_direction: "写裂天城底层事故。".to_string(),
            key_payoff_plan: "低阶符纹救人。".to_string(),
            foreshadowing_plan: "遗忘河伏笔。".to_string(),
            conflict_escalation_path: "从个人生存到城市危机。".to_string(),
            continuity_constraints: "补天必须消耗记忆。".to_string(),
            blueprint_summary_for_writing: "围绕裂缝和代价推进。".to_string(),
            generation_mode: "standard".to_string(),
            updated_at: String::new(),
            ..NovelOutline::default()
        }
    }

    #[test]
    fn save_review_writes_only_review_file_and_preserves_draft_and_project_files() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let project_store = ProjectStore::new(temp_dir.path()).expect("project store");
        let project = project_store
            .create_project(CreateProjectInput {
                name: "质检测试项目".to_string(),
                genre: "玄幻".to_string(),
                summary: "测试".to_string(),
            })
            .expect("create project");
        NovelDesignStore::new(temp_dir.path())
            .save_novel_design(&project.id, sample_design())
            .expect("save design");
        NovelSettingStore::new(temp_dir.path())
            .save_novel_setting(&project.id, sample_setting())
            .expect("save setting");
        NovelOutlineStore::new(temp_dir.path())
            .save_novel_outline(&project.id, sample_outline())
            .expect("save outline");
        ChapterDraftStore::new(temp_dir.path())
            .save_chapter_draft(SaveChapterDraftInput {
                project_id: project.id.clone(),
                draft: sample_draft(),
                overwrite: false,
            })
            .expect("save draft");

        let draft_md_path = project.root_path.join("drafts").join("chapter-0001.md");
        let draft_json_path = project.root_path.join("drafts").join("chapter-0001.json");
        let bible_path = project.root_path.join("novel-bible.md");
        let project_json_path = project.root_path.join("project.json");
        let memory_path = project.root_path.join("memory").join("characters.json");
        let draft_md_before = fs::read_to_string(&draft_md_path).expect("draft md before");
        let draft_json_before = fs::read_to_string(&draft_json_path).expect("draft json before");
        let bible_before = fs::read_to_string(&bible_path).expect("bible before");
        let project_json_before = fs::read_to_string(&project_json_path).expect("project before");
        let memory_before = fs::read_to_string(&memory_path).expect("memory before");

        let store = ChapterReviewStore::new(temp_dir.path());
        let saved = store
            .save_chapter_review(SaveChapterReviewInput {
                project_id: project.id.clone(),
                review: sample_review(),
            })
            .expect("save review");

        assert_eq!(saved.status, REVIEW_STATUS);
        assert_eq!(saved.source_draft_file, "chapter-0001.md");
        assert!(!saved.reviewed_at.is_empty());
        let review_path = project
            .root_path
            .join("drafts")
            .join("chapter-0001.review.json");
        assert!(review_path.exists());
        let review_json = fs::read_to_string(review_path).expect("review json");
        assert!(review_json.contains("\"status\": \"review\""));
        assert!(review_json.contains("\"sourceDraftFile\": \"chapter-0001.md\""));
        assert!(!review_json.contains("sk-"));

        assert_eq!(
            fs::read_to_string(draft_md_path).expect("draft md after"),
            draft_md_before
        );
        assert_eq!(
            fs::read_to_string(draft_json_path).expect("draft json after"),
            draft_json_before
        );
        assert_eq!(
            fs::read_to_string(bible_path).expect("bible after"),
            bible_before
        );
        assert_eq!(
            fs::read_to_string(project_json_path).expect("project after"),
            project_json_before
        );
        assert_eq!(
            fs::read_to_string(memory_path).expect("memory after"),
            memory_before
        );
        assert!(!project
            .root_path
            .join("chapters")
            .join("chapter-0001.md")
            .exists());
    }
}
