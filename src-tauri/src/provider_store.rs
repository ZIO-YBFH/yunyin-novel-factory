use crate::{keyring_store::ApiKeyVault, openai_compatible::OutputTokenParamMode};
use chrono::Utc;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use thiserror::Error;
use uuid::Uuid;

const DB_FILE_NAME: &str = "app.sqlite";
const KEYRING_UNAVAILABLE_MESSAGE: &str = "系统凭据服务不可用，无法安全保存 API Key";

#[derive(Debug, Error)]
pub enum ProviderStoreError {
    #[error("Provider 名称不能为空")]
    EmptyName,
    #[error("Base URL 不能为空")]
    EmptyBaseUrl,
    #[error("Provider 不存在: {0}")]
    ProviderNotFound(String),
    #[error("系统凭据删除失败，Provider 未删除: {0}")]
    KeyringDeleteFailed(String),
    #[error("SQLite 错误: {0}")]
    Sqlite(#[from] rusqlite::Error),
}

pub type ProviderStoreResult<T> = Result<T, ProviderStoreError>;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ProviderStatus {
    Untested,
    Available,
    Failed,
    Disabled,
}

impl ProviderStatus {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Untested => "untested",
            Self::Available => "available",
            Self::Failed => "failed",
            Self::Disabled => "disabled",
        }
    }

    pub(crate) fn from_str(value: &str) -> Self {
        match value {
            "available" => Self::Available,
            "failed" => Self::Failed,
            "disabled" => Self::Disabled,
            _ => Self::Untested,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ApiProvider {
    pub id: String,
    pub name: String,
    pub base_url: String,
    pub model: String,
    pub max_context: u32,
    pub max_output: u32,
    pub output_token_param_mode: OutputTokenParamMode,
    pub temperature: f64,
    pub top_p: f64,
    pub timeout_seconds: u32,
    pub notes: String,
    pub enabled: bool,
    pub status: ProviderStatus,
    pub last_tested_at: Option<String>,
    pub last_error: Option<String>,
    pub has_api_key: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CreateApiProviderInput {
    pub name: String,
    pub base_url: String,
    pub api_key: Option<String>,
    pub model: String,
    pub max_context: u32,
    pub max_output: u32,
    #[serde(default)]
    pub output_token_param_mode: OutputTokenParamMode,
    pub temperature: f64,
    pub top_p: f64,
    pub timeout_seconds: u32,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateApiProviderInput {
    pub name: String,
    pub base_url: String,
    pub api_key: Option<String>,
    pub model: String,
    pub max_context: u32,
    pub max_output: u32,
    #[serde(default)]
    pub output_token_param_mode: OutputTokenParamMode,
    pub temperature: f64,
    pub top_p: f64,
    pub timeout_seconds: u32,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProviderMutationResult {
    pub provider: ApiProvider,
    pub warning: Option<String>,
}

pub struct ProviderStore<K: ApiKeyVault> {
    data_root: PathBuf,
    key_vault: K,
}

impl<K: ApiKeyVault> ProviderStore<K> {
    pub fn new(data_root: impl AsRef<Path>, key_vault: K) -> ProviderStoreResult<Self> {
        let store = Self {
            data_root: data_root.as_ref().to_path_buf(),
            key_vault,
        };
        store.init_schema()?;
        Ok(store)
    }

    pub fn list_providers(&self) -> ProviderStoreResult<Vec<ApiProvider>> {
        let connection = self.connection()?;
        let mut statement = connection.prepare(
            "SELECT id, name, base_url, model, max_context, max_output, output_token_param_mode,
                    temperature, top_p, timeout_seconds, notes, enabled, status, last_tested_at, last_error,
                    has_api_key, created_at, updated_at
             FROM api_providers
             ORDER BY updated_at DESC",
        )?;

        let providers = statement
            .query_map([], provider_from_row)?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(providers)
    }

    pub fn create_provider(
        &self,
        input: CreateApiProviderInput,
    ) -> ProviderStoreResult<ProviderMutationResult> {
        let name = trimmed_required(input.name, ProviderStoreError::EmptyName)?;
        let base_url = normalize_base_url(&trimmed_required(
            input.base_url,
            ProviderStoreError::EmptyBaseUrl,
        )?);
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let (has_api_key, warning) = self.save_optional_api_key(&id, input.api_key);

        let provider = ApiProvider {
            id,
            name,
            base_url,
            model: input.model.trim().to_string(),
            max_context: input.max_context,
            max_output: input.max_output,
            output_token_param_mode: input.output_token_param_mode,
            temperature: input.temperature,
            top_p: input.top_p,
            timeout_seconds: input.timeout_seconds,
            notes: input.notes.trim().to_string(),
            enabled: true,
            status: ProviderStatus::Untested,
            last_tested_at: None,
            last_error: None,
            has_api_key,
            created_at: now.clone(),
            updated_at: now,
        };

        self.insert_provider(&provider)?;
        Ok(ProviderMutationResult { provider, warning })
    }

    pub fn update_provider(
        &self,
        provider_id: &str,
        input: UpdateApiProviderInput,
    ) -> ProviderStoreResult<ProviderMutationResult> {
        let mut provider = self.get_provider(provider_id)?;
        provider.name = trimmed_required(input.name, ProviderStoreError::EmptyName)?;
        provider.base_url = normalize_base_url(&trimmed_required(
            input.base_url,
            ProviderStoreError::EmptyBaseUrl,
        )?);
        provider.model = input.model.trim().to_string();
        provider.max_context = input.max_context;
        provider.max_output = input.max_output;
        provider.output_token_param_mode = input.output_token_param_mode;
        provider.temperature = input.temperature;
        provider.top_p = input.top_p;
        provider.timeout_seconds = input.timeout_seconds;
        provider.notes = input.notes.trim().to_string();
        provider.updated_at = Utc::now().to_rfc3339();

        let (has_key_update, warning) = self.save_optional_api_key(provider_id, input.api_key);
        if has_key_update {
            provider.has_api_key = true;
        } else if warning.is_some() {
            provider.has_api_key = false;
        }

        self.update_provider_record(&provider)?;
        Ok(ProviderMutationResult { provider, warning })
    }

    pub fn set_provider_enabled(
        &self,
        provider_id: &str,
        enabled: bool,
    ) -> ProviderStoreResult<ApiProvider> {
        let mut provider = self.get_provider(provider_id)?;
        provider.enabled = enabled;
        provider.status = if enabled {
            ProviderStatus::Untested
        } else {
            ProviderStatus::Disabled
        };
        provider.updated_at = Utc::now().to_rfc3339();
        self.update_provider_record(&provider)?;
        Ok(provider)
    }

    pub fn delete_provider(&self, provider_id: &str) -> ProviderStoreResult<()> {
        self.key_vault
            .delete_key(provider_id)
            .map_err(ProviderStoreError::KeyringDeleteFailed)?;
        let connection = self.connection()?;
        connection.execute(
            "DELETE FROM api_providers WHERE id = ?1",
            params![provider_id],
        )?;
        Ok(())
    }

    pub fn get_provider(&self, provider_id: &str) -> ProviderStoreResult<ApiProvider> {
        let connection = self.connection()?;
        let result = connection.query_row(
            "SELECT id, name, base_url, model, max_context, max_output, output_token_param_mode,
                    temperature, top_p, timeout_seconds, notes, enabled, status, last_tested_at, last_error,
                    has_api_key, created_at, updated_at
             FROM api_providers
             WHERE id = ?1",
            params![provider_id],
            provider_from_row,
        );

        match result {
            Ok(provider) => Ok(provider),
            Err(rusqlite::Error::QueryReturnedNoRows) => Err(ProviderStoreError::ProviderNotFound(
                provider_id.to_string(),
            )),
            Err(error) => Err(ProviderStoreError::Sqlite(error)),
        }
    }

    pub fn read_api_key(&self, provider_id: &str) -> Result<String, String> {
        self.key_vault.read_key(provider_id)
    }

    pub fn save_connection_result(
        &self,
        provider_id: &str,
        available: bool,
        message: String,
    ) -> ProviderStoreResult<ApiProvider> {
        let mut provider = self.get_provider(provider_id)?;
        provider.status = if available {
            ProviderStatus::Available
        } else {
            ProviderStatus::Failed
        };
        provider.last_tested_at = Some(Utc::now().to_rfc3339());
        provider.last_error = if available { None } else { Some(message) };
        provider.updated_at = Utc::now().to_rfc3339();
        self.update_provider_record(&provider)?;
        Ok(provider)
    }

    fn init_schema(&self) -> ProviderStoreResult<()> {
        let connection = self.connection()?;
        connection.execute(
            "CREATE TABLE IF NOT EXISTS api_providers (
                id TEXT PRIMARY KEY NOT NULL,
                name TEXT NOT NULL,
                base_url TEXT NOT NULL,
                model TEXT NOT NULL,
                max_context INTEGER NOT NULL,
                max_output INTEGER NOT NULL,
                output_token_param_mode TEXT NOT NULL DEFAULT 'auto',
                temperature REAL NOT NULL,
                top_p REAL NOT NULL,
                timeout_seconds INTEGER NOT NULL,
                notes TEXT NOT NULL,
                enabled INTEGER NOT NULL,
                status TEXT NOT NULL,
                last_tested_at TEXT,
                last_error TEXT,
                has_api_key INTEGER NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            )",
            [],
        )?;
        self.ensure_output_token_param_mode_column(&connection)?;
        Ok(())
    }

    fn connection(&self) -> ProviderStoreResult<Connection> {
        Ok(Connection::open(self.data_root.join(DB_FILE_NAME))?)
    }

    fn ensure_output_token_param_mode_column(
        &self,
        connection: &Connection,
    ) -> ProviderStoreResult<()> {
        let mut statement = connection.prepare("PRAGMA table_info(api_providers)")?;
        let columns = statement
            .query_map([], |row| row.get::<_, String>(1))?
            .collect::<Result<Vec<_>, _>>()?;
        if !columns
            .iter()
            .any(|column| column == "output_token_param_mode")
        {
            connection.execute(
                "ALTER TABLE api_providers
                 ADD COLUMN output_token_param_mode TEXT NOT NULL DEFAULT 'auto'",
                [],
            )?;
        }
        Ok(())
    }

    fn save_optional_api_key(
        &self,
        provider_id: &str,
        api_key: Option<String>,
    ) -> (bool, Option<String>) {
        let Some(api_key) = api_key else {
            return (false, None);
        };
        let api_key = api_key.trim().to_string();
        if api_key.is_empty() {
            return (false, None);
        }

        match self.key_vault.save_key(provider_id, &api_key) {
            Ok(()) => (true, None),
            Err(_) => (false, Some(KEYRING_UNAVAILABLE_MESSAGE.to_string())),
        }
    }

    fn insert_provider(&self, provider: &ApiProvider) -> ProviderStoreResult<()> {
        let connection = self.connection()?;
        let enabled = if provider.enabled { 1 } else { 0 };
        let has_api_key = if provider.has_api_key { 1 } else { 0 };
        let status = provider.status.as_str();
        let output_token_param_mode = provider.output_token_param_mode.as_str();
        connection.execute(
            "INSERT INTO api_providers (
                id, name, base_url, model, max_context, max_output, output_token_param_mode,
                temperature, top_p, timeout_seconds, notes, enabled, status, last_tested_at, last_error,
                has_api_key, created_at, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18)",
            params![
                provider.id,
                provider.name,
                provider.base_url,
                provider.model,
                provider.max_context,
                provider.max_output,
                output_token_param_mode,
                provider.temperature,
                provider.top_p,
                provider.timeout_seconds,
                provider.notes,
                enabled,
                status,
                provider.last_tested_at,
                provider.last_error,
                has_api_key,
                provider.created_at,
                provider.updated_at
            ],
        )?;
        Ok(())
    }

    fn update_provider_record(&self, provider: &ApiProvider) -> ProviderStoreResult<()> {
        let connection = self.connection()?;
        let enabled = if provider.enabled { 1 } else { 0 };
        let has_api_key = if provider.has_api_key { 1 } else { 0 };
        let status = provider.status.as_str();
        let output_token_param_mode = provider.output_token_param_mode.as_str();
        connection.execute(
            "UPDATE api_providers
             SET name = ?2,
                 base_url = ?3,
                 model = ?4,
                 max_context = ?5,
                 max_output = ?6,
                 output_token_param_mode = ?7,
                 temperature = ?8,
                 top_p = ?9,
                 timeout_seconds = ?10,
                 notes = ?11,
                 enabled = ?12,
                 status = ?13,
                 last_tested_at = ?14,
                 last_error = ?15,
                 has_api_key = ?16,
                 created_at = ?17,
                 updated_at = ?18
             WHERE id = ?1",
            params![
                provider.id,
                provider.name,
                provider.base_url,
                provider.model,
                provider.max_context,
                provider.max_output,
                output_token_param_mode,
                provider.temperature,
                provider.top_p,
                provider.timeout_seconds,
                provider.notes,
                enabled,
                status,
                provider.last_tested_at,
                provider.last_error,
                has_api_key,
                provider.created_at,
                provider.updated_at
            ],
        )?;
        Ok(())
    }
}

fn provider_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ApiProvider> {
    let output_token_param_mode: String = row.get(6)?;
    let status: String = row.get(12)?;
    Ok(ApiProvider {
        id: row.get(0)?,
        name: row.get(1)?,
        base_url: row.get(2)?,
        model: row.get(3)?,
        max_context: row.get(4)?,
        max_output: row.get(5)?,
        output_token_param_mode: OutputTokenParamMode::from_str(&output_token_param_mode),
        temperature: row.get(7)?,
        top_p: row.get(8)?,
        timeout_seconds: row.get(9)?,
        notes: row.get(10)?,
        enabled: row.get::<_, i64>(11)? != 0,
        status: ProviderStatus::from_str(&status),
        last_tested_at: row.get(13)?,
        last_error: row.get(14)?,
        has_api_key: row.get::<_, i64>(15)? != 0,
        created_at: row.get(16)?,
        updated_at: row.get(17)?,
    })
}

fn trimmed_required(value: String, error: ProviderStoreError) -> ProviderStoreResult<String> {
    let trimmed = value.trim().to_string();
    if trimmed.is_empty() {
        Err(error)
    } else {
        Ok(trimmed)
    }
}

pub fn normalize_base_url(base_url: &str) -> String {
    base_url.trim().trim_end_matches('/').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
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

    #[derive(Clone, Default)]
    struct FailingVault;

    impl ApiKeyVault for FailingVault {
        fn save_key(&self, _provider_id: &str, _api_key: &str) -> Result<(), String> {
            Err("keyring unavailable".to_string())
        }

        fn read_key(&self, _provider_id: &str) -> Result<String, String> {
            Err("keyring unavailable".to_string())
        }

        fn delete_key(&self, _provider_id: &str) -> Result<(), String> {
            Ok(())
        }
    }

    fn create_input(api_key: Option<&str>) -> CreateApiProviderInput {
        CreateApiProviderInput {
            name: "OpenAI".to_string(),
            base_url: "https://api.openai.com/v1/".to_string(),
            api_key: api_key.map(ToString::to_string),
            model: "gpt-4.1-mini".to_string(),
            max_context: 128_000,
            max_output: 4096,
            output_token_param_mode: crate::openai_compatible::OutputTokenParamMode::Auto,
            temperature: 0.7,
            top_p: 1.0,
            timeout_seconds: 30,
            notes: "test provider".to_string(),
        }
    }

    #[test]
    fn create_provider_saves_metadata_and_key_outside_sqlite() {
        let temp_dir = tempfile::tempdir().expect("create temp dir");
        let vault = MemoryVault::default();
        let store = ProviderStore::new(temp_dir.path(), vault.clone()).expect("create store");

        let result = store
            .create_provider(create_input(Some("unit-test-secret-for-test")))
            .expect("create provider");

        assert!(result.warning.is_none());
        assert_eq!(result.provider.name, "OpenAI");
        assert_eq!(result.provider.base_url, "https://api.openai.com/v1");
        assert!(result.provider.has_api_key);

        let listed = store.list_providers().expect("list providers");
        assert_eq!(listed.len(), 1);
        assert!(listed[0].has_api_key);
        assert_eq!(
            vault
                .read_key(&result.provider.id)
                .expect("read key from vault"),
            "unit-test-secret-for-test"
        );

        let sqlite_bytes = std::fs::read(temp_dir.path().join("app.sqlite")).expect("read sqlite");
        let sqlite_text = String::from_utf8_lossy(&sqlite_bytes);
        assert!(!sqlite_text.contains("unit-test-secret-for-test"));
    }

    #[test]
    fn keyring_failure_keeps_provider_but_does_not_mark_key_saved() {
        let temp_dir = tempfile::tempdir().expect("create temp dir");
        let store = ProviderStore::new(temp_dir.path(), FailingVault).expect("create store");

        let result = store
            .create_provider(create_input(Some("unit-test-never-store-this")))
            .expect("create provider");

        assert_eq!(
            result.warning.as_deref(),
            Some("系统凭据服务不可用，无法安全保存 API Key")
        );
        assert!(!result.provider.has_api_key);
    }

    #[test]
    fn update_disable_and_delete_provider_are_persisted() {
        let temp_dir = tempfile::tempdir().expect("create temp dir");
        let vault = MemoryVault::default();
        let store = ProviderStore::new(temp_dir.path(), vault.clone()).expect("create store");
        let created = store
            .create_provider(create_input(Some("unit-test-delete-me")))
            .expect("create provider")
            .provider;

        let updated = store
            .update_provider(
                &created.id,
                UpdateApiProviderInput {
                    name: "Updated".to_string(),
                    base_url: "https://example.com/v1/".to_string(),
                    api_key: None,
                    model: "custom-model".to_string(),
                    max_context: 32_000,
                    max_output: 2048,
                    output_token_param_mode:
                        crate::openai_compatible::OutputTokenParamMode::MaxCompletionTokens,
                    temperature: 0.2,
                    top_p: 0.8,
                    timeout_seconds: 15,
                    notes: "updated".to_string(),
                },
            )
            .expect("update provider")
            .provider;

        assert_eq!(updated.name, "Updated");
        assert_eq!(updated.base_url, "https://example.com/v1");
        assert_eq!(
            updated.output_token_param_mode,
            crate::openai_compatible::OutputTokenParamMode::MaxCompletionTokens
        );
        assert!(updated.has_api_key);

        let reopened = ProviderStore::new(temp_dir.path(), vault.clone()).expect("reopen store");
        let persisted = reopened
            .get_provider(&created.id)
            .expect("persisted provider");
        assert_eq!(
            persisted.output_token_param_mode,
            crate::openai_compatible::OutputTokenParamMode::MaxCompletionTokens
        );

        let disabled = store
            .set_provider_enabled(&created.id, false)
            .expect("disable provider");
        assert_eq!(disabled.status, ProviderStatus::Disabled);
        assert!(!disabled.enabled);

        store.delete_provider(&created.id).expect("delete provider");
        assert!(store.list_providers().expect("list providers").is_empty());
        assert!(vault.read_key(&created.id).is_err());
    }
}
