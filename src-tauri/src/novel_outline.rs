use crate::{
    keyring_store::SystemKeyringVault,
    model_binding_store::ModelBindingStore,
    novel_design::{NovelDesign, NovelDesignStore},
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

const OUTLINE_GENERATION_MODULE: &str = "outline_generation";
const OUTLINE_FILE_NAME: &str = "novel-outline.json";
const BIBLE_FILE_NAME: &str = "novel-bible.md";
const OUTLINE_START_MARKER: &str = "<!-- YUNYIN:OUTLINE_START -->";
const OUTLINE_END_MARKER: &str = "<!-- YUNYIN:OUTLINE_END -->";
const DEFAULT_OUTLINE_TIMEOUT_SECONDS: u32 = 120;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum OutlineGenerationMode {
    Standard,
    Conservative,
}

impl Default for OutlineGenerationMode {
    fn default() -> Self {
        Self::Standard
    }
}

impl OutlineGenerationMode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Conservative => "conservative",
        }
    }
}

#[derive(Debug, Error)]
pub enum NovelOutlineError {
    #[error("请先打开项目。")]
    ProjectRequired,
    #[error("请先完成并保存小说设计。")]
    NovelDesignRequired,
    #[error("请先完成并保存项目设定。")]
    NovelSettingRequired,
    #[error("Provider 没有 API Key，请先在 API 设置中保存 API Key。")]
    MissingApiKey,
    #[error("系统凭据服务不可用，无法安全读取 API Key。")]
    KeyringUnavailable,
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
    #[error("{0}")]
    ApiRequest(String),
    #[error("文件保存失败: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON 错误: {0}")]
    Json(#[from] serde_json::Error),
}

pub type NovelOutlineResult<T> = Result<T, NovelOutlineError>;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct NovelOutline {
    #[serde(default)]
    pub design_source_summary: String,
    #[serde(default)]
    pub setting_source_summary: String,
    #[serde(default)]
    pub user_requirement: String,
    #[serde(default)]
    pub whole_book_mainline: String,
    #[serde(default)]
    pub volume_structure: String,
    #[serde(default)]
    pub first30_chapters_outline: String,
    #[serde(default)]
    pub next5_chapters_detailed_outline: String,
    #[serde(default)]
    pub next_chapter_direction: String,
    #[serde(default)]
    pub key_payoff_plan: String,
    #[serde(default)]
    pub foreshadowing_plan: String,
    #[serde(default)]
    pub conflict_escalation_path: String,
    #[serde(default)]
    pub continuity_constraints: String,
    #[serde(default)]
    pub blueprint_summary_for_writing: String,
    #[serde(default)]
    pub generation_mode: String,
    #[serde(default)]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateNovelOutlineInput {
    pub project_id: String,
    pub requirement: String,
    #[serde(default)]
    pub generation_mode: OutlineGenerationMode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveNovelOutlineInput {
    pub project_id: String,
    pub outline: NovelOutline,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NovelOutlineGenerationResult {
    pub outline: Option<NovelOutline>,
    pub raw_response: Option<String>,
    pub error: Option<String>,
}

pub struct NovelOutlineStore {
    data_root: PathBuf,
}

impl NovelOutlineStore {
    pub fn new(data_root: impl AsRef<Path>) -> Self {
        Self {
            data_root: data_root.as_ref().to_path_buf(),
        }
    }

    pub fn get_novel_outline(&self, project_id: &str) -> NovelOutlineResult<Option<NovelOutline>> {
        if project_id.trim().is_empty() {
            return Err(NovelOutlineError::ProjectRequired);
        }
        let project = ProjectStore::new(&self.data_root)?.open_project(project_id)?;
        let outline_path = project.root_path.join(OUTLINE_FILE_NAME);
        if !outline_path.exists() {
            return Ok(None);
        }
        let content = fs::read_to_string(outline_path)?;
        Ok(Some(serde_json::from_str(&content)?))
    }

    pub fn save_novel_outline(
        &self,
        project_id: &str,
        mut outline: NovelOutline,
    ) -> NovelOutlineResult<NovelOutline> {
        if project_id.trim().is_empty() {
            return Err(NovelOutlineError::ProjectRequired);
        }
        let project = ProjectStore::new(&self.data_root)?.open_project(project_id)?;
        require_saved_novel_design(&self.data_root, project_id)?;
        require_saved_novel_setting(&self.data_root, project_id)?;

        outline.updated_at = Utc::now().to_rfc3339();
        let outline_json = serde_json::to_string_pretty(&outline)?;
        fs::write(
            project.root_path.join(OUTLINE_FILE_NAME),
            format!("{outline_json}\n"),
        )?;

        let bible_path = project.root_path.join(BIBLE_FILE_NAME);
        let bible_content = if bible_path.exists() {
            fs::read_to_string(&bible_path)?
        } else {
            "# 项目圣经\n\n".to_string()
        };
        fs::write(
            bible_path,
            update_novel_outline_bible_block(&bible_content, &outline),
        )?;

        Ok(outline)
    }
}

#[tauri::command]
pub fn get_novel_outline(project_id: String) -> Result<Option<NovelOutline>, String> {
    novel_outline_store()?
        .get_novel_outline(&project_id)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn save_novel_outline(input: SaveNovelOutlineInput) -> Result<NovelOutline, String> {
    novel_outline_store()?
        .save_novel_outline(&input.project_id, input.outline)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn generate_novel_outline(
    input: GenerateNovelOutlineInput,
) -> Result<NovelOutlineGenerationResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let data_root = ProjectStore::active_data_root().map_err(|error| error.to_string())?;
        generate_novel_outline_with_data_root(data_root, input).map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| format!("大纲生成后台任务失败: {error}"))?
}

fn generate_novel_outline_with_data_root(
    data_root: PathBuf,
    input: GenerateNovelOutlineInput,
) -> NovelOutlineResult<NovelOutlineGenerationResult> {
    let project_id = input.project_id.trim();
    if project_id.is_empty() {
        return Err(NovelOutlineError::ProjectRequired);
    }
    let project = ProjectStore::new(&data_root)?.open_project(project_id)?;
    let design = require_saved_novel_design(&data_root, project_id)?;
    let setting = require_saved_novel_setting(&data_root, project_id)?;

    let binding_store = ModelBindingStore::new(&data_root)
        .map_err(|error| NovelOutlineError::ModelBinding(error.to_string()))?;
    let provider = binding_store
        .resolve_model_binding(OUTLINE_GENERATION_MODULE)
        .map_err(|error| NovelOutlineError::ModelBinding(error.to_string()))?;
    if !provider.has_api_key {
        return Err(NovelOutlineError::MissingApiKey);
    }

    let provider_store = ProviderStore::new(&data_root, SystemKeyringVault)?;
    let api_key = provider_store
        .read_api_key(&provider.provider_id)
        .map_err(|_| NovelOutlineError::KeyringUnavailable)?;

    let timeout_seconds = effective_outline_timeout_seconds(provider.timeout_seconds);
    let generation_mode = input.generation_mode;
    let output_token_param_mode = match generation_mode {
        OutlineGenerationMode::Standard => provider.output_token_param_mode,
        OutlineGenerationMode::Conservative => OutputTokenParamMode::None,
    };
    let include_sampling_params = generation_mode == OutlineGenerationMode::Standard;

    let raw_response = send_chat_completion(ChatCompletionRequest {
        provider_name: provider.name,
        base_url: provider.base_url,
        api_key,
        model: provider.model,
        system_prompt: novel_outline_system_prompt(generation_mode),
        user_prompt: novel_outline_user_prompt(
            &project,
            &design,
            &setting,
            input.requirement.trim(),
            generation_mode,
        ),
        max_tokens: provider.max_output.max(1),
        output_token_param_mode,
        include_temperature: include_sampling_params,
        include_top_p: include_sampling_params,
        temperature: provider.temperature,
        top_p: provider.top_p,
        timeout_seconds,
    })
    .map_err(|error| {
        NovelOutlineError::ApiRequest(outline_generation_api_error(error, timeout_seconds))
    })?;

    if raw_response.trim().is_empty() {
        return Err(NovelOutlineError::ApiRequest(
            "模型返回空内容。".to_string(),
        ));
    }

    match parse_novel_outline_json(&raw_response) {
        Ok(mut outline) => {
            if outline.user_requirement.trim().is_empty() {
                outline.user_requirement = input.requirement.trim().to_string();
            }
            outline.generation_mode = generation_mode.as_str().to_string();
            outline.updated_at = Utc::now().to_rfc3339();
            Ok(NovelOutlineGenerationResult {
                outline: Some(outline),
                raw_response: None,
                error: None,
            })
        }
        Err(error) => Ok(NovelOutlineGenerationResult {
            outline: None,
            raw_response: Some(raw_response),
            error: Some(error.to_string()),
        }),
    }
}

fn novel_outline_store() -> Result<NovelOutlineStore, String> {
    let data_root = ProjectStore::active_data_root().map_err(|error| error.to_string())?;
    Ok(NovelOutlineStore::new(data_root))
}

fn require_saved_novel_design(
    data_root: impl AsRef<Path>,
    project_id: &str,
) -> NovelOutlineResult<NovelDesign> {
    NovelDesignStore::new(data_root)
        .get_novel_design(project_id)
        .map_err(|error| NovelOutlineError::NovelDesignRead(error.to_string()))?
        .ok_or(NovelOutlineError::NovelDesignRequired)
}

fn require_saved_novel_setting(
    data_root: impl AsRef<Path>,
    project_id: &str,
) -> NovelOutlineResult<NovelSetting> {
    NovelSettingStore::new(data_root)
        .get_novel_setting(project_id)
        .map_err(|error| NovelOutlineError::NovelSettingRead(error.to_string()))?
        .ok_or(NovelOutlineError::NovelSettingRequired)
}

fn effective_outline_timeout_seconds(timeout_seconds: u32) -> u32 {
    if timeout_seconds == 0 {
        DEFAULT_OUTLINE_TIMEOUT_SECONDS
    } else {
        timeout_seconds
    }
}

fn outline_generation_api_error(error: String, timeout_seconds: u32) -> String {
    if error.contains("请求超时") {
        let diagnostic = error
            .find("脱敏诊断信息：")
            .map(|index| format!("\n\n{}", &error[index..]))
            .unwrap_or_default();
        format!(
            "大纲生成请求超时。当前 timeout 为 {timeout_seconds} 秒，可在 API 设置中调整为 120 或 180 秒后重试。"
        ) + &diagnostic
    } else {
        error
    }
}

fn novel_outline_system_prompt(mode: OutlineGenerationMode) -> String {
    match mode {
        OutlineGenerationMode::Standard => [
            "你是中文长篇网文大纲蓝图助手，只返回 JSON 对象，不要 Markdown 或解释。",
            "必须使用远粗近细结构：全书主线粗纲、分卷/阶段结构、前30章中纲、未来5章细纲、下一章方向提示。",
            "不要写正文、完整章节正文、场景卡、质检、记忆账本或自动续写内容。",
            "字段必须包含：designSourceSummary, settingSourceSummary, userRequirement, wholeBookMainline, volumeStructure, first30ChaptersOutline, next5ChaptersDetailedOutline, nextChapterDirection, keyPayoffPlan, foreshadowingPlan, conflictEscalationPath, continuityConstraints, blueprintSummaryForWriting, generationMode, updatedAt。",
            "所有字段均为字符串；first30ChaptersOutline 只写中纲，next5ChaptersDetailedOutline 只写细纲，nextChapterDirection 只写方向提示。",
        ]
        .join("\n"),
        OutlineGenerationMode::Conservative => [
            "只返回 JSON，不要解释，不要 Markdown。",
            "生成滚动大纲蓝图，远粗近细，不写正文或场景卡。",
            "字段必须齐全，所有字段为短字符串，每项 50-120 字，优先保证可解析和可用。",
        ]
        .join("\n"),
    }
}

fn novel_outline_user_prompt(
    project: &Project,
    design: &NovelDesign,
    setting: &NovelSetting,
    requirement: &str,
    mode: OutlineGenerationMode,
) -> String {
    let requirement = if requirement.trim().is_empty() {
        "无额外补充大纲要求。"
    } else {
        requirement.trim()
    };
    let requirement_limit = match mode {
        OutlineGenerationMode::Standard => 500,
        OutlineGenerationMode::Conservative => 240,
    };
    let project_summary_limit = match mode {
        OutlineGenerationMode::Standard => 160,
        OutlineGenerationMode::Conservative => 80,
    };
    format!(
        "基于以下材料生成“滚动蓝图基础版”大纲。严格输出 JSON。\n\n项目：\n- 名称：{}\n- 类型：{}\n- 简介：{}\n- 当前章节：{}\n\n小说设计核心摘要：\n{}\n\n项目设定核心摘要：\n{}\n\n用户补充大纲要求：\n{}\n\n约束：不要生成 100/200/300 章详细目录；前30章只能是中纲；未来5章只能是细纲；下一章只给方向提示，不写正文。",
        compact_text(&project.name, 80),
        compact_text(&project.genre, 80),
        compact_text(&project.summary, project_summary_limit),
        project.current_chapter,
        novel_design_brief(design, mode),
        novel_setting_brief(setting, mode),
        compact_text(requirement, requirement_limit)
    )
}

fn novel_design_brief(design: &NovelDesign, mode: OutlineGenerationMode) -> String {
    let scale = match mode {
        OutlineGenerationMode::Standard => 1usize,
        OutlineGenerationMode::Conservative => 2,
    };
    [
        ("idea", design.idea.as_str(), 180usize / scale),
        ("genre", design.genre.as_str(), 80 / scale),
        ("sellingPoint", design.selling_point.as_str(), 160 / scale),
        ("readerPromise", design.reader_promise.as_str(), 120 / scale),
        ("openingHook", design.opening_hook.as_str(), 160 / scale),
        ("coreConflict", design.core_conflict.as_str(), 160 / scale),
        ("protagonist", design.protagonist.as_str(), 160 / scale),
        (
            "antagonistOrPressure",
            design.antagonist_or_pressure.as_str(),
            160 / scale,
        ),
        ("worldRules", design.world_rules.as_str(), 180 / scale),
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

fn novel_setting_brief(setting: &NovelSetting, mode: OutlineGenerationMode) -> String {
    let scale = match mode {
        OutlineGenerationMode::Standard => 1usize,
        OutlineGenerationMode::Conservative => 2,
    };
    [
        (
            "worldOverview",
            setting.world_overview.as_str(),
            180usize / scale,
        ),
        ("coreRules", setting.core_rules.as_str(), 160 / scale),
        (
            "protagonistDetail",
            setting.protagonist_detail.as_str(),
            160 / scale,
        ),
        (
            "antagonistDetail",
            setting.antagonist_detail.as_str(),
            160 / scale,
        ),
        (
            "supportingCharacters",
            setting.supporting_characters.as_str(),
            160 / scale,
        ),
        ("factions", setting.factions.as_str(), 140 / scale),
        ("keyLocations", setting.key_locations.as_str(), 140 / scale),
        (
            "openingSituation",
            setting.opening_situation.as_str(),
            160 / scale,
        ),
        (
            "mainPlotDirection",
            setting.main_plot_direction.as_str(),
            160 / scale,
        ),
        (
            "relationshipDynamics",
            setting.relationship_dynamics.as_str(),
            160 / scale,
        ),
        (
            "continuityRules",
            setting.continuity_rules.as_str(),
            180 / scale,
        ),
        (
            "characterNoBreakRules",
            setting.character_no_break_rules.as_str(),
            140 / scale,
        ),
        (
            "worldNoBreakRules",
            setting.world_no_break_rules.as_str(),
            140 / scale,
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

fn parse_novel_outline_json(text: &str) -> NovelOutlineResult<NovelOutline> {
    if let Ok(outline) = serde_json::from_str::<NovelOutline>(text.trim()) {
        return Ok(outline);
    }

    if let Some(block) = extract_json_code_block(text) {
        if let Ok(outline) = serde_json::from_str::<NovelOutline>(&block) {
            return Ok(outline);
        }
    }

    if let Some(object) = extract_first_json_object(text) {
        if let Ok(outline) = serde_json::from_str::<NovelOutline>(&object) {
            return Ok(outline);
        }
    }

    Err(NovelOutlineError::ParseFailed)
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

fn update_novel_outline_bible_block(existing: &str, outline: &NovelOutline) -> String {
    let block = format!(
        "{OUTLINE_START_MARKER}\n\n{}\n{OUTLINE_END_MARKER}",
        render_novel_outline_markdown(outline)
    );

    match (
        existing.find(OUTLINE_START_MARKER),
        existing.find(OUTLINE_END_MARKER),
    ) {
        (Some(start), Some(end)) if start < end => {
            let end_after_marker = end + OUTLINE_END_MARKER.len();
            format!(
                "{}{}{}",
                &existing[..start],
                block,
                &existing[end_after_marker..]
            )
        }
        _ => {
            let mut content = existing.to_string();
            if !content.ends_with('\n') {
                content.push('\n');
            }
            if !content.ends_with("\n\n") {
                content.push('\n');
            }
            content.push_str(&block);
            content.push('\n');
            content
        }
    }
}

fn render_novel_outline_markdown(outline: &NovelOutline) -> String {
    [
        "## 大纲蓝图".to_string(),
        String::new(),
        field_line("小说设计来源摘要", &outline.design_source_summary),
        field_line("项目设定来源摘要", &outline.setting_source_summary),
        field_line("用户补充大纲要求", &outline.user_requirement),
        field_line("全书主线粗纲", &outline.whole_book_mainline),
        field_line("分卷 / 阶段结构", &outline.volume_structure),
        field_line("前 30 章中纲", &outline.first30_chapters_outline),
        field_line("未来 5 章细纲", &outline.next5_chapters_detailed_outline),
        field_line("下一章方向提示", &outline.next_chapter_direction),
        field_line("关键爽点安排", &outline.key_payoff_plan),
        field_line("关键伏笔安排", &outline.foreshadowing_plan),
        field_line("核心冲突升级路径", &outline.conflict_escalation_path),
        field_line("不能违背的设定约束", &outline.continuity_constraints),
        field_line(
            "后续单章创作可读取的蓝图摘要",
            &outline.blueprint_summary_for_writing,
        ),
        field_line("生成模式", &outline.generation_mode),
        field_line("更新时间", &outline.updated_at),
        String::new(),
    ]
    .join("\n")
}

fn field_line(label: &str, value: &str) -> String {
    let value = value.trim();
    let value = if value.is_empty() { "未填写" } else { value };
    format!("- **{label}**：{value}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        novel_design::{NovelDesign, NovelDesignStore},
        novel_setting::{NovelSetting, NovelSettingStore},
        project_store::{CreateProjectInput, ProjectStore},
    };
    use std::fs;

    fn sample_outline() -> NovelOutline {
        NovelOutline {
            design_source_summary: "少年补天，卖点是用记忆修补天幕。".to_string(),
            setting_source_summary: "符师世界，规则强调修补必须付出代价。".to_string(),
            user_requirement: "前期节奏更爽一些。".to_string(),
            whole_book_mainline: "主角从底层符师成长为主动选择代价的补天者。".to_string(),
            volume_structure: "第一阶段发现裂缝，第二阶段进入补天塔。".to_string(),
            first30_chapters_outline:
                "1-10 章建立裂天危机；11-20 章推进符师试炼；21-30 章揭开补天代价。".to_string(),
            next5_chapters_detailed_outline: "第 1 章裂缝事故；第 2 章主角接单；第 3 章代价显现。"
                .to_string(),
            next_chapter_direction: "下一章写裂天城底层事故和主角被迫出手。".to_string(),
            key_payoff_plan: "小修补变大逆转，低阶符纹救下全城。".to_string(),
            foreshadowing_plan: "遗忘河、旧师兄、补天塔残碑提前埋线。".to_string(),
            conflict_escalation_path: "从个人生存到城市危机，再到天幕真相。".to_string(),
            continuity_constraints: "补天必须付出记忆，不能无代价升级。".to_string(),
            blueprint_summary_for_writing: "单章写作优先围绕裂缝、符纹代价和情绪回收推进。"
                .to_string(),
            generation_mode: "standard".to_string(),
            updated_at: "2026-05-25T10:00:00Z".to_string(),
        }
    }

    fn sample_setting() -> NovelSetting {
        NovelSetting {
            design_source_summary: "少年补天。".to_string(),
            world_overview: "天幕破碎，符师用记忆修补世界。".to_string(),
            core_rules: "符纹修补必须付出记忆代价。".to_string(),
            protagonist_detail: "底层符师，谨慎但重情。".to_string(),
            antagonist_detail: "掌控补天塔的世家。".to_string(),
            supporting_characters: "失忆医师、旧日师兄。".to_string(),
            factions: "符师盟、天工世家。".to_string(),
            key_locations: "裂天城、补天塔。".to_string(),
            opening_situation: "裂缝事故降临底层街区。".to_string(),
            main_plot_direction: "主角发现补天真相。".to_string(),
            relationship_dynamics: "师徒隐瞒、同伴互救。".to_string(),
            style_guide: "节奏清晰，有情绪回收。".to_string(),
            continuity_rules: "补天消耗记忆不能改变。".to_string(),
            character_no_break_rules: "主角不能无故冷血。".to_string(),
            world_no_break_rules: "规则必须有代价。".to_string(),
            forbidden_rules: "不要生成章节正文。".to_string(),
            updated_at: "2026-05-25T10:00:00Z".to_string(),
        }
    }

    #[test]
    fn parses_outline_from_direct_json_code_block_and_embedded_object() {
        let direct = r#"{
            "designSourceSummary": "少年补天",
            "settingSourceSummary": "符师世界",
            "userRequirement": "节奏更爽",
            "wholeBookMainline": "主角寻找补天真相",
            "volumeStructure": "三阶段推进",
            "first30ChaptersOutline": "前 30 章中纲",
            "next5ChaptersDetailedOutline": "未来 5 章细纲",
            "nextChapterDirection": "下一章方向",
            "keyPayoffPlan": "爽点安排",
            "foreshadowingPlan": "伏笔安排",
            "conflictEscalationPath": "冲突升级",
            "continuityConstraints": "连续性约束",
            "blueprintSummaryForWriting": "写作蓝图摘要",
            "generationMode": "standard",
            "updatedAt": ""
        }"#;

        let direct_outline = parse_novel_outline_json(direct).expect("parse direct");
        assert_eq!(direct_outline.whole_book_mainline, "主角寻找补天真相");

        let code_block = format!("```json\n{direct}\n```");
        let code_block_outline = parse_novel_outline_json(&code_block).expect("parse code block");
        assert_eq!(code_block_outline.next_chapter_direction, "下一章方向");

        let embedded = format!("以下是大纲：\n{direct}\n请确认。");
        let embedded_outline = parse_novel_outline_json(&embedded).expect("parse embedded");
        assert_eq!(embedded_outline.foreshadowing_plan, "伏笔安排");
    }

    #[test]
    fn parse_failure_returns_clear_message() {
        let error = parse_novel_outline_json("这不是 JSON")
            .expect_err("invalid model response should fail");

        assert_eq!(
            error.to_string(),
            "模型返回格式无法解析，请重试或调整输入。"
        );
    }

    #[test]
    fn outline_generation_timeout_defaults_to_120_when_provider_value_is_zero() {
        assert_eq!(effective_outline_timeout_seconds(0), 120);
        assert_eq!(effective_outline_timeout_seconds(180), 180);
    }

    #[test]
    fn outline_bible_block_preserves_design_setting_blocks_and_user_content() {
        let outline = sample_outline();
        let existing = "# 项目圣经\n\n用户手写内容 A\n\n<!-- YUNYIN:NOVEL_DESIGN_START -->\n设计区块不能动\n<!-- YUNYIN:NOVEL_DESIGN_END -->\n\n<!-- YUNYIN:SETTING_START -->\n设定区块不能动\n<!-- YUNYIN:SETTING_END -->\n\n<!-- YUNYIN:OUTLINE_START -->\n旧大纲\n<!-- YUNYIN:OUTLINE_END -->\n\n用户手写内容 B\n";

        let updated = update_novel_outline_bible_block(existing, &outline);

        assert!(updated.contains("用户手写内容 A"));
        assert!(updated.contains("用户手写内容 B"));
        assert!(updated.contains("设计区块不能动"));
        assert!(updated.contains("设定区块不能动"));
        assert!(!updated.contains("旧大纲"));
        assert!(updated.contains("## 大纲蓝图"));
        assert!(updated.contains("后续单章创作可读取的蓝图摘要"));
        assert_eq!(updated.matches("YUNYIN:NOVEL_DESIGN_START").count(), 1);
        assert_eq!(updated.matches("YUNYIN:SETTING_START").count(), 1);
        assert_eq!(updated.matches("YUNYIN:OUTLINE_START").count(), 1);
        assert_eq!(updated.matches("YUNYIN:OUTLINE_END").count(), 1);
    }

    #[test]
    fn outline_bible_block_appends_when_missing() {
        let outline = sample_outline();

        let updated = update_novel_outline_bible_block("# 项目圣经\n\n手写内容\n", &outline);

        assert!(updated.starts_with("# 项目圣经\n\n手写内容\n"));
        assert!(updated.contains("<!-- YUNYIN:OUTLINE_START -->"));
        assert!(updated.contains("<!-- YUNYIN:OUTLINE_END -->"));
    }

    #[test]
    fn save_outline_requires_design_and_setting_and_updates_only_outline_files() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let project_store = ProjectStore::new(temp_dir.path()).expect("project store");
        let project = project_store
            .create_project(CreateProjectInput {
                name: "大纲测试项目".to_string(),
                genre: "玄幻".to_string(),
                summary: "测试".to_string(),
            })
            .expect("create project");
        let store = NovelOutlineStore::new(temp_dir.path());

        let missing_design_error = store
            .save_novel_outline(&project.id, sample_outline())
            .expect_err("outline save should require novel design");
        assert_eq!(missing_design_error.to_string(), "请先完成并保存小说设计。");

        NovelDesignStore::new(temp_dir.path())
            .save_novel_design(
                &project.id,
                NovelDesign {
                    idea: "少年补天".to_string(),
                    genre: "玄幻".to_string(),
                    selling_point: "补天失忆".to_string(),
                    ..NovelDesign::default()
                },
            )
            .expect("save design");

        let missing_setting_error = store
            .save_novel_outline(&project.id, sample_outline())
            .expect_err("outline save should require novel setting");
        assert_eq!(
            missing_setting_error.to_string(),
            "请先完成并保存项目设定。"
        );

        NovelSettingStore::new(temp_dir.path())
            .save_novel_setting(&project.id, sample_setting())
            .expect("save setting");

        let saved = store
            .save_novel_outline(&project.id, sample_outline())
            .expect("save outline");

        assert!(!saved.updated_at.is_empty());
        let reloaded = store
            .get_novel_outline(&project.id)
            .expect("get outline")
            .expect("outline exists");
        assert_eq!(
            reloaded.blueprint_summary_for_writing,
            "单章写作优先围绕裂缝、符纹代价和情绪回收推进。"
        );

        let outline_json =
            fs::read_to_string(project.root_path.join("novel-outline.json")).expect("read outline");
        assert!(outline_json.contains("wholeBookMainline"));
        assert!(!outline_json.contains("sk-"));

        let bible =
            fs::read_to_string(project.root_path.join("novel-bible.md")).expect("read bible");
        assert!(bible.contains("YUNYIN:NOVEL_DESIGN_START"));
        assert!(bible.contains("YUNYIN:SETTING_START"));
        assert!(bible.contains("YUNYIN:OUTLINE_START"));
        assert!(bible.contains("## 大纲蓝图"));
    }
}
