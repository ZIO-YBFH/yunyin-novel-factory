use crate::{
    keyring_store::SystemKeyringVault,
    model_binding_store::ModelBindingStore,
    openai_compatible::{send_chat_completion, ChatCompletionRequest},
    project_store::{ProjectStore, StoreError},
    provider_store::{ProviderStore, ProviderStoreError},
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};
use thiserror::Error;

const NOVEL_POSITIONING_MODULE: &str = "novel_positioning";
const DESIGN_FILE_NAME: &str = "novel-design.json";
const BIBLE_FILE_NAME: &str = "novel-bible.md";
const DESIGN_START_MARKER: &str = "<!-- YUNYIN:NOVEL_DESIGN_START -->";
const DESIGN_END_MARKER: &str = "<!-- YUNYIN:NOVEL_DESIGN_END -->";

#[derive(Debug, Error)]
pub enum NovelDesignError {
    #[error("请先打开项目。")]
    ProjectRequired,
    #[error("小说初始想法不能为空。")]
    EmptyIdea,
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
    #[error("{0}")]
    ApiRequest(String),
    #[error("文件保存失败: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON 错误: {0}")]
    Json(#[from] serde_json::Error),
}

pub type NovelDesignResult<T> = Result<T, NovelDesignError>;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct NovelDesign {
    #[serde(default)]
    pub idea: String,
    #[serde(default)]
    pub genre: String,
    #[serde(default)]
    pub target_readers: String,
    #[serde(default)]
    pub platform_style: String,
    #[serde(default)]
    pub selling_point: String,
    #[serde(default)]
    pub reader_promise: String,
    #[serde(default)]
    pub opening_hook: String,
    #[serde(default)]
    pub emotional_hooks: String,
    #[serde(default)]
    pub core_conflict: String,
    #[serde(default)]
    pub protagonist: String,
    #[serde(default)]
    pub antagonist_or_pressure: String,
    #[serde(default)]
    pub world_rules: String,
    #[serde(default)]
    pub writing_style: String,
    #[serde(default)]
    pub forbidden_rules: String,
    #[serde(default)]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateNovelDesignInput {
    pub project_id: String,
    pub idea: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveNovelDesignInput {
    pub project_id: String,
    pub design: NovelDesign,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NovelDesignGenerationResult {
    pub design: Option<NovelDesign>,
    pub raw_response: Option<String>,
    pub error: Option<String>,
}

pub struct NovelDesignStore {
    data_root: PathBuf,
}

impl NovelDesignStore {
    pub fn new(data_root: impl AsRef<Path>) -> Self {
        Self {
            data_root: data_root.as_ref().to_path_buf(),
        }
    }

    pub fn get_novel_design(&self, project_id: &str) -> NovelDesignResult<Option<NovelDesign>> {
        if project_id.trim().is_empty() {
            return Err(NovelDesignError::ProjectRequired);
        }
        let project = ProjectStore::new(&self.data_root)?.open_project(project_id)?;
        let design_path = project.root_path.join(DESIGN_FILE_NAME);
        if !design_path.exists() {
            return Ok(None);
        }
        let content = fs::read_to_string(design_path)?;
        Ok(Some(serde_json::from_str(&content)?))
    }

    pub fn save_novel_design(
        &self,
        project_id: &str,
        mut design: NovelDesign,
    ) -> NovelDesignResult<NovelDesign> {
        if project_id.trim().is_empty() {
            return Err(NovelDesignError::ProjectRequired);
        }
        let project = ProjectStore::new(&self.data_root)?.open_project(project_id)?;
        design.updated_at = Utc::now().to_rfc3339();

        let design_json = serde_json::to_string_pretty(&design)?;
        fs::write(
            project.root_path.join(DESIGN_FILE_NAME),
            format!("{design_json}\n"),
        )?;

        let bible_path = project.root_path.join(BIBLE_FILE_NAME);
        let bible_content = if bible_path.exists() {
            fs::read_to_string(&bible_path)?
        } else {
            "# 项目圣经\n\n".to_string()
        };
        fs::write(
            bible_path,
            update_novel_design_bible_block(&bible_content, &design),
        )?;

        Ok(design)
    }
}

#[tauri::command]
pub fn get_novel_design(project_id: String) -> Result<Option<NovelDesign>, String> {
    novel_design_store()?
        .get_novel_design(&project_id)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn save_novel_design(input: SaveNovelDesignInput) -> Result<NovelDesign, String> {
    novel_design_store()?
        .save_novel_design(&input.project_id, input.design)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn generate_novel_design(
    input: GenerateNovelDesignInput,
) -> Result<NovelDesignGenerationResult, String> {
    let data_root = ProjectStore::active_data_root().map_err(|error| error.to_string())?;
    generate_novel_design_with_data_root(data_root, input).map_err(|error| error.to_string())
}

fn generate_novel_design_with_data_root(
    data_root: PathBuf,
    input: GenerateNovelDesignInput,
) -> NovelDesignResult<NovelDesignGenerationResult> {
    let project_id = input.project_id.trim();
    if project_id.is_empty() {
        return Err(NovelDesignError::ProjectRequired);
    }
    let idea = input.idea.trim().to_string();
    if idea.is_empty() {
        return Err(NovelDesignError::EmptyIdea);
    }

    let project_store = ProjectStore::new(&data_root)?;
    let _project = project_store.open_project(project_id)?;

    let binding_store = ModelBindingStore::new(&data_root)
        .map_err(|error| NovelDesignError::ModelBinding(error.to_string()))?;
    let provider = binding_store
        .resolve_model_binding(NOVEL_POSITIONING_MODULE)
        .map_err(|error| NovelDesignError::ModelBinding(error.to_string()))?;
    if !provider.has_api_key {
        return Err(NovelDesignError::MissingApiKey);
    }

    let provider_store = ProviderStore::new(&data_root, SystemKeyringVault)?;
    let api_key = provider_store
        .read_api_key(&provider.provider_id)
        .map_err(|_| NovelDesignError::KeyringUnavailable)?;

    let raw_response = send_chat_completion(ChatCompletionRequest {
        provider_name: provider.name,
        base_url: provider.base_url,
        api_key,
        model: provider.model,
        system_prompt: novel_design_system_prompt(),
        user_prompt: novel_design_user_prompt(&idea),
        max_tokens: provider.max_output.max(1),
        output_token_param_mode: provider.output_token_param_mode,
        include_temperature: true,
        include_top_p: true,
        temperature: provider.temperature,
        top_p: provider.top_p,
        timeout_seconds: provider.timeout_seconds,
    })
    .map_err(NovelDesignError::ApiRequest)?;

    if raw_response.trim().is_empty() {
        return Err(NovelDesignError::ApiRequest("模型返回空内容。".to_string()));
    }

    match parse_novel_design_json(&raw_response) {
        Ok(mut design) => {
            design.idea = if design.idea.trim().is_empty() {
                idea
            } else {
                design.idea.trim().to_string()
            };
            design.updated_at = Utc::now().to_rfc3339();
            Ok(NovelDesignGenerationResult {
                design: Some(design),
                raw_response: None,
                error: None,
            })
        }
        Err(error) => Ok(NovelDesignGenerationResult {
            design: None,
            raw_response: Some(raw_response),
            error: Some(error.to_string()),
        }),
    }
}

fn novel_design_store() -> Result<NovelDesignStore, String> {
    let data_root = ProjectStore::active_data_root().map_err(|error| error.to_string())?;
    Ok(NovelDesignStore::new(data_root))
}

fn novel_design_system_prompt() -> String {
    [
        "你是中文长篇小说的前期设计助手。",
        "只返回一个 JSON 对象，不要返回 Markdown、解释、前后缀。",
        "JSON 字段必须包含：idea, genre, targetReaders, platformStyle, sellingPoint, readerPromise, openingHook, emotionalHooks, coreConflict, protagonist, antagonistOrPressure, worldRules, writingStyle, forbiddenRules, updatedAt。",
        "所有字段使用字符串；updatedAt 可返回空字符串。",
    ]
    .join("\n")
}

fn novel_design_user_prompt(idea: &str) -> String {
    format!(
        "请根据以下小说初始想法，生成一份轻量小说设计草案。\n\n初始想法：\n{idea}\n\n请严格输出 JSON 对象。"
    )
}

fn parse_novel_design_json(text: &str) -> NovelDesignResult<NovelDesign> {
    if let Ok(design) = serde_json::from_str::<NovelDesign>(text.trim()) {
        return Ok(design);
    }

    if let Some(block) = extract_json_code_block(text) {
        if let Ok(design) = serde_json::from_str::<NovelDesign>(&block) {
            return Ok(design);
        }
    }

    if let Some(object) = extract_first_json_object(text) {
        if let Ok(design) = serde_json::from_str::<NovelDesign>(&object) {
            return Ok(design);
        }
    }

    Err(NovelDesignError::ParseFailed)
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

fn update_novel_design_bible_block(existing: &str, design: &NovelDesign) -> String {
    let block = format!(
        "{DESIGN_START_MARKER}\n\n{}\n{DESIGN_END_MARKER}",
        render_novel_design_markdown(design)
    );

    match (
        existing.find(DESIGN_START_MARKER),
        existing.find(DESIGN_END_MARKER),
    ) {
        (Some(start), Some(end)) if start < end => {
            let end_after_marker = end + DESIGN_END_MARKER.len();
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

fn render_novel_design_markdown(design: &NovelDesign) -> String {
    [
        "## 小说设计向导".to_string(),
        String::new(),
        field_line("原始想法", &design.idea),
        field_line("类型赛道", &design.genre),
        field_line("目标读者", &design.target_readers),
        field_line("平台风格", &design.platform_style),
        field_line("一句话卖点", &design.selling_point),
        field_line("读者情绪承诺", &design.reader_promise),
        field_line("开篇钩子", &design.opening_hook),
        field_line("主要情绪钩子", &design.emotional_hooks),
        field_line("核心冲突", &design.core_conflict),
        field_line("主角设定", &design.protagonist),
        field_line("反派或压力源", &design.antagonist_or_pressure),
        field_line("世界规则", &design.world_rules),
        field_line("文风要求", &design.writing_style),
        field_line("禁止事项", &design.forbidden_rules),
        field_line("更新时间", &design.updated_at),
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

    #[test]
    fn parses_direct_json_code_block_and_embedded_json_object() {
        let direct = r#"{
            "idea": "少年在雨夜捡到会说话的旧书",
            "genre": "奇幻",
            "targetReaders": "喜欢成长冒险的读者",
            "platformStyle": "节奏清晰",
            "sellingPoint": "旧书会改写现实",
            "readerPromise": "好奇、热血、反转",
            "openingHook": "旧书第一页写着主角明天的死法",
            "emotionalHooks": "秘密、逆袭、守护",
            "coreConflict": "主角想救人，旧书要吞掉他的记忆",
            "protagonist": "谨慎但有责任感的少年",
            "antagonistOrPressure": "旧书背后的执笔者",
            "worldRules": "被写下的命运会在二十四小时内生效",
            "writingStyle": "悬念强，句子干净",
            "forbiddenRules": "不要无意义升级",
            "updatedAt": ""
        }"#;
        let direct_design = parse_novel_design_json(direct).expect("parse direct json");
        assert_eq!(direct_design.genre, "奇幻");
        assert_eq!(direct_design.selling_point, "旧书会改写现实");

        let code_block = format!("模型说明\n```json\n{direct}\n```\n更多说明");
        let code_block_design = parse_novel_design_json(&code_block).expect("parse code block");
        assert_eq!(
            code_block_design.opening_hook,
            "旧书第一页写着主角明天的死法"
        );

        let embedded = format!("以下是结果：\n{direct}\n请查收。");
        let embedded_design = parse_novel_design_json(&embedded).expect("parse embedded object");
        assert_eq!(
            embedded_design.core_conflict,
            "主角想救人，旧书要吞掉他的记忆"
        );
    }

    #[test]
    fn returns_clear_error_when_model_text_has_no_json_object() {
        let error = parse_novel_design_json("这是一段没有 JSON 的自然语言回答")
            .expect_err("invalid model response should fail");

        assert_eq!(
            error.to_string(),
            "模型返回格式无法解析，请重试或调整输入。"
        );
    }

    #[test]
    fn updates_only_marked_bible_block_and_preserves_user_content() {
        let design = NovelDesign {
            idea: "一个底层符师想修补破碎天幕".to_string(),
            genre: "东方玄幻".to_string(),
            target_readers: "喜欢升级与群像的读者".to_string(),
            platform_style: "强钩子，快节奏".to_string(),
            selling_point: "每修一寸天，主角就会失去一段记忆".to_string(),
            reader_promise: "燃、痛、反转".to_string(),
            opening_hook: "天幕裂开，主角名字出现在裂缝里".to_string(),
            emotional_hooks: "守护、牺牲、逆袭".to_string(),
            core_conflict: "补天会救世界，也会抹掉主角存在".to_string(),
            protagonist: "底层符师，重情但不鲁莽".to_string(),
            antagonist_or_pressure: "天幕意志与世家围剿".to_string(),
            world_rules: "符纹可修补万物，但需支付记忆".to_string(),
            writing_style: "清爽，有画面感".to_string(),
            forbidden_rules: "不要写成无脑爽文".to_string(),
            updated_at: "2026-05-25T10:00:00Z".to_string(),
        };
        let existing = "# 项目圣经\n\n用户手写内容 A\n\n<!-- YUNYIN:NOVEL_DESIGN_START -->\n旧内容\n<!-- YUNYIN:NOVEL_DESIGN_END -->\n\n用户手写内容 B\n";

        let updated = update_novel_design_bible_block(existing, &design);

        assert!(updated.contains("用户手写内容 A"));
        assert!(updated.contains("用户手写内容 B"));
        assert!(!updated.contains("旧内容"));
        assert!(updated.contains("## 小说设计向导"));
        assert!(updated.contains("- **一句话卖点**：每修一寸天，主角就会失去一段记忆"));
        assert_eq!(updated.matches("YUNYIN:NOVEL_DESIGN_START").count(), 1);
        assert_eq!(updated.matches("YUNYIN:NOVEL_DESIGN_END").count(), 1);
    }

    #[test]
    fn appends_marked_bible_block_when_missing() {
        let design = NovelDesign {
            idea: "废土信使送错一封未来来信".to_string(),
            genre: "科幻".to_string(),
            target_readers: String::new(),
            platform_style: String::new(),
            selling_point: "一封信改变所有避难所路线".to_string(),
            reader_promise: String::new(),
            opening_hook: String::new(),
            emotional_hooks: String::new(),
            core_conflict: String::new(),
            protagonist: String::new(),
            antagonist_or_pressure: String::new(),
            world_rules: String::new(),
            writing_style: String::new(),
            forbidden_rules: String::new(),
            updated_at: "2026-05-25T10:00:00Z".to_string(),
        };

        let updated = update_novel_design_bible_block("# 项目圣经\n\n手写设定\n", &design);

        assert!(updated.starts_with("# 项目圣经\n\n手写设定\n"));
        assert!(updated.contains("<!-- YUNYIN:NOVEL_DESIGN_START -->"));
        assert!(updated.contains("<!-- YUNYIN:NOVEL_DESIGN_END -->"));
    }

    #[test]
    fn saves_design_json_and_updates_bible_without_touching_outer_content() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let project_store = ProjectStore::new(temp_dir.path()).expect("project store");
        let project = project_store
            .create_project(crate::project_store::CreateProjectInput {
                name: "测试项目".to_string(),
                genre: "奇幻".to_string(),
                summary: "测试".to_string(),
            })
            .expect("create project");
        fs::write(
            project.root_path.join(BIBLE_FILE_NAME),
            "# 项目圣经\n\n用户保留内容\n",
        )
        .expect("write bible");

        let store = NovelDesignStore::new(temp_dir.path());
        let saved = store
            .save_novel_design(
                &project.id,
                NovelDesign {
                    idea: "少年得到一枚会倒计时的铜钱".to_string(),
                    genre: "悬疑奇幻".to_string(),
                    selling_point: "铜钱每次归零都会带走一个秘密".to_string(),
                    ..NovelDesign::default()
                },
            )
            .expect("save design");

        assert!(!saved.updated_at.is_empty());
        let reloaded = store
            .get_novel_design(&project.id)
            .expect("get design")
            .expect("design exists");
        assert_eq!(reloaded.idea, "少年得到一枚会倒计时的铜钱");
        assert_eq!(reloaded.selling_point, "铜钱每次归零都会带走一个秘密");

        let bible =
            fs::read_to_string(project.root_path.join(BIBLE_FILE_NAME)).expect("read bible");
        assert!(bible.contains("用户保留内容"));
        assert!(bible.contains("- **一句话卖点**：铜钱每次归零都会带走一个秘密"));
    }
}
