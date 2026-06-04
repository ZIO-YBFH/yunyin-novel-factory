use crate::{
    keyring_store::SystemKeyringVault,
    model_binding_store::ModelBindingStore,
    novel_design::{NovelDesign, NovelDesignStore},
    openai_compatible::{
        send_chat_completion, test_chat_completions_diagnostic, ChatCompletionRequest,
        ChatDiagnosticRequest, OutputTokenParamMode,
    },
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

const SETTING_GENERATION_MODULE: &str = "setting_generation";
const SETTING_FILE_NAME: &str = "novel-setting.json";
const BIBLE_FILE_NAME: &str = "novel-bible.md";
const SETTING_START_MARKER: &str = "<!-- YUNYIN:SETTING_START -->";
const SETTING_END_MARKER: &str = "<!-- YUNYIN:SETTING_END -->";
const DEFAULT_SETTING_TIMEOUT_SECONDS: u32 = 120;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SettingGenerationMode {
    Standard,
    Conservative,
}

impl Default for SettingGenerationMode {
    fn default() -> Self {
        Self::Standard
    }
}

#[derive(Debug, Error)]
pub enum NovelSettingError {
    #[error("请先打开项目。")]
    ProjectRequired,
    #[error("请先完成并保存小说设计。")]
    NovelDesignRequired,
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
    #[error("{0}")]
    ApiRequest(String),
    #[error("文件保存失败: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON 错误: {0}")]
    Json(#[from] serde_json::Error),
}

pub type NovelSettingResult<T> = Result<T, NovelSettingError>;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct NovelSetting {
    #[serde(default)]
    pub design_source_summary: String,
    #[serde(default)]
    pub world_overview: String,
    #[serde(default)]
    pub core_rules: String,
    #[serde(default)]
    pub protagonist_detail: String,
    #[serde(default)]
    pub antagonist_detail: String,
    #[serde(default)]
    pub supporting_characters: String,
    #[serde(default)]
    pub factions: String,
    #[serde(default)]
    pub key_locations: String,
    #[serde(default)]
    pub opening_situation: String,
    #[serde(default)]
    pub main_plot_direction: String,
    #[serde(default)]
    pub relationship_dynamics: String,
    #[serde(default)]
    pub style_guide: String,
    #[serde(default)]
    pub continuity_rules: String,
    #[serde(default)]
    pub character_no_break_rules: String,
    #[serde(default)]
    pub world_no_break_rules: String,
    #[serde(default)]
    pub forbidden_rules: String,
    #[serde(default)]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateNovelSettingInput {
    pub project_id: String,
    pub requirement: String,
    #[serde(default)]
    pub generation_mode: SettingGenerationMode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveNovelSettingInput {
    pub project_id: String,
    pub setting: NovelSetting,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NovelSettingGenerationResult {
    pub setting: Option<NovelSetting>,
    pub raw_response: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NovelSettingDiagnosticResult {
    pub available: bool,
    pub message: String,
}

pub struct NovelSettingStore {
    data_root: PathBuf,
}

impl NovelSettingStore {
    pub fn new(data_root: impl AsRef<Path>) -> Self {
        Self {
            data_root: data_root.as_ref().to_path_buf(),
        }
    }

    pub fn get_novel_setting(&self, project_id: &str) -> NovelSettingResult<Option<NovelSetting>> {
        if project_id.trim().is_empty() {
            return Err(NovelSettingError::ProjectRequired);
        }
        let project = ProjectStore::new(&self.data_root)?.open_project(project_id)?;
        let setting_path = project.root_path.join(SETTING_FILE_NAME);
        if !setting_path.exists() {
            return Ok(None);
        }
        let content = fs::read_to_string(setting_path)?;
        Ok(Some(serde_json::from_str(&content)?))
    }

    pub fn save_novel_setting(
        &self,
        project_id: &str,
        mut setting: NovelSetting,
    ) -> NovelSettingResult<NovelSetting> {
        if project_id.trim().is_empty() {
            return Err(NovelSettingError::ProjectRequired);
        }
        let project_store = ProjectStore::new(&self.data_root)?;
        let project = project_store.open_project(project_id)?;
        require_saved_novel_design(&self.data_root, project_id)?;

        setting.updated_at = Utc::now().to_rfc3339();
        let setting_json = serde_json::to_string_pretty(&setting)?;
        fs::write(
            project.root_path.join(SETTING_FILE_NAME),
            format!("{setting_json}\n"),
        )?;

        let bible_path = project.root_path.join(BIBLE_FILE_NAME);
        let bible_content = if bible_path.exists() {
            fs::read_to_string(&bible_path)?
        } else {
            "# 项目圣经\n\n".to_string()
        };
        fs::write(
            bible_path,
            update_novel_setting_bible_block(&bible_content, &setting),
        )?;

        Ok(setting)
    }
}

#[tauri::command]
pub fn get_novel_setting(project_id: String) -> Result<Option<NovelSetting>, String> {
    novel_setting_store()?
        .get_novel_setting(&project_id)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn save_novel_setting(input: SaveNovelSettingInput) -> Result<NovelSetting, String> {
    novel_setting_store()?
        .save_novel_setting(&input.project_id, input.setting)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn generate_novel_setting(
    input: GenerateNovelSettingInput,
) -> Result<NovelSettingGenerationResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let data_root = ProjectStore::active_data_root().map_err(|error| error.to_string())?;
        generate_novel_setting_with_data_root(data_root, input).map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| format!("设定生成后台任务失败: {error}"))?
}

#[tauri::command]
pub async fn diagnose_novel_setting_minimal_generation(
    project_id: String,
) -> Result<NovelSettingDiagnosticResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let data_root = ProjectStore::active_data_root().map_err(|error| error.to_string())?;
        diagnose_novel_setting_minimal_generation_with_data_root(data_root, project_id)
            .map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| format!("极简生成诊断后台任务失败: {error}"))?
}

fn generate_novel_setting_with_data_root(
    data_root: PathBuf,
    input: GenerateNovelSettingInput,
) -> NovelSettingResult<NovelSettingGenerationResult> {
    let project_id = input.project_id.trim();
    if project_id.is_empty() {
        return Err(NovelSettingError::ProjectRequired);
    }
    let project = ProjectStore::new(&data_root)?.open_project(project_id)?;
    let design = require_saved_novel_design(&data_root, project_id)?;

    let binding_store = ModelBindingStore::new(&data_root)
        .map_err(|error| NovelSettingError::ModelBinding(error.to_string()))?;
    let provider = binding_store
        .resolve_model_binding(SETTING_GENERATION_MODULE)
        .map_err(|error| NovelSettingError::ModelBinding(error.to_string()))?;
    if !provider.has_api_key {
        return Err(NovelSettingError::MissingApiKey);
    }

    let provider_store = ProviderStore::new(&data_root, SystemKeyringVault)?;
    let api_key = provider_store
        .read_api_key(&provider.provider_id)
        .map_err(|_| NovelSettingError::KeyringUnavailable)?;
    let timeout_seconds = effective_setting_timeout_seconds(provider.timeout_seconds);
    let generation_mode = input.generation_mode;
    let output_token_param_mode = match generation_mode {
        SettingGenerationMode::Standard => provider.output_token_param_mode,
        SettingGenerationMode::Conservative => OutputTokenParamMode::None,
    };
    let include_sampling_params = generation_mode == SettingGenerationMode::Standard;

    let raw_response = send_chat_completion(ChatCompletionRequest {
        provider_name: provider.name,
        base_url: provider.base_url,
        api_key,
        model: provider.model,
        system_prompt: novel_setting_system_prompt(generation_mode),
        user_prompt: novel_setting_user_prompt(
            &project,
            &design,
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
        NovelSettingError::ApiRequest(setting_generation_api_error(error, timeout_seconds))
    })?;

    if raw_response.trim().is_empty() {
        return Err(NovelSettingError::ApiRequest(
            "模型返回空内容。".to_string(),
        ));
    }

    match parse_novel_setting_json(&raw_response) {
        Ok(mut setting) => {
            setting.updated_at = Utc::now().to_rfc3339();
            Ok(NovelSettingGenerationResult {
                setting: Some(setting),
                raw_response: None,
                error: None,
            })
        }
        Err(error) => Ok(NovelSettingGenerationResult {
            setting: None,
            raw_response: Some(raw_response),
            error: Some(error.to_string()),
        }),
    }
}

fn diagnose_novel_setting_minimal_generation_with_data_root(
    data_root: PathBuf,
    project_id: String,
) -> NovelSettingResult<NovelSettingDiagnosticResult> {
    if project_id.trim().is_empty() {
        return Err(NovelSettingError::ProjectRequired);
    }

    let binding_store = ModelBindingStore::new(&data_root)
        .map_err(|error| NovelSettingError::ModelBinding(error.to_string()))?;
    let provider = binding_store
        .resolve_model_binding(SETTING_GENERATION_MODULE)
        .map_err(|error| NovelSettingError::ModelBinding(error.to_string()))?;
    if !provider.has_api_key {
        return Err(NovelSettingError::MissingApiKey);
    }

    let provider_store = ProviderStore::new(&data_root, SystemKeyringVault)?;
    let api_key = provider_store
        .read_api_key(&provider.provider_id)
        .map_err(|_| NovelSettingError::KeyringUnavailable)?;
    let timeout_seconds = effective_setting_timeout_seconds(provider.timeout_seconds);

    let result = test_chat_completions_diagnostic(ChatDiagnosticRequest {
        provider_name: provider.name,
        base_url: provider.base_url,
        api_key,
        model: provider.model,
        timeout_seconds,
    })
    .map_err(NovelSettingError::ApiRequest)?;

    Ok(NovelSettingDiagnosticResult {
        available: result.available,
        message: if result.available {
            "极简聊天诊断成功：软件内 chat/completions 可用。若正式设定生成仍失败，优先怀疑正式请求体或提示词过重，建议使用保守兼容模式。".to_string()
        } else {
            format!(
                "{} 如果连接测试成功但生成失败，请确认模型名是否与服务商实际 chat/completions 支持的模型名一致。",
                result.message
            )
        },
    })
}

fn novel_setting_store() -> Result<NovelSettingStore, String> {
    let data_root = ProjectStore::active_data_root().map_err(|error| error.to_string())?;
    Ok(NovelSettingStore::new(data_root))
}

fn require_saved_novel_design(
    data_root: impl AsRef<Path>,
    project_id: &str,
) -> NovelSettingResult<NovelDesign> {
    NovelDesignStore::new(data_root)
        .get_novel_design(project_id)
        .map_err(|error| NovelSettingError::NovelDesignRead(error.to_string()))?
        .ok_or(NovelSettingError::NovelDesignRequired)
}

fn effective_setting_timeout_seconds(timeout_seconds: u32) -> u32 {
    if timeout_seconds == 0 {
        DEFAULT_SETTING_TIMEOUT_SECONDS
    } else {
        timeout_seconds
    }
}

fn setting_generation_api_error(error: String, timeout_seconds: u32) -> String {
    if error.contains("请求超时") {
        let diagnostic = error
            .find("脱敏诊断信息：")
            .map(|index| format!("\n\n{}", &error[index..]))
            .unwrap_or_default();
        format!(
            "设定生成请求超时。当前 timeout 为 {timeout_seconds} 秒，可在 API 设置中调整为 120 或 180 秒后重试。"
        ) + &diagnostic
    } else {
        error
    }
}

fn novel_setting_system_prompt(mode: SettingGenerationMode) -> String {
    match mode {
        SettingGenerationMode::Standard => [
            "你是中文长篇小说设定助手，只返回 JSON 对象，不要 Markdown 或解释。",
            "字段必须包含：designSourceSummary, worldOverview, coreRules, protagonistDetail, antagonistDetail, supportingCharacters, factions, keyLocations, openingSituation, mainPlotDirection, relationshipDynamics, styleGuide, continuityRules, characterNoBreakRules, worldNoBreakRules, forbiddenRules, updatedAt。",
            "所有字段均为字符串；每个字段控制在 80-150 字以内，能短则短；updatedAt 可为空字符串。",
            "只做初版设定草案，不生成章节目录、分卷规划或正文。",
        ]
        .join("\n"),
        SettingGenerationMode::Conservative => [
            "只返回 JSON，不要解释，不要 Markdown。",
            "字段必须齐全，所有字段为短字符串，每项 50-100 字。",
            "生成 MVP 可用设定草案，不写章节目录、正文或长篇说明。",
        ]
        .join("\n"),
    }
}

fn novel_setting_user_prompt(
    project: &Project,
    design: &NovelDesign,
    requirement: &str,
    mode: SettingGenerationMode,
) -> String {
    let requirement = if requirement.trim().is_empty() {
        "无额外补充要求。"
    } else {
        requirement.trim()
    };
    let requirement_limit = match mode {
        SettingGenerationMode::Standard => 500,
        SettingGenerationMode::Conservative => 240,
    };
    let project_summary_limit = match mode {
        SettingGenerationMode::Standard => 160,
        SettingGenerationMode::Conservative => 80,
    };
    format!(
        "基于以下材料生成初版项目圣经设定。保持简短可用，严格输出 JSON。\n\n项目：\n- 名称：{}\n- 类型：{}\n- 简介：{}\n- 当前章节：{}\n\n小说设计摘要：\n{}\n\n补充要求：\n{}\n\n提醒：mainPlotDirection 只写主线方向，不写章节目录。",
        compact_text(&project.name, 80),
        compact_text(&project.genre, 80),
        compact_text(&project.summary, project_summary_limit),
        project.current_chapter,
        novel_design_brief(design, mode),
        compact_text(requirement, requirement_limit)
    )
}

fn novel_design_brief(design: &NovelDesign, mode: SettingGenerationMode) -> String {
    let scale = match mode {
        SettingGenerationMode::Standard => 1usize,
        SettingGenerationMode::Conservative => 2,
    };
    [
        ("idea", design.idea.as_str(), 180usize / scale),
        ("genre", design.genre.as_str(), 80 / scale),
        ("targetReaders", design.target_readers.as_str(), 120 / scale),
        ("platformStyle", design.platform_style.as_str(), 120 / scale),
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
        ("writingStyle", design.writing_style.as_str(), 120 / scale),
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

fn parse_novel_setting_json(text: &str) -> NovelSettingResult<NovelSetting> {
    if let Ok(setting) = serde_json::from_str::<NovelSetting>(text.trim()) {
        return Ok(setting);
    }

    if let Some(block) = extract_json_code_block(text) {
        if let Ok(setting) = serde_json::from_str::<NovelSetting>(&block) {
            return Ok(setting);
        }
    }

    if let Some(object) = extract_first_json_object(text) {
        if let Ok(setting) = serde_json::from_str::<NovelSetting>(&object) {
            return Ok(setting);
        }
    }

    Err(NovelSettingError::ParseFailed)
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

fn update_novel_setting_bible_block(existing: &str, setting: &NovelSetting) -> String {
    let block = format!(
        "{SETTING_START_MARKER}\n\n{}\n{SETTING_END_MARKER}",
        render_novel_setting_markdown(setting)
    );

    match (
        existing.find(SETTING_START_MARKER),
        existing.find(SETTING_END_MARKER),
    ) {
        (Some(start), Some(end)) if start < end => {
            let end_after_marker = end + SETTING_END_MARKER.len();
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

fn render_novel_setting_markdown(setting: &NovelSetting) -> String {
    [
        "## 项目圣经扩展设定".to_string(),
        String::new(),
        field_line("来源摘要", &setting.design_source_summary),
        field_line("世界/背景概览", &setting.world_overview),
        field_line("核心规则", &setting.core_rules),
        field_line("主角详细设定", &setting.protagonist_detail),
        field_line("反派或主要压力源详细设定", &setting.antagonist_detail),
        field_line("重要配角", &setting.supporting_characters),
        field_line("势力/组织/阵营", &setting.factions),
        field_line("关键地点", &setting.key_locations),
        field_line("开篇局势", &setting.opening_situation),
        field_line("主线方向", &setting.main_plot_direction),
        field_line("人物关系与冲突网", &setting.relationship_dynamics),
        field_line("文风与叙事要求", &setting.style_guide),
        field_line("长篇连续性规则", &setting.continuity_rules),
        field_line("人物不能写崩的规则", &setting.character_no_break_rules),
        field_line(
            "世界观/规则体系不能写崩的规则",
            &setting.world_no_break_rules,
        ),
        field_line("禁止事项", &setting.forbidden_rules),
        field_line("更新时间", &setting.updated_at),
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
        project_store::{CreateProjectInput, ProjectStore},
    };
    use std::fs;

    fn sample_setting() -> NovelSetting {
        NovelSetting {
            design_source_summary: "少年补天的成长故事，核心卖点是补天会失去记忆。".to_string(),
            world_overview: "天幕破碎，符师以记忆为代价修补世界。".to_string(),
            core_rules: "符纹能修补万物，但必须支付真实记忆。".to_string(),
            protagonist_detail: "底层符师，重情且谨慎。".to_string(),
            antagonist_detail: "天幕意志与垄断符纹的世家。".to_string(),
            supporting_characters: "失忆医师、逃亡郡主、旧日师兄。".to_string(),
            factions: "符师盟、天工世家、裂隙游民。".to_string(),
            key_locations: "裂天城、补天塔、遗忘河。".to_string(),
            opening_situation: "主角在裂天城底层修补小裂缝。".to_string(),
            main_plot_direction: "主角逐步发现补天真相，并选择自己的代价。".to_string(),
            relationship_dynamics: "师徒隐瞒、同伴互救、世家围猎。".to_string(),
            style_guide: "节奏清晰，有悬念和情绪回收。".to_string(),
            continuity_rules: "补天消耗记忆这一事实不能改变。".to_string(),
            character_no_break_rules: "主角可以害怕，但不能逃避已承诺的守护。".to_string(),
            world_no_break_rules: "符纹规则必须有代价，不得随意无成本升级。".to_string(),
            forbidden_rules: "不要生成章节目录，不要生成分卷大纲。".to_string(),
            updated_at: "2026-05-25T10:00:00Z".to_string(),
        }
    }

    #[test]
    fn parses_setting_from_direct_json_code_block_and_embedded_object() {
        let direct = r#"{
            "designSourceSummary": "少年补天的成长故事",
            "worldOverview": "天幕破碎，符师补天",
            "coreRules": "符纹修补需要记忆",
            "protagonistDetail": "底层符师",
            "antagonistDetail": "天幕意志",
            "supportingCharacters": "医师、郡主",
            "factions": "符师盟",
            "keyLocations": "裂天城",
            "openingSituation": "裂缝降临",
            "mainPlotDirection": "寻找补天真相",
            "relationshipDynamics": "互救与隐瞒",
            "styleGuide": "悬念强",
            "continuityRules": "补天必须付出记忆",
            "characterNoBreakRules": "主角不能无故冷血",
            "worldNoBreakRules": "规则不能无成本突破",
            "forbiddenRules": "不要生成章节目录",
            "updatedAt": ""
        }"#;

        let direct_setting = parse_novel_setting_json(direct).expect("parse direct");
        assert_eq!(direct_setting.core_rules, "符纹修补需要记忆");
        assert_eq!(direct_setting.main_plot_direction, "寻找补天真相");

        let code_block = format!("```json\n{direct}\n```");
        let code_block_setting = parse_novel_setting_json(&code_block).expect("parse code block");
        assert_eq!(code_block_setting.world_overview, "天幕破碎，符师补天");

        let embedded = format!("以下是设定：\n{direct}\n请确认。");
        let embedded_setting = parse_novel_setting_json(&embedded).expect("parse embedded");
        assert_eq!(embedded_setting.forbidden_rules, "不要生成章节目录");
    }

    #[test]
    fn parse_failure_returns_clear_message() {
        let error = parse_novel_setting_json("这不是 JSON")
            .expect_err("invalid model response should fail");

        assert_eq!(
            error.to_string(),
            "模型返回格式无法解析，请重试或调整输入。"
        );
    }

    #[test]
    fn maps_setting_timeout_error_to_actionable_message_with_current_seconds() {
        let message = setting_generation_api_error(
            "API 请求失败：请求超时，请检查网络或 timeout 设置。".to_string(),
            30,
        );

        assert_eq!(
            message,
            "设定生成请求超时。当前 timeout 为 30 秒，可在 API 设置中调整为 120 或 180 秒后重试。"
        );
        assert!(!message.contains("API Key"));
        assert!(!message.contains("Base URL"));
    }

    #[test]
    fn setting_generation_timeout_defaults_to_120_when_provider_value_is_zero() {
        assert_eq!(effective_setting_timeout_seconds(0), 120);
        assert_eq!(effective_setting_timeout_seconds(180), 180);
    }

    #[test]
    fn setting_bible_block_preserves_design_block_and_user_content() {
        let setting = sample_setting();
        let existing = "# 项目圣经\n\n用户手写内容 A\n\n<!-- YUNYIN:NOVEL_DESIGN_START -->\n设计区块不能动\n<!-- YUNYIN:NOVEL_DESIGN_END -->\n\n<!-- YUNYIN:SETTING_START -->\n旧设定\n<!-- YUNYIN:SETTING_END -->\n\n用户手写内容 B\n";

        let updated = update_novel_setting_bible_block(existing, &setting);

        assert!(updated.contains("用户手写内容 A"));
        assert!(updated.contains("用户手写内容 B"));
        assert!(updated.contains("设计区块不能动"));
        assert!(!updated.contains("旧设定"));
        assert!(updated.contains("## 项目圣经扩展设定"));
        assert!(updated.contains("- **长篇连续性规则**：补天消耗记忆这一事实不能改变。"));
        assert_eq!(updated.matches("YUNYIN:NOVEL_DESIGN_START").count(), 1);
        assert_eq!(updated.matches("YUNYIN:NOVEL_DESIGN_END").count(), 1);
        assert_eq!(updated.matches("YUNYIN:SETTING_START").count(), 1);
        assert_eq!(updated.matches("YUNYIN:SETTING_END").count(), 1);
    }

    #[test]
    fn setting_bible_block_appends_when_missing() {
        let setting = sample_setting();

        let updated = update_novel_setting_bible_block("# 项目圣经\n\n手写内容\n", &setting);

        assert!(updated.starts_with("# 项目圣经\n\n手写内容\n"));
        assert!(updated.contains("<!-- YUNYIN:SETTING_START -->"));
        assert!(updated.contains("<!-- YUNYIN:SETTING_END -->"));
    }

    #[test]
    fn save_setting_requires_saved_design_and_updates_only_setting_files() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let project_store = ProjectStore::new(temp_dir.path()).expect("project store");
        let project = project_store
            .create_project(CreateProjectInput {
                name: "设定测试项目".to_string(),
                genre: "玄幻".to_string(),
                summary: "测试".to_string(),
            })
            .expect("create project");
        let store = NovelSettingStore::new(temp_dir.path());

        let error = store
            .save_novel_setting(&project.id, sample_setting())
            .expect_err("setting save should require novel design");
        assert_eq!(error.to_string(), "请先完成并保存小说设计。");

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

        let saved = store
            .save_novel_setting(&project.id, sample_setting())
            .expect("save setting");

        assert!(!saved.updated_at.is_empty());
        let reloaded = store
            .get_novel_setting(&project.id)
            .expect("get setting")
            .expect("setting exists");
        assert_eq!(
            reloaded.world_overview,
            "天幕破碎，符师以记忆为代价修补世界。"
        );

        let setting_json =
            fs::read_to_string(project.root_path.join("novel-setting.json")).expect("read setting");
        assert!(setting_json.contains("worldOverview"));
        assert!(!setting_json.contains("sk-"));

        let bible =
            fs::read_to_string(project.root_path.join("novel-bible.md")).expect("read bible");
        assert!(bible.contains("YUNYIN:NOVEL_DESIGN_START"));
        assert!(bible.contains("YUNYIN:SETTING_START"));
        assert!(bible.contains("## 项目圣经扩展设定"));
    }
}
