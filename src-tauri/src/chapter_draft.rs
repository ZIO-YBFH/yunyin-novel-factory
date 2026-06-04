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

const SINGLE_CHAPTER_WRITING_MODULE: &str = "single_chapter_writing";
const DRAFT_STATUS: &str = "draft";
const DEFAULT_CHAPTER_TIMEOUT_SECONDS: u32 = 120;

#[derive(Debug, Error)]
pub enum ChapterDraftError {
    #[error("请先打开项目。")]
    ProjectRequired,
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
    #[error("章节号必须是正整数。")]
    InvalidChapterNumber,
    #[error("目标字数必须是正整数。")]
    InvalidTargetWords,
    #[error("模型返回空正文，请重试或调整输入。")]
    EmptyContent,
    #[error("同章节草稿已存在，需要确认覆盖。")]
    DraftAlreadyExists,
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

pub type ChapterDraftResult<T> = Result<T, ChapterDraftError>;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ChapterGenerationMode {
    Standard,
    Conservative,
}

impl Default for ChapterGenerationMode {
    fn default() -> Self {
        Self::Standard
    }
}

impl ChapterGenerationMode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Conservative => "conservative",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct ChapterDraft {
    pub chapter_number: i64,
    pub title: String,
    pub target_words: i64,
    pub user_requirement: String,
    pub generation_mode: String,
    pub status: String,
    pub content_file: String,
    pub content: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateChapterDraftInput {
    pub project_id: String,
    pub chapter_number: i64,
    pub title: String,
    pub target_words: i64,
    pub requirement: String,
    #[serde(default)]
    pub generation_mode: ChapterGenerationMode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveChapterDraftInput {
    pub project_id: String,
    pub draft: ChapterDraft,
    #[serde(default)]
    pub overwrite: bool,
}

pub struct ChapterDraftStore {
    data_root: PathBuf,
}

impl ChapterDraftStore {
    pub fn new(data_root: impl AsRef<Path>) -> Self {
        Self {
            data_root: data_root.as_ref().to_path_buf(),
        }
    }

    pub fn get_chapter_draft(
        &self,
        project_id: &str,
        chapter_number: i64,
    ) -> ChapterDraftResult<Option<ChapterDraft>> {
        if project_id.trim().is_empty() {
            return Err(ChapterDraftError::ProjectRequired);
        }
        let stem = chapter_file_stem(chapter_number)?;
        let project = ProjectStore::new(&self.data_root)?.open_project(project_id)?;
        let drafts_dir = project.root_path.join("drafts");
        let metadata_path = drafts_dir.join(format!("{stem}.json"));
        let content_path = drafts_dir.join(format!("{stem}.md"));

        if !metadata_path.exists() && !content_path.exists() {
            return Ok(None);
        }

        let metadata: ChapterDraftMetadata =
            serde_json::from_str(&fs::read_to_string(metadata_path)?)?;
        let content = fs::read_to_string(content_path)?;
        Ok(Some(ChapterDraft {
            chapter_number,
            title: metadata.title,
            target_words: metadata.target_words,
            user_requirement: metadata.user_requirement,
            generation_mode: metadata.generation_mode,
            status: DRAFT_STATUS.to_string(),
            content_file: format!("{stem}.md"),
            content,
            created_at: metadata.created_at,
            updated_at: metadata.updated_at,
        }))
    }

    pub fn save_chapter_draft(
        &self,
        input: SaveChapterDraftInput,
    ) -> ChapterDraftResult<ChapterDraft> {
        let project_id = input.project_id.trim();
        if project_id.is_empty() {
            return Err(ChapterDraftError::ProjectRequired);
        }
        validate_positive(
            input.draft.chapter_number,
            ChapterDraftError::InvalidChapterNumber,
        )?;
        validate_positive(
            input.draft.target_words,
            ChapterDraftError::InvalidTargetWords,
        )?;
        let content = normalize_non_empty_content(&input.draft.content)?;

        let project = ProjectStore::new(&self.data_root)?.open_project(project_id)?;
        require_saved_novel_design(&self.data_root, project_id)?;
        require_saved_novel_setting(&self.data_root, project_id)?;
        require_saved_novel_outline(&self.data_root, project_id)?;

        let stem = chapter_file_stem(input.draft.chapter_number)?;
        let drafts_dir = project.root_path.join("drafts");
        fs::create_dir_all(&drafts_dir)?;
        let metadata_path = drafts_dir.join(format!("{stem}.json"));
        let content_path = drafts_dir.join(format!("{stem}.md"));
        let draft_exists = metadata_path.exists() || content_path.exists();
        if draft_exists && !input.overwrite {
            return Err(ChapterDraftError::DraftAlreadyExists);
        }

        let now = Utc::now().to_rfc3339();
        let created_at = if input.overwrite && metadata_path.exists() {
            existing_created_at(&metadata_path).unwrap_or_else(|| now.clone())
        } else {
            now.clone()
        };

        let draft = ChapterDraft {
            chapter_number: input.draft.chapter_number,
            title: input.draft.title.trim().to_string(),
            target_words: input.draft.target_words,
            user_requirement: input.draft.user_requirement.trim().to_string(),
            generation_mode: normalize_generation_mode_label(&input.draft.generation_mode),
            status: DRAFT_STATUS.to_string(),
            content_file: format!("{stem}.md"),
            content,
            created_at,
            updated_at: now,
        };
        let metadata = ChapterDraftMetadata::from(&draft);

        fs::write(&content_path, format!("{}\n", draft.content.trim_end()))?;
        fs::write(
            metadata_path,
            format!("{}\n", serde_json::to_string_pretty(&metadata)?),
        )?;

        Ok(draft)
    }
}

#[tauri::command]
pub fn get_chapter_draft(
    project_id: String,
    chapter_number: i64,
) -> Result<Option<ChapterDraft>, String> {
    chapter_draft_store()?
        .get_chapter_draft(&project_id, chapter_number)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn save_chapter_draft(input: SaveChapterDraftInput) -> Result<ChapterDraft, String> {
    chapter_draft_store()?
        .save_chapter_draft(input)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn generate_chapter_draft(
    input: GenerateChapterDraftInput,
) -> Result<ChapterDraft, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let data_root = ProjectStore::active_data_root().map_err(|error| error.to_string())?;
        generate_chapter_draft_with_data_root(data_root, input).map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| format!("单章草稿生成后台任务失败: {error}"))?
}

fn generate_chapter_draft_with_data_root(
    data_root: PathBuf,
    input: GenerateChapterDraftInput,
) -> ChapterDraftResult<ChapterDraft> {
    let project_id = input.project_id.trim();
    if project_id.is_empty() {
        return Err(ChapterDraftError::ProjectRequired);
    }
    validate_positive(
        input.chapter_number,
        ChapterDraftError::InvalidChapterNumber,
    )?;
    validate_positive(input.target_words, ChapterDraftError::InvalidTargetWords)?;

    let project = ProjectStore::new(&data_root)?.open_project(project_id)?;
    let design = require_saved_novel_design(&data_root, project_id)?;
    let setting = require_saved_novel_setting(&data_root, project_id)?;
    let outline = require_saved_novel_outline(&data_root, project_id)?;

    let binding_store = ModelBindingStore::new(&data_root)
        .map_err(|error| ChapterDraftError::ModelBinding(error.to_string()))?;
    let provider = binding_store
        .resolve_model_binding(SINGLE_CHAPTER_WRITING_MODULE)
        .map_err(|error| ChapterDraftError::ModelBinding(error.to_string()))?;
    if !provider.has_api_key {
        return Err(ChapterDraftError::MissingApiKey);
    }

    let provider_store = ProviderStore::new(&data_root, SystemKeyringVault)?;
    let api_key = provider_store
        .read_api_key(&provider.provider_id)
        .map_err(|_| ChapterDraftError::KeyringUnavailable)?;

    let timeout_seconds = effective_chapter_timeout_seconds(provider.timeout_seconds);
    let generation_mode = input.generation_mode;
    let output_token_param_mode = match generation_mode {
        ChapterGenerationMode::Standard => provider.output_token_param_mode,
        ChapterGenerationMode::Conservative => OutputTokenParamMode::None,
    };
    let include_sampling_params = generation_mode == ChapterGenerationMode::Standard;

    let raw_response = send_chat_completion(ChatCompletionRequest {
        provider_name: provider.name,
        base_url: provider.base_url,
        api_key,
        model: provider.model,
        system_prompt: chapter_draft_system_prompt(generation_mode),
        user_prompt: chapter_draft_user_prompt(&project, &design, &setting, &outline, &input),
        max_tokens: provider.max_output.max(1),
        output_token_param_mode,
        include_temperature: include_sampling_params,
        include_top_p: include_sampling_params,
        temperature: provider.temperature,
        top_p: provider.top_p,
        timeout_seconds,
    })
    .map_err(|error| {
        ChapterDraftError::ApiRequest(chapter_generation_api_error(error, timeout_seconds))
    })?;

    let content = clean_chapter_markdown(&raw_response)?;
    let stem = chapter_file_stem(input.chapter_number)?;
    let now = Utc::now().to_rfc3339();
    Ok(ChapterDraft {
        chapter_number: input.chapter_number,
        title: input.title.trim().to_string(),
        target_words: input.target_words,
        user_requirement: input.requirement.trim().to_string(),
        generation_mode: generation_mode.as_str().to_string(),
        status: DRAFT_STATUS.to_string(),
        content_file: format!("{stem}.md"),
        content,
        created_at: now.clone(),
        updated_at: now,
    })
}

impl From<&ChapterDraft> for ChapterDraftMetadata {
    fn from(draft: &ChapterDraft) -> Self {
        Self {
            chapter_number: draft.chapter_number,
            title: draft.title.clone(),
            target_words: draft.target_words,
            user_requirement: draft.user_requirement.clone(),
            generation_mode: draft.generation_mode.clone(),
            status: DRAFT_STATUS.to_string(),
            content_file: draft.content_file.clone(),
            created_at: draft.created_at.clone(),
            updated_at: draft.updated_at.clone(),
        }
    }
}

fn chapter_draft_store() -> Result<ChapterDraftStore, String> {
    let data_root = ProjectStore::active_data_root().map_err(|error| error.to_string())?;
    Ok(ChapterDraftStore::new(data_root))
}

fn require_saved_novel_design(
    data_root: impl AsRef<Path>,
    project_id: &str,
) -> ChapterDraftResult<NovelDesign> {
    NovelDesignStore::new(data_root)
        .get_novel_design(project_id)
        .map_err(|error| ChapterDraftError::NovelDesignRead(error.to_string()))?
        .ok_or(ChapterDraftError::NovelDesignRequired)
}

fn require_saved_novel_setting(
    data_root: impl AsRef<Path>,
    project_id: &str,
) -> ChapterDraftResult<NovelSetting> {
    NovelSettingStore::new(data_root)
        .get_novel_setting(project_id)
        .map_err(|error| ChapterDraftError::NovelSettingRead(error.to_string()))?
        .ok_or(ChapterDraftError::NovelSettingRequired)
}

fn require_saved_novel_outline(
    data_root: impl AsRef<Path>,
    project_id: &str,
) -> ChapterDraftResult<NovelOutline> {
    NovelOutlineStore::new(data_root)
        .get_novel_outline(project_id)
        .map_err(|error| ChapterDraftError::NovelOutlineRead(error.to_string()))?
        .ok_or(ChapterDraftError::NovelOutlineRequired)
}

fn validate_positive(value: i64, error: ChapterDraftError) -> ChapterDraftResult<()> {
    if value <= 0 {
        Err(error)
    } else {
        Ok(())
    }
}

fn chapter_file_stem(chapter_number: i64) -> ChapterDraftResult<String> {
    if chapter_number <= 0 {
        return Err(ChapterDraftError::InvalidChapterNumber);
    }
    Ok(format!("chapter-{chapter_number:04}"))
}

fn normalize_non_empty_content(content: &str) -> ChapterDraftResult<String> {
    let content = content.trim();
    if content.is_empty() {
        Err(ChapterDraftError::EmptyContent)
    } else {
        Ok(content.to_string())
    }
}

fn clean_chapter_markdown(text: &str) -> ChapterDraftResult<String> {
    let text = text.trim();
    if text.is_empty() {
        return Err(ChapterDraftError::EmptyContent);
    }

    if let Some(block) = extract_markdown_code_block(text) {
        return normalize_non_empty_content(&block);
    }

    normalize_non_empty_content(text)
}

fn extract_markdown_code_block(text: &str) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    let start = lower
        .find("```markdown")
        .or_else(|| lower.find("```md"))
        .or_else(|| {
            if lower.trim_start().starts_with("```") {
                lower.find("```")
            } else {
                None
            }
        })?;
    let after_start = &text[start..];
    let content_start = after_start.find('\n').map(|index| start + index + 1)?;
    let rest = &text[content_start..];
    let end = rest.find("```")?;
    Some(rest[..end].trim().to_string())
}

fn existing_created_at(metadata_path: &Path) -> Option<String> {
    fs::read_to_string(metadata_path)
        .ok()
        .and_then(|content| serde_json::from_str::<ChapterDraftMetadata>(&content).ok())
        .map(|metadata| metadata.created_at)
        .filter(|value| !value.trim().is_empty())
}

fn normalize_generation_mode_label(value: &str) -> String {
    match value {
        "conservative" => "conservative".to_string(),
        _ => "standard".to_string(),
    }
}

fn effective_chapter_timeout_seconds(timeout_seconds: u32) -> u32 {
    if timeout_seconds == 0 {
        DEFAULT_CHAPTER_TIMEOUT_SECONDS
    } else {
        timeout_seconds
    }
}

fn chapter_generation_api_error(error: String, timeout_seconds: u32) -> String {
    if error.contains("请求超时") {
        let diagnostic = error
            .find("脱敏诊断信息：")
            .map(|index| format!("\n\n{}", &error[index..]))
            .unwrap_or_default();
        format!(
            "单章草稿生成请求超时。当前 timeout 为 {timeout_seconds} 秒，可在 API 设置中调整为 120 或 180 秒后重试。"
        ) + &diagnostic
    } else {
        error
    }
}

fn chapter_draft_system_prompt(mode: ChapterGenerationMode) -> String {
    match mode {
        ChapterGenerationMode::Standard => [
            "你是中文长篇网文单章正文写作助手。",
            "只返回本章 Markdown 正文，不要解释，不要大纲，不要场景卡，不要质检报告，不要 JSON，不要在正文外输出“以下是正文”。",
            "可以包含章节标题。正文应承接既有设计、设定和滚动蓝图，保持人物不写崩、规则不违背。",
        ]
        .join("\n"),
        ChapterGenerationMode::Conservative => [
            "只返回本章 Markdown 正文，不要解释，不要 JSON。",
            "不写大纲、场景卡或质检报告。目标字数只需尽量接近，优先保证生成成功。",
        ]
        .join("\n"),
    }
}

fn chapter_draft_user_prompt(
    project: &Project,
    design: &NovelDesign,
    setting: &NovelSetting,
    outline: &NovelOutline,
    input: &GenerateChapterDraftInput,
) -> String {
    let requirement = if input.requirement.trim().is_empty() {
        "无额外补充创作要求。"
    } else {
        input.requirement.trim()
    };
    let scale = match input.generation_mode {
        ChapterGenerationMode::Standard => 1usize,
        ChapterGenerationMode::Conservative => 2,
    };
    format!(
        "请生成第 {} 章正文草稿。\n\n章节参数：\n- 标题：{}\n- 目标字数：{} 字，尽量接近即可\n- 用户补充要求：{}\n\n项目基础信息：\n- 项目名：{}\n- 类型：{}\n- 简介：{}\n- 当前章节进度：{}\n\n小说设计摘要：\n{}\n\n项目设定摘要：\n{}\n\n大纲蓝图摘要：\n{}\n\n硬性要求：只写本章 Markdown 正文；不要输出解释、大纲、场景卡、质检报告或 JSON；不要自动续写下一章；不要改写为总结。",
        input.chapter_number,
        title_or_placeholder(&input.title),
        input.target_words,
        compact_text(requirement, 500 / scale),
        compact_text(&project.name, 80),
        compact_text(&project.genre, 80),
        compact_text(&project.summary, 160 / scale),
        project.current_chapter,
        novel_design_brief(design, scale),
        novel_setting_brief(setting, scale),
        novel_outline_brief(outline, scale),
    )
}

fn title_or_placeholder(title: &str) -> String {
    let title = title.trim();
    if title.is_empty() {
        "未命名章节".to_string()
    } else {
        compact_text(title, 80)
    }
}

fn novel_design_brief(design: &NovelDesign, scale: usize) -> String {
    [
        ("idea", design.idea.as_str(), 160usize / scale),
        ("genre", design.genre.as_str(), 80 / scale),
        ("sellingPoint", design.selling_point.as_str(), 140 / scale),
        ("readerPromise", design.reader_promise.as_str(), 120 / scale),
        ("openingHook", design.opening_hook.as_str(), 140 / scale),
        ("coreConflict", design.core_conflict.as_str(), 140 / scale),
        ("protagonist", design.protagonist.as_str(), 140 / scale),
        (
            "antagonistOrPressure",
            design.antagonist_or_pressure.as_str(),
            120 / scale,
        ),
        ("worldRules", design.world_rules.as_str(), 140 / scale),
        (
            "forbiddenRules",
            design.forbidden_rules.as_str(),
            100 / scale,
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
        ("coreRules", setting.core_rules.as_str(), 130 / scale),
        (
            "protagonistDetail",
            setting.protagonist_detail.as_str(),
            140 / scale,
        ),
        (
            "antagonistDetail",
            setting.antagonist_detail.as_str(),
            120 / scale,
        ),
        (
            "supportingCharacters",
            setting.supporting_characters.as_str(),
            120 / scale,
        ),
        (
            "openingSituation",
            setting.opening_situation.as_str(),
            130 / scale,
        ),
        (
            "mainPlotDirection",
            setting.main_plot_direction.as_str(),
            140 / scale,
        ),
        (
            "relationshipDynamics",
            setting.relationship_dynamics.as_str(),
            130 / scale,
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
            100 / scale,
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
            "wholeBookMainline",
            outline.whole_book_mainline.as_str(),
            140usize / scale,
        ),
        (
            "volumeStructure",
            outline.volume_structure.as_str(),
            140 / scale,
        ),
        (
            "first30ChaptersOutline",
            outline.first30_chapters_outline.as_str(),
            180 / scale,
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
            140 / scale,
        ),
        (
            "foreshadowingPlan",
            outline.foreshadowing_plan.as_str(),
            140 / scale,
        ),
        (
            "continuityConstraints",
            outline.continuity_constraints.as_str(),
            140 / scale,
        ),
        (
            "blueprintSummaryForWriting",
            outline.blueprint_summary_for_writing.as_str(),
            160 / scale,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        novel_design::{NovelDesign, NovelDesignStore},
        novel_outline::{NovelOutline, NovelOutlineStore},
        novel_setting::{NovelSetting, NovelSettingStore},
        project_store::{CreateProjectInput, ProjectStore},
    };
    use std::fs;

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
    fn chapter_file_stem_uses_four_digit_padding_and_rejects_invalid_numbers() {
        assert_eq!(chapter_file_stem(1).expect("chapter 1"), "chapter-0001");
        assert_eq!(chapter_file_stem(12).expect("chapter 12"), "chapter-0012");
        assert_eq!(chapter_file_stem(120).expect("chapter 120"), "chapter-0120");
        assert_eq!(
            chapter_file_stem(0)
                .expect_err("zero is invalid")
                .to_string(),
            "章节号必须是正整数。"
        );
    }

    #[test]
    fn clean_chapter_markdown_extracts_markdown_code_block_and_rejects_empty_content() {
        let cleaned =
            clean_chapter_markdown("```markdown\n# 第一章\n\n正文。\n```").expect("clean markdown");
        assert_eq!(cleaned, "# 第一章\n\n正文。");

        assert_eq!(
            clean_chapter_markdown("   ")
                .expect_err("empty content")
                .to_string(),
            "模型返回空正文，请重试或调整输入。"
        );
    }

    #[test]
    fn save_draft_writes_only_drafts_and_preserves_canon_memory_and_bible() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let project_store = ProjectStore::new(temp_dir.path()).expect("project store");
        let project = project_store
            .create_project(CreateProjectInput {
                name: "草稿测试项目".to_string(),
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

        let bible_before =
            fs::read_to_string(project.root_path.join("novel-bible.md")).expect("read bible");
        let memory_before =
            fs::read_to_string(project.root_path.join("memory").join("characters.json"))
                .expect("read memory");

        let store = ChapterDraftStore::new(temp_dir.path());
        let saved = store
            .save_chapter_draft(SaveChapterDraftInput {
                project_id: project.id.clone(),
                draft: sample_draft(),
                overwrite: false,
            })
            .expect("save draft");

        assert_eq!(saved.status, "draft");
        assert_eq!(saved.content_file, "chapter-0001.md");
        assert!(!saved.created_at.is_empty());
        assert!(!saved.updated_at.is_empty());
        assert!(project
            .root_path
            .join("drafts")
            .join("chapter-0001.md")
            .exists());
        assert!(project
            .root_path
            .join("drafts")
            .join("chapter-0001.json")
            .exists());
        assert!(!project
            .root_path
            .join("chapters")
            .join("chapter-0001.md")
            .exists());

        let metadata =
            fs::read_to_string(project.root_path.join("drafts").join("chapter-0001.json"))
                .expect("read metadata");
        assert!(metadata.contains("\"status\": \"draft\""));
        assert!(!metadata.contains("sk-"));

        assert_eq!(
            fs::read_to_string(project.root_path.join("novel-bible.md")).expect("read bible"),
            bible_before
        );
        assert_eq!(
            fs::read_to_string(project.root_path.join("memory").join("characters.json"))
                .expect("read memory"),
            memory_before
        );
        let reloaded_project = project_store
            .open_project(&project.id)
            .expect("open project");
        assert_eq!(reloaded_project.current_chapter, 0);

        let overwrite_error = store
            .save_chapter_draft(SaveChapterDraftInput {
                project_id: project.id,
                draft: ChapterDraft {
                    content: "新草稿".to_string(),
                    ..sample_draft()
                },
                overwrite: false,
            })
            .expect_err("existing draft requires overwrite confirmation");
        assert_eq!(
            overwrite_error.to_string(),
            "同章节草稿已存在，需要确认覆盖。"
        );
    }
}
