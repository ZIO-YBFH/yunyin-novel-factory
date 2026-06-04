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
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
};
use thiserror::Error;

const MEMORY_UPDATE_MODULE: &str = "memory_update";
const DEFAULT_MEMORY_TIMEOUT_SECONDS: u32 = 120;
const GLOBAL_SUMMARY_FILE: &str = "global-summary.md";
const CHARACTERS_FILE: &str = "characters.json";
const TIMELINE_FILE: &str = "timeline.json";
const FORESHADOWS_FILE: &str = "foreshadows.json";
const PAYOFF_LEDGER_FILE: &str = "payoff-ledger.json";
const RISKS_FILE: &str = "risks.json";
const STYLE_PROFILE_FILE: &str = "style-profile.json";
const GLOBAL_SUMMARY_START_MARKER: &str = "<!-- YUNYIN:GLOBAL_SUMMARY_START -->";
const GLOBAL_SUMMARY_END_MARKER: &str = "<!-- YUNYIN:GLOBAL_SUMMARY_END -->";

#[derive(Debug, Error)]
pub enum MemoryUpdateError {
    #[error("请先打开项目。")]
    ProjectRequired,
    #[error("章节号必须是正整数。")]
    InvalidChapterNumber,
    #[error("该章节尚未入库为正史，请先完成正史入库后再更新记忆账本。")]
    CanonChapterRequired,
    #[error("Provider 没有 API Key，请先在 API 设置中保存 API Key。")]
    MissingApiKey,
    #[error("系统凭据服务不可用，无法安全读取 API Key。")]
    KeyringUnavailable,
    #[error("模型返回空内容。")]
    EmptyResponse,
    #[error("模型返回格式无法解析，请重试或调整输入。")]
    ParseFailed,
    #[error("已有 memory 文件格式异常，请检查或备份后重试：{0}")]
    InvalidMemoryFile(String),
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

pub type MemoryUpdateResult<T> = Result<T, MemoryUpdateError>;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum MemoryGenerationMode {
    Standard,
    Conservative,
}

impl Default for MemoryGenerationMode {
    fn default() -> Self {
        Self::Standard
    }
}

impl MemoryGenerationMode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Conservative => "conservative",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct CharacterMemory {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub identity: String,
    #[serde(default)]
    pub goals: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub relationships: String,
    #[serde(default)]
    pub secrets: String,
    #[serde(default)]
    pub no_break_rules: String,
    #[serde(default)]
    pub first_seen_chapter: i64,
    #[serde(default)]
    pub last_seen_chapter: i64,
    #[serde(default)]
    pub source_chapters: Vec<i64>,
    #[serde(default)]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct TimelineMemory {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub chapter_number: i64,
    #[serde(default)]
    pub chapter_title: String,
    #[serde(default)]
    pub event_time: String,
    #[serde(default)]
    pub location: String,
    #[serde(default)]
    pub event: String,
    #[serde(default)]
    pub impact: String,
    #[serde(default)]
    pub characters: String,
    #[serde(default)]
    pub continuity_notes: String,
    #[serde(default)]
    pub source_chapter_file: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct ForeshadowMemory {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub planted_chapter: i64,
    #[serde(default)]
    pub payoff_chapter: Option<i64>,
    #[serde(default)]
    pub evidence: String,
    #[serde(default)]
    pub risk_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct PayoffMemory {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub chapter_number: i64,
    #[serde(default)]
    pub r#type: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub setup: String,
    #[serde(default)]
    pub reader_expectation: String,
    #[serde(default)]
    pub emotional_effect: String,
    #[serde(default)]
    pub source_chapter_file: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RiskMemory {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub chapter_number: i64,
    #[serde(default)]
    pub r#type: String,
    #[serde(default)]
    pub severity: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub mitigation: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub source_chapter_file: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct StyleProfileMemory {
    #[serde(default)]
    pub narrative_style: String,
    #[serde(default)]
    pub sentence_density: String,
    #[serde(default)]
    pub dialogue_ratio: String,
    #[serde(default)]
    pub emotion_tone: String,
    #[serde(default)]
    pub pacing_pattern: String,
    #[serde(default)]
    pub common_techniques: String,
    #[serde(default)]
    pub forbidden_expressions: String,
    #[serde(default)]
    pub source_chapters: Vec<i64>,
    #[serde(default)]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct MemoryUpdateDraft {
    #[serde(default)]
    pub chapter_number: i64,
    #[serde(default)]
    pub source_chapter_file: String,
    #[serde(default)]
    pub global_summary_markdown: String,
    #[serde(default)]
    pub characters: Vec<CharacterMemory>,
    #[serde(default)]
    pub timeline: Vec<TimelineMemory>,
    #[serde(default)]
    pub foreshadows: Vec<ForeshadowMemory>,
    #[serde(default)]
    pub payoff_ledger: Vec<PayoffMemory>,
    #[serde(default)]
    pub risks: Vec<RiskMemory>,
    #[serde(default)]
    pub style_profile: StyleProfileMemory,
    #[serde(default)]
    pub generation_mode: String,
    #[serde(default)]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveMemoryUpdateInput {
    pub project_id: String,
    pub draft: MemoryUpdateDraft,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateMemoryUpdateInput {
    pub project_id: String,
    pub chapter_number: i64,
    #[serde(default)]
    pub generation_mode: MemoryGenerationMode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryUpdateGenerationResult {
    pub draft: Option<MemoryUpdateDraft>,
    pub raw_response: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MemoryFileStatus {
    pub file_name: String,
    pub exists: bool,
    pub valid: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MemoryUpdateState {
    pub chapter_number: i64,
    pub source_chapter_file: String,
    pub source_chapter_meta_file: String,
    pub canon_markdown_exists: bool,
    pub canon_metadata_exists: bool,
    pub review_exists: bool,
    pub review_file: String,
    pub memory_files: Vec<MemoryFileStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
struct CanonChapterMetadata {
    #[serde(default)]
    chapter_number: i64,
    #[serde(default)]
    title: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    content_file: String,
    #[serde(default)]
    source_review_file: String,
}

#[derive(Debug, Clone)]
struct CanonMemorySource {
    project: Project,
    chapter_number: i64,
    source_chapter_file: String,
    source_chapter_meta_file: String,
    review_content: Option<String>,
    chapter_content: String,
    chapter_metadata: CanonChapterMetadata,
}

#[derive(Debug, Clone, Default)]
struct MemorySnapshot {
    global_summary: String,
    characters: Vec<CharacterMemory>,
    timeline: Vec<TimelineMemory>,
    foreshadows: Vec<ForeshadowMemory>,
    payoff_ledger: Vec<PayoffMemory>,
    risks: Vec<RiskMemory>,
    style_profile: StyleProfileMemory,
}

#[derive(Debug, Clone)]
struct MemoryGenerationSource {
    canon: CanonMemorySource,
    design: NovelDesign,
    setting: NovelSetting,
    outline: NovelOutline,
    memory: MemorySnapshot,
}

pub struct MemoryUpdateStore {
    data_root: PathBuf,
}

impl MemoryUpdateStore {
    pub fn new(data_root: impl AsRef<Path>) -> Self {
        Self {
            data_root: data_root.as_ref().to_path_buf(),
        }
    }

    pub fn save_memory_update(
        &self,
        input: SaveMemoryUpdateInput,
    ) -> MemoryUpdateResult<MemoryUpdateDraft> {
        let project_id = input.project_id.trim();
        if project_id.is_empty() {
            return Err(MemoryUpdateError::ProjectRequired);
        }

        let source =
            load_canon_memory_source(&self.data_root, project_id, input.draft.chapter_number)?;
        let mut snapshot = read_memory_snapshot(&source.project.root_path.join("memory"))?;
        let mut draft = normalize_memory_draft(input.draft, &source);

        snapshot.global_summary =
            update_global_summary_block(&snapshot.global_summary, &draft.global_summary_markdown);
        snapshot.characters = upsert_by_key(
            snapshot.characters,
            std::mem::take(&mut draft.characters),
            character_stable_key,
        );
        snapshot.timeline = upsert_by_key(
            snapshot.timeline,
            std::mem::take(&mut draft.timeline),
            timeline_stable_key,
        );
        snapshot.foreshadows = upsert_by_key(
            snapshot.foreshadows,
            std::mem::take(&mut draft.foreshadows),
            foreshadow_stable_key,
        );
        snapshot.payoff_ledger = upsert_by_key(
            snapshot.payoff_ledger,
            std::mem::take(&mut draft.payoff_ledger),
            payoff_stable_key,
        );
        snapshot.risks = upsert_by_key(
            snapshot.risks,
            std::mem::take(&mut draft.risks),
            risk_stable_key,
        );
        snapshot.style_profile = merge_style_profile(snapshot.style_profile, draft.style_profile);

        let memory_dir = source.project.root_path.join("memory");
        fs::create_dir_all(&memory_dir)?;
        fs::write(
            memory_dir.join(GLOBAL_SUMMARY_FILE),
            &snapshot.global_summary,
        )?;
        write_pretty_json(memory_dir.join(CHARACTERS_FILE), &snapshot.characters)?;
        write_pretty_json(memory_dir.join(TIMELINE_FILE), &snapshot.timeline)?;
        write_pretty_json(memory_dir.join(FORESHADOWS_FILE), &snapshot.foreshadows)?;
        write_pretty_json(memory_dir.join(PAYOFF_LEDGER_FILE), &snapshot.payoff_ledger)?;
        write_pretty_json(memory_dir.join(RISKS_FILE), &snapshot.risks)?;
        write_pretty_json(memory_dir.join(STYLE_PROFILE_FILE), &snapshot.style_profile)?;

        Ok(MemoryUpdateDraft {
            global_summary_markdown: extract_global_summary_block(&snapshot.global_summary)
                .unwrap_or_default(),
            characters: snapshot.characters,
            timeline: snapshot.timeline,
            foreshadows: snapshot.foreshadows,
            payoff_ledger: snapshot.payoff_ledger,
            risks: snapshot.risks,
            style_profile: snapshot.style_profile,
            ..draft
        })
    }

    pub fn get_memory_update_state(
        &self,
        project_id: &str,
        chapter_number: i64,
    ) -> MemoryUpdateResult<MemoryUpdateState> {
        let project_id = project_id.trim();
        if project_id.is_empty() {
            return Err(MemoryUpdateError::ProjectRequired);
        }
        let stem = chapter_file_stem(chapter_number)?;
        let project = ProjectStore::new(&self.data_root)?.open_project(project_id)?;
        let chapters_dir = project.root_path.join("chapters");
        let drafts_dir = project.root_path.join("drafts");
        let memory_dir = project.root_path.join("memory");

        Ok(MemoryUpdateState {
            chapter_number,
            source_chapter_file: format!("{stem}.md"),
            source_chapter_meta_file: format!("{stem}.json"),
            canon_markdown_exists: chapters_dir.join(format!("{stem}.md")).exists(),
            canon_metadata_exists: chapters_dir.join(format!("{stem}.json")).exists(),
            review_exists: drafts_dir.join(format!("{stem}.review.json")).exists(),
            review_file: format!("{stem}.review.json"),
            memory_files: memory_file_statuses(&memory_dir),
        })
    }
}

#[tauri::command]
pub fn get_memory_update_state(
    project_id: String,
    chapter_number: i64,
) -> Result<MemoryUpdateState, String> {
    memory_update_store()?
        .get_memory_update_state(&project_id, chapter_number)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn generate_memory_update(
    input: GenerateMemoryUpdateInput,
) -> Result<MemoryUpdateGenerationResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let data_root = ProjectStore::active_data_root().map_err(|error| error.to_string())?;
        generate_memory_update_with_data_root(data_root, input).map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| format!("记忆账本更新后台任务失败: {error}"))?
}

#[tauri::command]
pub fn save_memory_update(input: SaveMemoryUpdateInput) -> Result<MemoryUpdateDraft, String> {
    memory_update_store()?
        .save_memory_update(input)
        .map_err(|error| error.to_string())
}

fn memory_update_store() -> Result<MemoryUpdateStore, String> {
    let data_root = ProjectStore::active_data_root().map_err(|error| error.to_string())?;
    Ok(MemoryUpdateStore::new(data_root))
}

fn generate_memory_update_with_data_root(
    data_root: PathBuf,
    input: GenerateMemoryUpdateInput,
) -> MemoryUpdateResult<MemoryUpdateGenerationResult> {
    let project_id = input.project_id.trim();
    if project_id.is_empty() {
        return Err(MemoryUpdateError::ProjectRequired);
    }
    let source = load_memory_generation_source(&data_root, project_id, input.chapter_number)?;

    let binding_store = ModelBindingStore::new(&data_root)
        .map_err(|error| MemoryUpdateError::ModelBinding(error.to_string()))?;
    let provider = binding_store
        .resolve_model_binding(MEMORY_UPDATE_MODULE)
        .map_err(|error| MemoryUpdateError::ModelBinding(error.to_string()))?;
    if !provider.has_api_key {
        return Err(MemoryUpdateError::MissingApiKey);
    }

    let provider_store = ProviderStore::new(&data_root, SystemKeyringVault)?;
    let api_key = provider_store
        .read_api_key(&provider.provider_id)
        .map_err(|_| MemoryUpdateError::KeyringUnavailable)?;

    let generation_mode = input.generation_mode;
    let output_token_param_mode = match generation_mode {
        MemoryGenerationMode::Standard => provider.output_token_param_mode,
        MemoryGenerationMode::Conservative => OutputTokenParamMode::None,
    };
    let include_sampling_params = generation_mode == MemoryGenerationMode::Standard;
    let timeout_seconds = effective_memory_timeout_seconds(provider.timeout_seconds);

    let raw_response = send_chat_completion(ChatCompletionRequest {
        provider_name: provider.name,
        base_url: provider.base_url,
        api_key,
        model: provider.model,
        system_prompt: memory_update_system_prompt(generation_mode),
        user_prompt: memory_update_user_prompt(&source, generation_mode),
        max_tokens: provider.max_output.max(1),
        output_token_param_mode,
        include_temperature: include_sampling_params,
        include_top_p: include_sampling_params,
        temperature: provider.temperature,
        top_p: provider.top_p,
        timeout_seconds,
    })
    .map_err(|error| {
        MemoryUpdateError::ApiRequest(memory_update_api_error(error, timeout_seconds))
    })?;

    if raw_response.trim().is_empty() {
        return Err(MemoryUpdateError::EmptyResponse);
    }

    match parse_memory_update_json(&raw_response) {
        Ok(draft) => {
            let draft = normalize_memory_draft(draft, &source.canon);
            Ok(MemoryUpdateGenerationResult {
                draft: Some(MemoryUpdateDraft {
                    generation_mode: generation_mode.as_str().to_string(),
                    ..draft
                }),
                raw_response: None,
                error: None,
            })
        }
        Err(error) => Ok(MemoryUpdateGenerationResult {
            draft: None,
            raw_response: Some(raw_response),
            error: Some(error.to_string()),
        }),
    }
}

fn load_memory_generation_source(
    data_root: impl AsRef<Path>,
    project_id: &str,
    chapter_number: i64,
) -> MemoryUpdateResult<MemoryGenerationSource> {
    let data_root = data_root.as_ref();
    let canon = load_canon_memory_source(data_root, project_id, chapter_number)?;
    let memory = read_memory_snapshot(&canon.project.root_path.join("memory"))?;
    let design = NovelDesignStore::new(data_root)
        .get_novel_design(project_id)
        .map_err(|error| MemoryUpdateError::NovelDesignRead(error.to_string()))?
        .unwrap_or_default();
    let setting = NovelSettingStore::new(data_root)
        .get_novel_setting(project_id)
        .map_err(|error| MemoryUpdateError::NovelSettingRead(error.to_string()))?
        .unwrap_or_default();
    let outline = NovelOutlineStore::new(data_root)
        .get_novel_outline(project_id)
        .map_err(|error| MemoryUpdateError::NovelOutlineRead(error.to_string()))?
        .unwrap_or_default();

    Ok(MemoryGenerationSource {
        canon,
        design,
        setting,
        outline,
        memory,
    })
}

fn load_canon_memory_source(
    data_root: impl AsRef<Path>,
    project_id: &str,
    chapter_number: i64,
) -> MemoryUpdateResult<CanonMemorySource> {
    let stem = chapter_file_stem(chapter_number)?;
    let data_root = data_root.as_ref();
    let project = ProjectStore::new(data_root)?.open_project(project_id)?;
    let chapters_dir = project.root_path.join("chapters");
    let drafts_dir = project.root_path.join("drafts");
    let chapter_path = chapters_dir.join(format!("{stem}.md"));
    let chapter_meta_path = chapters_dir.join(format!("{stem}.json"));
    if !chapter_path.exists() || !chapter_meta_path.exists() {
        return Err(MemoryUpdateError::CanonChapterRequired);
    }

    let chapter_content = fs::read_to_string(&chapter_path)?;
    let chapter_metadata: CanonChapterMetadata =
        serde_json::from_str(&fs::read_to_string(&chapter_meta_path)?)?;
    let review_file = format!("{stem}.review.json");
    let review_path = drafts_dir.join(&review_file);
    let review_content = if review_path.exists() {
        Some(compact_text(&fs::read_to_string(review_path)?, 2400))
    } else {
        None
    };

    Ok(CanonMemorySource {
        project,
        chapter_number,
        source_chapter_file: format!("{stem}.md"),
        source_chapter_meta_file: format!("{stem}.json"),
        review_content,
        chapter_content,
        chapter_metadata,
    })
}

fn read_memory_snapshot(memory_dir: &Path) -> MemoryUpdateResult<MemorySnapshot> {
    Ok(MemorySnapshot {
        global_summary: read_optional_text(memory_dir.join(GLOBAL_SUMMARY_FILE))?
            .unwrap_or_else(|| "# 全局故事摘要\n\n".to_string()),
        characters: read_memory_json(memory_dir, CHARACTERS_FILE)?,
        timeline: read_memory_json(memory_dir, TIMELINE_FILE)?,
        foreshadows: read_memory_json(memory_dir, FORESHADOWS_FILE)?,
        payoff_ledger: read_memory_json(memory_dir, PAYOFF_LEDGER_FILE)?,
        risks: read_memory_json(memory_dir, RISKS_FILE)?,
        style_profile: read_memory_json(memory_dir, STYLE_PROFILE_FILE)?,
    })
}

fn read_optional_text(path: impl AsRef<Path>) -> MemoryUpdateResult<Option<String>> {
    let path = path.as_ref();
    if !path.exists() {
        return Ok(None);
    }
    Ok(Some(fs::read_to_string(path)?))
}

fn read_memory_json<T>(memory_dir: &Path, file_name: &str) -> MemoryUpdateResult<T>
where
    T: DeserializeOwned + Default,
{
    let path = memory_dir.join(file_name);
    if !path.exists() {
        return Ok(T::default());
    }
    let content = fs::read_to_string(path)?;
    serde_json::from_str(&content)
        .map_err(|_| MemoryUpdateError::InvalidMemoryFile(file_name.to_string()))
}

fn write_pretty_json(path: impl AsRef<Path>, value: &impl Serialize) -> MemoryUpdateResult<()> {
    fs::write(path, format!("{}\n", serde_json::to_string_pretty(value)?))?;
    Ok(())
}

fn memory_file_statuses(memory_dir: &Path) -> Vec<MemoryFileStatus> {
    [
        (GLOBAL_SUMMARY_FILE, false),
        (CHARACTERS_FILE, true),
        (TIMELINE_FILE, true),
        (FORESHADOWS_FILE, true),
        (PAYOFF_LEDGER_FILE, true),
        (RISKS_FILE, true),
        (STYLE_PROFILE_FILE, true),
    ]
    .into_iter()
    .map(|(file_name, is_json)| {
        let path = memory_dir.join(file_name);
        if !path.exists() {
            return MemoryFileStatus {
                file_name: file_name.to_string(),
                exists: false,
                valid: true,
                message: "文件尚不存在，保存时会创建。".to_string(),
            };
        }
        if is_json {
            let valid = fs::read_to_string(&path)
                .ok()
                .and_then(|content| serde_json::from_str::<serde_json::Value>(&content).ok())
                .is_some();
            MemoryFileStatus {
                file_name: file_name.to_string(),
                exists: true,
                valid,
                message: if valid {
                    "JSON 格式正常。".to_string()
                } else {
                    "已有 memory 文件格式异常，请检查或备份后重试。".to_string()
                },
            }
        } else {
            MemoryFileStatus {
                file_name: file_name.to_string(),
                exists: true,
                valid: true,
                message: "Markdown 文件存在。".to_string(),
            }
        }
    })
    .collect()
}

fn normalize_memory_draft(
    mut draft: MemoryUpdateDraft,
    source: &CanonMemorySource,
) -> MemoryUpdateDraft {
    let now = Utc::now().to_rfc3339();
    draft.chapter_number = source.chapter_number;
    draft.source_chapter_file = source.source_chapter_file.clone();
    if draft.generation_mode.trim().is_empty() {
        draft.generation_mode = "standard".to_string();
    }
    draft.updated_at = now.clone();
    for character in &mut draft.characters {
        if character.updated_at.trim().is_empty() {
            character.updated_at = now.clone();
        }
        if character.last_seen_chapter <= 0 {
            character.last_seen_chapter = source.chapter_number;
        }
        if character.first_seen_chapter <= 0 {
            character.first_seen_chapter = source.chapter_number;
        }
        if character.source_chapters.is_empty() {
            character.source_chapters.push(source.chapter_number);
        }
    }
    for item in &mut draft.timeline {
        if item.chapter_number <= 0 {
            item.chapter_number = source.chapter_number;
        }
        if item.chapter_title.trim().is_empty() {
            item.chapter_title = source.chapter_metadata.title.clone();
        }
        if item.source_chapter_file.trim().is_empty() {
            item.source_chapter_file = source.source_chapter_file.clone();
        }
    }
    for item in &mut draft.foreshadows {
        if item.planted_chapter <= 0 {
            item.planted_chapter = source.chapter_number;
        }
        if item.status.trim().is_empty() {
            item.status = "pending".to_string();
        }
    }
    for item in &mut draft.payoff_ledger {
        if item.chapter_number <= 0 {
            item.chapter_number = source.chapter_number;
        }
        if item.source_chapter_file.trim().is_empty() {
            item.source_chapter_file = source.source_chapter_file.clone();
        }
    }
    for item in &mut draft.risks {
        if item.chapter_number <= 0 {
            item.chapter_number = source.chapter_number;
        }
        if item.severity.trim().is_empty() {
            item.severity = "medium".to_string();
        }
        if item.source_chapter_file.trim().is_empty() {
            item.source_chapter_file = source.source_chapter_file.clone();
        }
    }
    if draft.style_profile.source_chapters.is_empty() {
        draft
            .style_profile
            .source_chapters
            .push(source.chapter_number);
    }
    if draft.style_profile.updated_at.trim().is_empty() {
        draft.style_profile.updated_at = now;
    }
    draft
}

fn upsert_by_key<T, F>(mut existing: Vec<T>, updates: Vec<T>, key_fn: F) -> Vec<T>
where
    F: Fn(&T) -> String,
{
    let mut index_by_key: HashMap<String, usize> = HashMap::new();
    for (index, item) in existing.iter().enumerate() {
        let key = key_fn(item);
        if !key.is_empty() {
            index_by_key.insert(key, index);
        }
    }

    for item in updates {
        let key = key_fn(&item);
        if let Some(index) = index_by_key.get(&key).copied() {
            existing[index] = item;
        } else {
            if !key.is_empty() {
                index_by_key.insert(key, existing.len());
            }
            existing.push(item);
        }
    }

    existing
}

fn character_stable_key(item: &CharacterMemory) -> String {
    if !item.id.trim().is_empty() {
        return item.id.trim().to_string();
    }
    stable_key([item.name.as_str(), item.role.as_str()])
}

fn timeline_stable_key(item: &TimelineMemory) -> String {
    if !item.id.trim().is_empty() {
        return item.id.trim().to_string();
    }
    stable_key([&item.chapter_number.to_string(), item.event.as_str()])
}

fn foreshadow_stable_key(item: &ForeshadowMemory) -> String {
    if !item.id.trim().is_empty() {
        return item.id.trim().to_string();
    }
    stable_key([item.description.as_str(), &item.planted_chapter.to_string()])
}

fn payoff_stable_key(item: &PayoffMemory) -> String {
    if !item.id.trim().is_empty() {
        return item.id.trim().to_string();
    }
    stable_key([&item.chapter_number.to_string(), item.description.as_str()])
}

fn risk_stable_key(item: &RiskMemory) -> String {
    if !item.id.trim().is_empty() {
        return item.id.trim().to_string();
    }
    stable_key([
        &item.chapter_number.to_string(),
        item.r#type.as_str(),
        item.description.as_str(),
    ])
}

fn stable_key<'a>(parts: impl IntoIterator<Item = &'a str>) -> String {
    parts
        .into_iter()
        .map(|part| part.trim().to_ascii_lowercase())
        .collect::<Vec<_>>()
        .join("|")
}

fn merge_style_profile(
    existing: StyleProfileMemory,
    update: StyleProfileMemory,
) -> StyleProfileMemory {
    StyleProfileMemory {
        narrative_style: choose_non_empty(update.narrative_style, existing.narrative_style),
        sentence_density: choose_non_empty(update.sentence_density, existing.sentence_density),
        dialogue_ratio: choose_non_empty(update.dialogue_ratio, existing.dialogue_ratio),
        emotion_tone: choose_non_empty(update.emotion_tone, existing.emotion_tone),
        pacing_pattern: choose_non_empty(update.pacing_pattern, existing.pacing_pattern),
        common_techniques: choose_non_empty(update.common_techniques, existing.common_techniques),
        forbidden_expressions: choose_non_empty(
            update.forbidden_expressions,
            existing.forbidden_expressions,
        ),
        source_chapters: merge_chapter_numbers(existing.source_chapters, update.source_chapters),
        updated_at: choose_non_empty(update.updated_at, existing.updated_at),
    }
}

fn choose_non_empty(update: String, existing: String) -> String {
    if update.trim().is_empty() {
        existing
    } else {
        update
    }
}

fn merge_chapter_numbers(existing: Vec<i64>, update: Vec<i64>) -> Vec<i64> {
    let mut seen = HashSet::new();
    let mut merged = Vec::new();
    for value in existing.into_iter().chain(update) {
        if value > 0 && seen.insert(value) {
            merged.push(value);
        }
    }
    merged
}

fn update_global_summary_block(existing: &str, summary: &str) -> String {
    let block = format!(
        "{GLOBAL_SUMMARY_START_MARKER}\n\n{}\n\n{GLOBAL_SUMMARY_END_MARKER}",
        summary.trim()
    );

    match (
        existing.find(GLOBAL_SUMMARY_START_MARKER),
        existing.find(GLOBAL_SUMMARY_END_MARKER),
    ) {
        (Some(start), Some(end)) if start < end => {
            let end_after_marker = end + GLOBAL_SUMMARY_END_MARKER.len();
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

fn extract_global_summary_block(content: &str) -> Option<String> {
    let start = content.find(GLOBAL_SUMMARY_START_MARKER)?;
    let end = content.find(GLOBAL_SUMMARY_END_MARKER)?;
    if start >= end {
        return None;
    }
    let body_start = start + GLOBAL_SUMMARY_START_MARKER.len();
    Some(content[body_start..end].trim().to_string())
}

fn chapter_file_stem(chapter_number: i64) -> MemoryUpdateResult<String> {
    if chapter_number <= 0 {
        return Err(MemoryUpdateError::InvalidChapterNumber);
    }
    Ok(format!("chapter-{chapter_number:04}"))
}

fn effective_memory_timeout_seconds(timeout_seconds: u32) -> u32 {
    if timeout_seconds == 0 {
        DEFAULT_MEMORY_TIMEOUT_SECONDS
    } else {
        timeout_seconds
    }
}

fn memory_update_api_error(error: String, timeout_seconds: u32) -> String {
    if error.contains("请求超时") {
        let diagnostic = error
            .find("脱敏诊断信息：")
            .map(|index| format!("\n\n{}", &error[index..]))
            .unwrap_or_default();
        format!(
            "记忆账本更新请求超时。当前 timeout 为 {timeout_seconds} 秒，可在 API 设置中调整为 120 或 180 秒后重试。"
        ) + &diagnostic
    } else {
        error
    }
}

fn memory_update_system_prompt(mode: MemoryGenerationMode) -> String {
    match mode {
        MemoryGenerationMode::Standard => [
            "你是中文长篇小说记忆账本维护助手。只返回 JSON 对象，不要 Markdown，不要解释。",
            "只根据已入库正史章节更新记忆。草稿不能作为主内容来源，质检报告只可辅助。",
            "返回合并后的更新草案，未提及的旧记录后端会保留；不要输出 API Key、请求头、日志或提示词。",
            "字段必须包含 chapterNumber, sourceChapterFile, globalSummaryMarkdown, characters, timeline, foreshadows, payoffLedger, risks, styleProfile, updatedAt。",
        ]
        .join("\n"),
        MemoryGenerationMode::Conservative => [
            "只返回 JSON，不要解释。",
            "根据正史章节生成短记忆更新草案。每项短文本，优先保证 JSON 可解析。",
            "字段包含 chapterNumber,sourceChapterFile,globalSummaryMarkdown,characters,timeline,foreshadows,payoffLedger,risks,styleProfile,updatedAt。",
        ]
        .join("\n"),
    }
}

fn memory_update_user_prompt(
    source: &MemoryGenerationSource,
    mode: MemoryGenerationMode,
) -> String {
    let scale = match mode {
        MemoryGenerationMode::Standard => 1usize,
        MemoryGenerationMode::Conservative => 2,
    };
    format!(
        "请为第 {} 章正史更新记忆账本。只输出 JSON。\n\n项目：\n- 名称：{}\n- 类型：{}\n- 简介：{}\n\n正史章节：\n- 文件：{}\n- 元信息文件：{}\n- 标题：{}\n- 状态：{}\n- 正文摘要材料：\n{}\n\n质检报告辅助参考：\n{}\n\n小说设计摘要：\n{}\n\n项目设定摘要：\n{}\n\n大纲蓝图摘要：\n{}\n\n已有 memory 压缩摘要：\n{}\n\n输出要求：\n- globalSummaryMarkdown 写可直接放入全局摘要标记区块的 Markdown。\n- characters/timeline/foreshadows/payoffLedger/risks/styleProfile 按约定字段返回。\n- characters 每条包含 id,name,aliases,role,identity,goals,status,relationships,secrets,noBreakRules,firstSeenChapter,lastSeenChapter,sourceChapters,updatedAt。\n- 不要清空旧记忆，不要凭空总结未入库草稿，不要输出正文改写。",
        source.canon.chapter_number,
        compact_text(&source.canon.project.name, 80),
        compact_text(&source.canon.project.genre, 80),
        compact_text(&source.canon.project.summary, 160 / scale),
        source.canon.source_chapter_file,
        source.canon.source_chapter_meta_file,
        compact_text(&source.canon.chapter_metadata.title, 80),
        compact_text(&source.canon.chapter_metadata.status, 40),
        compact_text(&source.canon.chapter_content, 5200 / scale),
        source
            .canon
            .review_content
            .as_deref()
            .map(|value| compact_text(value, 1200 / scale))
            .unwrap_or_else(|| "无已保存质检报告辅助参考。".to_string()),
        novel_design_brief(&source.design, scale),
        novel_setting_brief(&source.setting, scale),
        novel_outline_brief(&source.outline, scale),
        memory_snapshot_brief(&source.memory, scale),
    )
}

fn novel_design_brief(design: &NovelDesign, scale: usize) -> String {
    [
        ("idea", design.idea.as_str(), 160usize / scale),
        ("genre", design.genre.as_str(), 80 / scale),
        ("sellingPoint", design.selling_point.as_str(), 120 / scale),
        ("readerPromise", design.reader_promise.as_str(), 120 / scale),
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
            "supportingCharacters",
            setting.supporting_characters.as_str(),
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
            "wholeBookMainline",
            outline.whole_book_mainline.as_str(),
            140usize / scale,
        ),
        (
            "next5ChaptersDetailedOutline",
            outline.next5_chapters_detailed_outline.as_str(),
            180 / scale,
        ),
        (
            "nextChapterDirection",
            outline.next_chapter_direction.as_str(),
            140 / scale,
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

fn memory_snapshot_brief(snapshot: &MemorySnapshot, scale: usize) -> String {
    format!(
        "- globalSummary: {}\n- characters: {}\n- timeline: {}\n- foreshadows: {}\n- payoffLedger: {}\n- risks: {}\n- styleProfile: {}",
        compact_text(
            &extract_global_summary_block(&snapshot.global_summary)
                .unwrap_or_else(|| snapshot.global_summary.clone()),
            500 / scale
        ),
        compact_text(&serde_json::to_string(&snapshot.characters).unwrap_or_default(), 900 / scale),
        compact_text(&serde_json::to_string(&snapshot.timeline).unwrap_or_default(), 900 / scale),
        compact_text(
            &serde_json::to_string(&snapshot.foreshadows).unwrap_or_default(),
            900 / scale
        ),
        compact_text(
            &serde_json::to_string(&snapshot.payoff_ledger).unwrap_or_default(),
            900 / scale
        ),
        compact_text(&serde_json::to_string(&snapshot.risks).unwrap_or_default(), 900 / scale),
        compact_text(
            &serde_json::to_string(&snapshot.style_profile).unwrap_or_default(),
            500 / scale
        ),
    )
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

fn parse_memory_update_json(text: &str) -> MemoryUpdateResult<MemoryUpdateDraft> {
    if let Ok(draft) = serde_json::from_str::<MemoryUpdateDraft>(text.trim()) {
        return Ok(draft);
    }

    if let Some(block) = extract_json_code_block(text) {
        if let Ok(draft) = serde_json::from_str::<MemoryUpdateDraft>(&block) {
            return Ok(draft);
        }
    }

    if let Some(object) = extract_first_json_object(text) {
        if let Ok(draft) = serde_json::from_str::<MemoryUpdateDraft>(&object) {
            return Ok(draft);
        }
    }

    Err(MemoryUpdateError::ParseFailed)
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
    use crate::project_store::{CreateProjectInput, ProjectStore};
    use std::fs;

    fn create_project(temp_dir: &Path) -> crate::project_store::Project {
        ProjectStore::new(temp_dir)
            .expect("project store")
            .create_project(CreateProjectInput {
                name: "记忆账本测试".to_string(),
                genre: "玄幻".to_string(),
                summary: "测试项目".to_string(),
            })
            .expect("create project")
    }

    fn write_canon_files(project_root: &Path) {
        let chapters_dir = project_root.join("chapters");
        fs::create_dir_all(&chapters_dir).expect("chapters dir");
        fs::write(
            chapters_dir.join("chapter-0001.md"),
            "# 第一章\n\n主角修补裂缝。",
        )
        .expect("write canon md");
        fs::write(
            chapters_dir.join("chapter-0001.json"),
            serde_json::json!({
                "chapterNumber": 1,
                "title": "第一章",
                "status": "canon",
                "contentFile": "chapter-0001.md",
                "sourceDraftFile": "chapter-0001.md",
                "sourceDraftMetaFile": "chapter-0001.json",
                "sourceReviewFile": "chapter-0001.review.json",
                "targetWords": 2500,
                "wordCount": 12,
                "importedAt": "2026-05-27T00:00:00Z",
                "updatedAt": "2026-05-27T00:00:00Z"
            })
            .to_string(),
        )
        .expect("write canon json");
    }

    fn sample_draft() -> MemoryUpdateDraft {
        MemoryUpdateDraft {
            chapter_number: 1,
            source_chapter_file: "chapter-0001.md".to_string(),
            global_summary_markdown: "第 1 章：主角在裂缝事故中出手，暴露低阶符纹也能救人的可能。"
                .to_string(),
            characters: vec![CharacterMemory {
                id: "hero".to_string(),
                name: "云澈".to_string(),
                role: "protagonist".to_string(),
                status: "已出场".to_string(),
                source_chapters: vec![1],
                updated_at: "2026-05-27T00:00:00Z".to_string(),
                ..CharacterMemory::default()
            }],
            timeline: vec![TimelineMemory {
                chapter_number: 1,
                chapter_title: "第一章".to_string(),
                event: "裂缝事故爆发，主角出手救人".to_string(),
                source_chapter_file: "chapter-0001.md".to_string(),
                ..TimelineMemory::default()
            }],
            foreshadows: vec![ForeshadowMemory {
                description: "低阶符纹能影响天幕裂缝".to_string(),
                status: "planted".to_string(),
                planted_chapter: 1,
                ..ForeshadowMemory::default()
            }],
            payoff_ledger: vec![PayoffMemory {
                chapter_number: 1,
                r#type: "救场".to_string(),
                description: "低阶符纹救下街区".to_string(),
                source_chapter_file: "chapter-0001.md".to_string(),
                ..PayoffMemory::default()
            }],
            risks: vec![RiskMemory {
                chapter_number: 1,
                r#type: "规则风险".to_string(),
                severity: "medium".to_string(),
                description: "符纹代价需要持续明确".to_string(),
                source_chapter_file: "chapter-0001.md".to_string(),
                ..RiskMemory::default()
            }],
            style_profile: StyleProfileMemory {
                narrative_style: "第三人称紧凑叙事".to_string(),
                source_chapters: vec![1],
                updated_at: "2026-05-27T00:00:00Z".to_string(),
                ..StyleProfileMemory::default()
            },
            generation_mode: "standard".to_string(),
            updated_at: "2026-05-27T00:00:00Z".to_string(),
        }
    }

    #[test]
    fn save_memory_update_upserts_memory_only_and_preserves_project_files() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let project = create_project(temp_dir.path());
        write_canon_files(&project.root_path);

        let memory_dir = project.root_path.join("memory");
        fs::write(
            memory_dir.join("global-summary.md"),
            "用户手写前言\n\n<!-- YUNYIN:GLOBAL_SUMMARY_START -->\n旧摘要\n<!-- YUNYIN:GLOBAL_SUMMARY_END -->\n\n用户手写结尾\n",
        )
        .expect("write global summary");
        fs::write(
            memory_dir.join("characters.json"),
            serde_json::to_string_pretty(&vec![CharacterMemory {
                id: "mentor".to_string(),
                name: "旧师兄".to_string(),
                role: "mentor".to_string(),
                source_chapters: vec![1],
                updated_at: "2026-05-27T00:00:00Z".to_string(),
                ..CharacterMemory::default()
            }])
            .expect("characters json"),
        )
        .expect("write characters");
        fs::write(memory_dir.join("sweet-points.json"), "[]\n").expect("write old sweet points");
        let project_json_path = project.root_path.join("project.json");
        let canon_md_path = project.root_path.join("chapters").join("chapter-0001.md");
        let canon_json_path = project.root_path.join("chapters").join("chapter-0001.json");
        let bible_path = project.root_path.join("novel-bible.md");
        let project_before = fs::read_to_string(&project_json_path).expect("project before");
        let canon_md_before = fs::read_to_string(&canon_md_path).expect("canon md before");
        let canon_json_before = fs::read_to_string(&canon_json_path).expect("canon json before");
        let bible_before = fs::read_to_string(&bible_path).expect("bible before");

        let saved = MemoryUpdateStore::new(temp_dir.path())
            .save_memory_update(SaveMemoryUpdateInput {
                project_id: project.id.clone(),
                draft: sample_draft(),
            })
            .expect("save memory update");

        assert_eq!(saved.chapter_number, 1);
        let global_summary =
            fs::read_to_string(memory_dir.join("global-summary.md")).expect("read global summary");
        assert!(global_summary.contains("用户手写前言"));
        assert!(global_summary.contains("用户手写结尾"));
        assert!(global_summary.contains("主角在裂缝事故中出手"));
        assert!(!global_summary.contains("旧摘要"));
        assert_eq!(
            global_summary
                .matches("YUNYIN:GLOBAL_SUMMARY_START")
                .count(),
            1
        );
        assert_eq!(
            global_summary.matches("YUNYIN:GLOBAL_SUMMARY_END").count(),
            1
        );

        let characters: Vec<CharacterMemory> =
            serde_json::from_str(&fs::read_to_string(memory_dir.join("characters.json")).unwrap())
                .expect("characters parse");
        assert!(characters.iter().any(|item| item.id == "mentor"));
        assert!(characters.iter().any(|item| item.id == "hero"));
        assert!(memory_dir.join("payoff-ledger.json").exists());
        assert!(memory_dir.join("sweet-points.json").exists());

        assert_eq!(
            fs::read_to_string(project_json_path).unwrap(),
            project_before
        );
        assert_eq!(fs::read_to_string(canon_md_path).unwrap(), canon_md_before);
        assert_eq!(
            fs::read_to_string(canon_json_path).unwrap(),
            canon_json_before
        );
        assert_eq!(fs::read_to_string(bible_path).unwrap(), bible_before);
    }

    #[test]
    fn save_memory_update_requires_canon_and_rejects_invalid_existing_memory() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let project = create_project(temp_dir.path());
        let store = MemoryUpdateStore::new(temp_dir.path());

        let missing_canon_error = store
            .save_memory_update(SaveMemoryUpdateInput {
                project_id: project.id.clone(),
                draft: sample_draft(),
            })
            .expect_err("canon files are required");
        assert_eq!(
            missing_canon_error.to_string(),
            "该章节尚未入库为正史，请先完成正史入库后再更新记忆账本。"
        );

        write_canon_files(&project.root_path);
        let characters_path = project.root_path.join("memory").join("characters.json");
        fs::write(&characters_path, "{ this is not json").expect("write invalid characters");
        let characters_before = fs::read_to_string(&characters_path).expect("characters before");
        let invalid_memory_error = store
            .save_memory_update(SaveMemoryUpdateInput {
                project_id: project.id,
                draft: sample_draft(),
            })
            .expect_err("invalid existing memory must block save");
        assert_eq!(
            invalid_memory_error.to_string(),
            "已有 memory 文件格式异常，请检查或备份后重试：characters.json"
        );
        assert_eq!(
            fs::read_to_string(characters_path).expect("characters after"),
            characters_before
        );
    }
}
