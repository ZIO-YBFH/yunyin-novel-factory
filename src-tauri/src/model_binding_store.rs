use crate::{openai_compatible::OutputTokenParamMode, provider_store::ProviderStatus};
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use thiserror::Error;

const DB_FILE_NAME: &str = "app.sqlite";

#[derive(Debug, Error)]
pub enum ModelBindingError {
    #[error("未知模块: {0}")]
    UnknownModule(String),
    #[error("Provider 已不存在")]
    ProviderMissing,
    #[error("Provider 已禁用")]
    ProviderDisabled,
    #[error("不能绑定已禁用 Provider")]
    CannotBindDisabledProvider,
    #[error("该模块尚未绑定模型，请先在 API 设置中完成模块绑定。")]
    UnboundModule,
    #[error("SQLite 错误: {0}")]
    Sqlite(#[from] rusqlite::Error),
}

pub type ModelBindingResult<T> = Result<T, ModelBindingError>;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ModelBindingModule {
    pub module_key: String,
    pub label: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ModelBinding {
    pub module_key: String,
    pub provider_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum BindingViewState {
    Unbound,
    Bound,
    ProviderDisabled,
    ProviderMissing,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SanitizedProvider {
    pub provider_id: String,
    pub name: String,
    pub base_url: String,
    pub model: String,
    pub max_context: u32,
    pub max_output: u32,
    pub output_token_param_mode: OutputTokenParamMode,
    pub temperature: f64,
    pub top_p: f64,
    pub timeout_seconds: u32,
    pub enabled: bool,
    pub status: ProviderStatus,
    pub has_api_key: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ModelBindingView {
    pub module_key: String,
    pub label: String,
    pub description: String,
    pub provider_id: Option<String>,
    pub provider: Option<SanitizedProvider>,
    pub state: BindingViewState,
    pub message: String,
}

pub struct ModelBindingStore {
    data_root: PathBuf,
}

impl ModelBindingStore {
    pub fn new(data_root: impl AsRef<Path>) -> ModelBindingResult<Self> {
        let store = Self {
            data_root: data_root.as_ref().to_path_buf(),
        };
        store.init_schema()?;
        Ok(store)
    }

    pub fn list_binding_views(&self) -> ModelBindingResult<Vec<ModelBindingView>> {
        fixed_model_binding_modules()
            .into_iter()
            .map(|module| self.binding_view_for_module(&module))
            .collect()
    }

    pub fn save_model_binding(
        &self,
        module_key: &str,
        provider_id: &str,
    ) -> ModelBindingResult<ModelBinding> {
        ensure_known_module(module_key)?;
        let provider = self
            .provider_by_id(provider_id)?
            .ok_or(ModelBindingError::ProviderMissing)?;
        if !provider.enabled {
            return Err(ModelBindingError::CannotBindDisabledProvider);
        }

        let now = Utc::now().to_rfc3339();
        let existing = self.binding_by_module(module_key)?;
        let binding = ModelBinding {
            module_key: module_key.to_string(),
            provider_id: Some(provider_id.to_string()),
            created_at: existing
                .as_ref()
                .map(|binding| binding.created_at.clone())
                .unwrap_or_else(|| now.clone()),
            updated_at: now,
        };

        let connection = self.connection()?;
        connection.execute(
            "INSERT INTO model_bindings (module_key, provider_id, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(module_key) DO UPDATE SET
                provider_id = excluded.provider_id,
                updated_at = excluded.updated_at",
            params![
                binding.module_key,
                binding.provider_id,
                binding.created_at,
                binding.updated_at
            ],
        )?;

        Ok(binding)
    }

    pub fn clear_model_binding(&self, module_key: &str) -> ModelBindingResult<()> {
        ensure_known_module(module_key)?;
        let connection = self.connection()?;
        connection.execute(
            "DELETE FROM model_bindings WHERE module_key = ?1",
            params![module_key],
        )?;
        Ok(())
    }

    pub fn resolve_model_binding(&self, module_key: &str) -> ModelBindingResult<SanitizedProvider> {
        ensure_known_module(module_key)?;
        let Some(binding) = self.binding_by_module(module_key)? else {
            return Err(ModelBindingError::UnboundModule);
        };
        let Some(provider_id) = binding.provider_id else {
            return Err(ModelBindingError::UnboundModule);
        };
        let provider = self
            .provider_by_id(&provider_id)?
            .ok_or(ModelBindingError::ProviderMissing)?;
        if !provider.enabled {
            return Err(ModelBindingError::ProviderDisabled);
        }
        Ok(provider)
    }

    fn init_schema(&self) -> ModelBindingResult<()> {
        let connection = self.connection()?;
        connection.execute(
            "CREATE TABLE IF NOT EXISTS model_bindings (
                module_key TEXT PRIMARY KEY NOT NULL,
                provider_id TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            )",
            [],
        )?;
        Ok(())
    }

    fn connection(&self) -> ModelBindingResult<Connection> {
        Ok(Connection::open(self.data_root.join(DB_FILE_NAME))?)
    }

    fn binding_view_for_module(
        &self,
        module: &ModelBindingModule,
    ) -> ModelBindingResult<ModelBindingView> {
        let binding = self.binding_by_module(&module.module_key)?;
        let provider_id = binding.and_then(|binding| binding.provider_id);
        let Some(provider_id) = provider_id else {
            return Ok(ModelBindingView {
                module_key: module.module_key.clone(),
                label: module.label.clone(),
                description: module.description.clone(),
                provider_id: None,
                provider: None,
                state: BindingViewState::Unbound,
                message: "该模块尚未绑定模型".to_string(),
            });
        };

        match self.provider_by_id(&provider_id)? {
            Some(provider) if provider.enabled => Ok(ModelBindingView {
                module_key: module.module_key.clone(),
                label: module.label.clone(),
                description: module.description.clone(),
                provider_id: Some(provider_id),
                provider: Some(provider),
                state: BindingViewState::Bound,
                message: "已绑定".to_string(),
            }),
            Some(provider) => Ok(ModelBindingView {
                module_key: module.module_key.clone(),
                label: module.label.clone(),
                description: module.description.clone(),
                provider_id: Some(provider_id),
                provider: Some(provider),
                state: BindingViewState::ProviderDisabled,
                message: "Provider 已禁用".to_string(),
            }),
            None => Ok(ModelBindingView {
                module_key: module.module_key.clone(),
                label: module.label.clone(),
                description: module.description.clone(),
                provider_id: Some(provider_id),
                provider: None,
                state: BindingViewState::ProviderMissing,
                message: "Provider 已不存在".to_string(),
            }),
        }
    }

    fn binding_by_module(&self, module_key: &str) -> ModelBindingResult<Option<ModelBinding>> {
        let connection = self.connection()?;
        Ok(connection
            .query_row(
                "SELECT module_key, provider_id, created_at, updated_at
                 FROM model_bindings
                 WHERE module_key = ?1",
                params![module_key],
                |row| {
                    Ok(ModelBinding {
                        module_key: row.get(0)?,
                        provider_id: row.get(1)?,
                        created_at: row.get(2)?,
                        updated_at: row.get(3)?,
                    })
                },
            )
            .optional()?)
    }

    fn provider_by_id(&self, provider_id: &str) -> ModelBindingResult<Option<SanitizedProvider>> {
        let connection = self.connection()?;
        Ok(connection
            .query_row(
                "SELECT id, name, base_url, model, max_context, max_output, output_token_param_mode,
                        temperature, top_p, timeout_seconds, enabled, status, has_api_key
                 FROM api_providers
                 WHERE id = ?1",
                params![provider_id],
                |row| {
                    let output_token_param_mode: String = row.get(6)?;
                    let status: String = row.get(11)?;
                    Ok(SanitizedProvider {
                        provider_id: row.get(0)?,
                        name: row.get(1)?,
                        base_url: row.get(2)?,
                        model: row.get(3)?,
                        max_context: row.get(4)?,
                        max_output: row.get(5)?,
                        output_token_param_mode: OutputTokenParamMode::from_str(
                            &output_token_param_mode,
                        ),
                        temperature: row.get(7)?,
                        top_p: row.get(8)?,
                        timeout_seconds: row.get(9)?,
                        enabled: row.get::<_, i64>(10)? != 0,
                        status: ProviderStatus::from_str(&status),
                        has_api_key: row.get::<_, i64>(12)? != 0,
                    })
                },
            )
            .optional()?)
    }
}

pub fn fixed_model_binding_modules() -> Vec<ModelBindingModule> {
    vec![
        module(
            "novel_positioning",
            "小说定位",
            "生成作品定位、目标读者、核心卖点。",
        ),
        module(
            "setting_generation",
            "设定生成",
            "生成基础设定、世界规则和角色底盘。",
        ),
        module(
            "outline_generation",
            "大纲生成",
            "生成全书、分卷或滚动大纲。",
        ),
        module(
            "single_chapter_writing",
            "单章写作",
            "生成单章场景卡和正文草稿。",
        ),
        module(
            "continuous_writing",
            "连续续写",
            "连续生成多章草稿的默认模型。",
        ),
        module(
            "chapter_review",
            "章节质检",
            "检查章节承接、设定、节奏和风险。",
        ),
        module(
            "memory_update",
            "记忆更新",
            "从正史章节中提取并更新结构化记忆。",
        ),
        module(
            "summary_compression",
            "摘要压缩",
            "压缩章节摘要和上下文材料。",
        ),
        module(
            "rewrite_polish",
            "改写润色",
            "对草稿进行改写、润色和局部增强。",
        ),
    ]
}

fn module(module_key: &str, label: &str, description: &str) -> ModelBindingModule {
    ModelBindingModule {
        module_key: module_key.to_string(),
        label: label.to_string(),
        description: description.to_string(),
    }
}

fn ensure_known_module(module_key: &str) -> ModelBindingResult<()> {
    if fixed_model_binding_modules()
        .iter()
        .any(|module| module.module_key == module_key)
    {
        Ok(())
    } else {
        Err(ModelBindingError::UnknownModule(module_key.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        keyring_store::ApiKeyVault,
        provider_store::{CreateApiProviderInput, ProviderStore},
    };
    use std::{cell::RefCell, collections::HashMap, rc::Rc};

    #[derive(Clone, Default)]
    struct MemoryVault {
        keys: Rc<RefCell<HashMap<String, String>>>,
    }

    impl ApiKeyVault for MemoryVault {
        fn save_key(&self, provider_id: &str, api_key: &str) -> Result<(), String> {
            self.keys
                .borrow_mut()
                .insert(provider_id.to_string(), api_key.to_string());
            Ok(())
        }

        fn read_key(&self, provider_id: &str) -> Result<String, String> {
            self.keys
                .borrow()
                .get(provider_id)
                .cloned()
                .ok_or_else(|| "missing key".to_string())
        }

        fn delete_key(&self, provider_id: &str) -> Result<(), String> {
            self.keys.borrow_mut().remove(provider_id);
            Ok(())
        }
    }

    fn create_provider(data_root: &std::path::Path, name: &str) -> String {
        let provider_store = ProviderStore::new(data_root, MemoryVault::default()).expect("store");
        provider_store
            .create_provider(CreateApiProviderInput {
                name: name.to_string(),
                base_url: "https://api.openai.com/v1".to_string(),
                api_key: Some("sk-test".to_string()),
                model: "gpt-test".to_string(),
                max_context: 128_000,
                max_output: 4096,
                output_token_param_mode: OutputTokenParamMode::Auto,
                temperature: 0.7,
                top_p: 1.0,
                timeout_seconds: 30,
                notes: String::new(),
            })
            .expect("create provider")
            .provider
            .id
    }

    #[test]
    fn fixed_modules_are_available() {
        let modules = fixed_model_binding_modules();

        assert_eq!(modules.len(), 9);
        assert!(modules
            .iter()
            .any(|module| module.module_key == "single_chapter_writing"));
        assert!(modules.iter().any(|module| module.label == "章节质检"));
    }

    #[test]
    fn save_binding_persists_and_resolves_sanitized_provider() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let provider_id = create_provider(temp_dir.path(), "OpenAI");
        let store = ModelBindingStore::new(temp_dir.path()).expect("binding store");

        store
            .save_model_binding("single_chapter_writing", &provider_id)
            .expect("save binding");

        let views = store.list_binding_views().expect("list views");
        let writing = views
            .iter()
            .find(|view| view.module_key == "single_chapter_writing")
            .expect("writing view");
        assert_eq!(writing.state, BindingViewState::Bound);
        assert_eq!(
            writing.provider.as_ref().expect("provider").provider_id,
            provider_id
        );

        let resolved = store
            .resolve_model_binding("single_chapter_writing")
            .expect("resolve binding");
        assert_eq!(resolved.provider_id, provider_id);
        assert_eq!(resolved.name, "OpenAI");
        assert_eq!(resolved.model, "gpt-test");
        assert!(resolved.has_api_key);
    }

    #[test]
    fn disabled_and_deleted_provider_are_reported_without_crashing() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let vault = MemoryVault::default();
        let provider_store = ProviderStore::new(temp_dir.path(), vault).expect("provider store");
        let provider_id = provider_store
            .create_provider(CreateApiProviderInput {
                name: "Provider".to_string(),
                base_url: "https://api.openai.com/v1".to_string(),
                api_key: Some("sk-test".to_string()),
                model: "gpt-test".to_string(),
                max_context: 128_000,
                max_output: 4096,
                output_token_param_mode: OutputTokenParamMode::Auto,
                temperature: 0.7,
                top_p: 1.0,
                timeout_seconds: 30,
                notes: String::new(),
            })
            .expect("create provider")
            .provider
            .id;
        let store = ModelBindingStore::new(temp_dir.path()).expect("binding store");
        store
            .save_model_binding("chapter_review", &provider_id)
            .expect("save binding");

        provider_store
            .set_provider_enabled(&provider_id, false)
            .expect("disable provider");
        let disabled_view = store
            .list_binding_views()
            .expect("views")
            .into_iter()
            .find(|view| view.module_key == "chapter_review")
            .expect("chapter review");
        assert_eq!(disabled_view.state, BindingViewState::ProviderDisabled);
        assert_eq!(disabled_view.message, "Provider 已禁用");
        assert_eq!(
            store
                .resolve_model_binding("chapter_review")
                .expect_err("disabled provider should not resolve")
                .to_string(),
            "Provider 已禁用"
        );

        provider_store
            .delete_provider(&provider_id)
            .expect("delete provider");
        let missing_view = store
            .list_binding_views()
            .expect("views")
            .into_iter()
            .find(|view| view.module_key == "chapter_review")
            .expect("chapter review");
        assert_eq!(missing_view.state, BindingViewState::ProviderMissing);
        assert_eq!(missing_view.message, "Provider 已不存在");
    }

    #[test]
    fn cannot_bind_disabled_provider_and_can_clear_binding() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let vault = MemoryVault::default();
        let provider_store = ProviderStore::new(temp_dir.path(), vault).expect("provider store");
        let provider_id = provider_store
            .create_provider(CreateApiProviderInput {
                name: "Provider".to_string(),
                base_url: "https://api.openai.com/v1".to_string(),
                api_key: Some("sk-test".to_string()),
                model: "gpt-test".to_string(),
                max_context: 128_000,
                max_output: 4096,
                output_token_param_mode: OutputTokenParamMode::Auto,
                temperature: 0.7,
                top_p: 1.0,
                timeout_seconds: 30,
                notes: String::new(),
            })
            .expect("create provider")
            .provider
            .id;
        provider_store
            .set_provider_enabled(&provider_id, false)
            .expect("disable provider");

        let store = ModelBindingStore::new(temp_dir.path()).expect("binding store");
        assert_eq!(
            store
                .save_model_binding("memory_update", &provider_id)
                .expect_err("disabled provider cannot be selected")
                .to_string(),
            "不能绑定已禁用 Provider"
        );

        provider_store
            .set_provider_enabled(&provider_id, true)
            .expect("enable provider");
        store
            .save_model_binding("memory_update", &provider_id)
            .expect("save binding");
        store
            .clear_model_binding("memory_update")
            .expect("clear binding");

        let view = store
            .list_binding_views()
            .expect("views")
            .into_iter()
            .find(|view| view.module_key == "memory_update")
            .expect("memory update");
        assert_eq!(view.state, BindingViewState::Unbound);
        assert_eq!(view.message, "该模块尚未绑定模型");
    }
}
