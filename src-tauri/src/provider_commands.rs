use crate::{
    keyring_store::SystemKeyringVault,
    openai_compatible::{
        test_chat_completions_diagnostic, test_openai_compatible_connection, ChatDiagnosticRequest,
        ConnectionTestRequest,
    },
    project_store::ProjectStore,
    provider_store::{
        ApiProvider, CreateApiProviderInput, ProviderMutationResult, ProviderStore,
        UpdateApiProviderInput,
    },
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderConnectionTestResult {
    pub provider: ApiProvider,
    pub available: bool,
    pub message: String,
    pub warning: Option<String>,
}

#[tauri::command]
pub fn list_api_providers() -> Result<Vec<ApiProvider>, String> {
    provider_store()?
        .list_providers()
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn create_api_provider(
    input: CreateApiProviderInput,
) -> Result<ProviderMutationResult, String> {
    provider_store()?
        .create_provider(input)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn update_api_provider(
    provider_id: String,
    input: UpdateApiProviderInput,
) -> Result<ProviderMutationResult, String> {
    provider_store()?
        .update_provider(&provider_id, input)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn delete_api_provider(provider_id: String) -> Result<(), String> {
    provider_store()?
        .delete_provider(&provider_id)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn set_api_provider_enabled(provider_id: String, enabled: bool) -> Result<ApiProvider, String> {
    provider_store()?
        .set_provider_enabled(&provider_id, enabled)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn test_api_provider_connection(
    provider_id: String,
) -> Result<ProviderConnectionTestResult, String> {
    let store = provider_store()?;
    let provider = store
        .get_provider(&provider_id)
        .map_err(|error| error.to_string())?;
    if !provider.enabled {
        return Ok(ProviderConnectionTestResult {
            provider,
            available: false,
            message: "Provider 已禁用，请先启用后再测试连接。".to_string(),
            warning: None,
        });
    }
    if !provider.has_api_key {
        let updated = store
            .save_connection_result(&provider_id, false, "请先填写并保存 API Key".to_string())
            .map_err(|error| error.to_string())?;
        return Ok(ProviderConnectionTestResult {
            provider: updated,
            available: false,
            message: "请先填写并保存 API Key".to_string(),
            warning: None,
        });
    }

    let api_key = match store.read_api_key(&provider_id) {
        Ok(api_key) => api_key,
        Err(_) => {
            let updated = store
                .save_connection_result(
                    &provider_id,
                    false,
                    "系统凭据服务不可用，无法安全读取 API Key".to_string(),
                )
                .map_err(|error| error.to_string())?;
            return Ok(ProviderConnectionTestResult {
                provider: updated,
                available: false,
                message: "系统凭据服务不可用，无法安全读取 API Key".to_string(),
                warning: None,
            });
        }
    };

    let test_result = test_openai_compatible_connection(ConnectionTestRequest {
        base_url: provider.base_url,
        api_key,
        model: provider.model,
        timeout_seconds: provider.timeout_seconds,
    })?;
    let updated = store
        .save_connection_result(
            &provider_id,
            test_result.available,
            test_result.message.clone(),
        )
        .map_err(|error| error.to_string())?;

    Ok(ProviderConnectionTestResult {
        provider: updated,
        available: test_result.available,
        message: test_result.message,
        warning: test_result.warning,
    })
}

#[tauri::command]
pub async fn test_api_provider_chat_completion(
    provider_id: String,
) -> Result<ProviderConnectionTestResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        test_api_provider_chat_completion_inner(provider_id)
    })
    .await
    .map_err(|error| format!("聊天接口诊断后台任务失败: {error}"))?
}

fn test_api_provider_chat_completion_inner(
    provider_id: String,
) -> Result<ProviderConnectionTestResult, String> {
    let store = provider_store()?;
    let provider = store
        .get_provider(&provider_id)
        .map_err(|error| error.to_string())?;
    if !provider.enabled {
        return Ok(ProviderConnectionTestResult {
            provider,
            available: false,
            message: "Provider 已禁用，请先启用后再测试聊天接口。".to_string(),
            warning: None,
        });
    }
    if !provider.has_api_key {
        return Ok(ProviderConnectionTestResult {
            provider,
            available: false,
            message: "请先填写并保存 API Key".to_string(),
            warning: None,
        });
    }

    let api_key = match store.read_api_key(&provider_id) {
        Ok(api_key) => api_key,
        Err(_) => {
            return Ok(ProviderConnectionTestResult {
                provider,
                available: false,
                message: "系统凭据服务不可用，无法安全读取 API Key".to_string(),
                warning: None,
            });
        }
    };

    let diagnostic = test_chat_completions_diagnostic(ChatDiagnosticRequest {
        provider_name: provider.name.clone(),
        base_url: provider.base_url.clone(),
        api_key,
        model: provider.model.clone(),
        timeout_seconds: provider.timeout_seconds,
    })?;

    Ok(ProviderConnectionTestResult {
        provider,
        available: diagnostic.available,
        message: diagnostic.message,
        warning: None,
    })
}

fn provider_store() -> Result<ProviderStore<SystemKeyringVault>, String> {
    let data_root = ProjectStore::active_data_root().map_err(|error| error.to_string())?;
    ProviderStore::new(data_root, SystemKeyringVault).map_err(|error| error.to_string())
}
