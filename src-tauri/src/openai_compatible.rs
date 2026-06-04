use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OutputTokenParamMode {
    Auto,
    MaxTokens,
    MaxCompletionTokens,
    None,
}

impl Default for OutputTokenParamMode {
    fn default() -> Self {
        Self::Auto
    }
}

impl OutputTokenParamMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::MaxTokens => "max_tokens",
            Self::MaxCompletionTokens => "max_completion_tokens",
            Self::None => "none",
        }
    }

    pub fn from_str(value: &str) -> Self {
        match value {
            "max_tokens" => Self::MaxTokens,
            "max_completion_tokens" => Self::MaxCompletionTokens,
            "none" => Self::None,
            _ => Self::Auto,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ConnectionTestRequest {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    pub timeout_seconds: u32,
}

#[derive(Debug, Clone)]
pub struct ChatCompletionRequest {
    pub provider_name: String,
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    pub system_prompt: String,
    pub user_prompt: String,
    pub max_tokens: u32,
    pub output_token_param_mode: OutputTokenParamMode,
    pub include_temperature: bool,
    pub include_top_p: bool,
    pub temperature: f64,
    pub top_p: f64,
    pub timeout_seconds: u32,
}

#[derive(Debug, Clone)]
pub struct ChatDiagnosticRequest {
    pub provider_name: String,
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    pub timeout_seconds: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionTestResult {
    pub available: bool,
    pub message: String,
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ChatDiagnosticResult {
    pub available: bool,
    pub message: String,
}

pub fn test_openai_compatible_connection(
    request: ConnectionTestRequest,
) -> Result<ConnectionTestResult, String> {
    let base_url = request.base_url.trim().trim_end_matches('/').to_string();
    if base_url.is_empty() {
        return Ok(failed("Base URL 不能为空"));
    }
    if base_url.to_ascii_lowercase().contains("/chat/completions") {
        return Ok(failed(
            "Base URL 请只填写到 /v1，不要包含 /chat/completions。",
        ));
    }
    if request.api_key.trim().is_empty() {
        return Ok(failed("请先填写并保存 API Key"));
    }

    let client = Client::builder()
        .timeout(Duration::from_secs(u64::from(
            request.timeout_seconds.max(1),
        )))
        .build()
        .map_err(|error| sanitize_error(error.to_string()))?;

    let models_probe = probe_models(&client, &base_url, &request.api_key, request.model.trim());
    match models_probe {
        ProbeOutcome::Available { warning } => {
            return Ok(ConnectionTestResult {
                available: true,
                message: "连接成功：模型列表接口可用。".to_string(),
                warning,
            });
        }
        ProbeOutcome::Failed { .. } => {}
    }

    let chat_probe =
        probe_chat_completions(&client, &base_url, &request.api_key, request.model.trim());
    match chat_probe {
        ProbeOutcome::Available { .. } => Ok(ConnectionTestResult {
            available: true,
            message: "连接成功：模型列表接口不可用，但聊天补全接口可用。".to_string(),
            warning: None,
        }),
        ProbeOutcome::Failed { .. } => Ok(failed(
            "连接失败：/models 与 /chat/completions 均不可用，请检查 Base URL、API Key、模型名或服务商端点。",
        )),
    }
}

pub fn test_chat_completions_diagnostic(
    request: ChatDiagnosticRequest,
) -> Result<ChatDiagnosticResult, String> {
    let base_url = request.base_url.trim().trim_end_matches('/').to_string();
    if base_url.is_empty() {
        return Ok(chat_diagnostic_failed("Base URL 不能为空"));
    }
    if base_url.to_ascii_lowercase().contains("/chat/completions") {
        return Ok(chat_diagnostic_failed(
            "Base URL 请只填写到 /v1，不要包含 /chat/completions。",
        ));
    }
    if request.api_key.trim().is_empty() {
        return Ok(chat_diagnostic_failed("请先填写并保存 API Key"));
    }
    if request.model.trim().is_empty() {
        return Ok(chat_diagnostic_failed(
            "模型名不能为空，请先在 Provider 中填写模型名。",
        ));
    }

    let client = Client::builder()
        .timeout(Duration::from_secs(u64::from(
            request.timeout_seconds.max(1),
        )))
        .build()
        .map_err(|error| sanitize_error(error.to_string()))?;
    let body = chat_diagnostic_body(&request);
    let response = match post_chat_completions(&client, &base_url, request.api_key.trim(), &body) {
        Ok(response) => response,
        Err(error) => {
            return Ok(ChatDiagnosticResult {
                available: false,
                message: format!(
                    "聊天接口不可用：无 HTTP 状态码，{}。实际发送 model: {}",
                    sanitize_sensitive_text(&error, request.api_key.trim()),
                    sanitize_sensitive_text(request.model.trim(), request.api_key.trim())
                ),
            });
        }
    };

    let status = response.status();
    let response_body = response
        .text()
        .map_err(|_| "API 请求失败：无法读取服务返回内容。".to_string())?;
    if !status.is_success() {
        return Ok(ChatDiagnosticResult {
            available: false,
            message: format!(
                "聊天接口不可用：HTTP {}，{}。实际发送 model: {}",
                status.as_u16(),
                response_body_preview(&response_body, request.api_key.trim()),
                sanitize_sensitive_text(request.model.trim(), request.api_key.trim())
            ),
        });
    }

    if serde_json::from_str::<serde_json::Value>(&response_body).is_err() {
        return Ok(ChatDiagnosticResult {
            available: false,
            message: format!(
                "聊天接口不可用：HTTP {}，服务返回非 JSON。实际发送 model: {}",
                status.as_u16(),
                sanitize_sensitive_text(request.model.trim(), request.api_key.trim())
            ),
        });
    }

    Ok(ChatDiagnosticResult {
        available: true,
        message: format!(
            "聊天接口可用。实际发送 model: {}",
            sanitize_sensitive_text(request.model.trim(), request.api_key.trim())
        ),
    })
}

pub fn send_chat_completion(request: ChatCompletionRequest) -> Result<String, String> {
    let base_url = request.base_url.trim().trim_end_matches('/').to_string();
    if base_url.is_empty() {
        return Err("Base URL 不能为空".to_string());
    }
    if base_url.to_ascii_lowercase().contains("/chat/completions") {
        return Err("Base URL 请只填写到 /v1，不要包含 /chat/completions。".to_string());
    }
    if request.api_key.trim().is_empty() {
        return Err("Provider 没有 API Key，请先在 API 设置中保存 API Key。".to_string());
    }
    if request.model.trim().is_empty() {
        return Err("模型名不能为空，请先在 Provider 中填写模型名。".to_string());
    }

    let client = Client::builder()
        .timeout(Duration::from_secs(u64::from(
            request.timeout_seconds.max(1),
        )))
        .build()
        .map_err(|error| sanitize_error(error.to_string()))?;
    let attempts = output_token_attempts(request.output_token_param_mode);
    for (index, mode) in attempts.iter().enumerate() {
        let body = chat_completion_body(&request, *mode);
        let response = post_chat_completions(&client, &base_url, request.api_key.trim(), &body)
            .map_err(|error| {
                format!(
                    "{}\n\n{}",
                    sanitize_sensitive_text(&error, request.api_key.trim()),
                    chat_completion_diagnostics(None, &request, *mode, &body, None)
                )
            })?;

        let status = response.status();
        let response_body = response
            .text()
            .map_err(|_| "API 请求失败：无法读取服务返回内容。".to_string())?;
        if !status.is_success() {
            if request.output_token_param_mode == OutputTokenParamMode::Auto
                && is_output_token_param_error(status.as_u16(), &response_body)
                && index + 1 < attempts.len()
            {
                continue;
            }

            return Err(chat_completion_status_error(
                status.as_u16(),
                &response_body,
                &request,
                *mode,
                &body,
            ));
        }

        return extract_chat_completion_content(&response_body);
    }

    Err(
        "API 请求失败：当前服务可能不兼容该输出 token 参数，请切换输出 token 参数模式后重试。"
            .to_string(),
    )
}

fn chat_completion_body(
    request: &ChatCompletionRequest,
    output_token_param_mode: OutputTokenParamMode,
) -> serde_json::Value {
    let mut body = serde_json::json!({
        "model": request.model.trim(),
        "messages": [
            {
                "role": "system",
                "content": request.system_prompt
            },
            {
                "role": "user",
                "content": request.user_prompt
            }
        ],
        "stream": false
    });

    let output_limit = request.max_tokens.max(1);
    if let Some(object) = body.as_object_mut() {
        if request.include_temperature {
            object.insert(
                "temperature".to_string(),
                serde_json::json!(request.temperature),
            );
        }
        if request.include_top_p {
            object.insert("top_p".to_string(), serde_json::json!(request.top_p));
        }
        match output_token_param_mode {
            OutputTokenParamMode::MaxTokens => {
                object.insert("max_tokens".to_string(), serde_json::json!(output_limit));
            }
            OutputTokenParamMode::MaxCompletionTokens => {
                object.insert(
                    "max_completion_tokens".to_string(),
                    serde_json::json!(output_limit),
                );
            }
            OutputTokenParamMode::Auto | OutputTokenParamMode::None => {}
        }
    }

    body
}

fn chat_diagnostic_body(request: &ChatDiagnosticRequest) -> serde_json::Value {
    serde_json::json!({
        "model": request.model.trim(),
        "messages": [
            {
                "role": "user",
                "content": "ping"
            }
        ],
        "stream": false
    })
}

fn output_token_attempts(mode: OutputTokenParamMode) -> Vec<OutputTokenParamMode> {
    match mode {
        OutputTokenParamMode::Auto => vec![
            OutputTokenParamMode::MaxTokens,
            OutputTokenParamMode::MaxCompletionTokens,
            OutputTokenParamMode::None,
        ],
        other => vec![other],
    }
}

fn extract_chat_completion_content(body: &str) -> Result<String, String> {
    let json: serde_json::Value = serde_json::from_str(body)
        .map_err(|_| "API 请求失败：服务返回内容不是有效 JSON。".to_string())?;
    let content = json
        .get("choices")
        .and_then(|choices| choices.as_array())
        .and_then(|choices| choices.first())
        .and_then(|choice| choice.get("message"))
        .and_then(|message| message.get("content"))
        .and_then(|content| content.as_str())
        .or_else(|| {
            json.get("choices")
                .and_then(|choices| choices.as_array())
                .and_then(|choices| choices.first())
                .and_then(|choice| choice.get("text"))
                .and_then(|content| content.as_str())
        })
        .unwrap_or_default()
        .trim()
        .to_string();

    if content.is_empty() {
        Err("模型返回空内容。".to_string())
    } else {
        Ok(content)
    }
}

fn chat_completion_status_error(
    status: u16,
    response_body: &str,
    request: &ChatCompletionRequest,
    output_token_param_mode: OutputTokenParamMode,
    request_body: &serde_json::Value,
) -> String {
    let model_hint = "如果连接测试成功但生成失败，请确认模型名是否与服务商实际 chat/completions 支持的模型名一致。";
    let message = if status == 504 {
        format!("API 请求失败：服务端返回 HTTP 504。连接测试正常，但真实生成请求在服务端失败。请尝试：1. 将最大输出调低到 1024 或 2000；2. 将 timeout 设置为 180 秒；3. 在 API 设置中把输出 token 参数模式切换为 max_completion_tokens；4. 如果仍失败，切换为不发送输出 token 参数；5. {model_hint}")
    } else if is_output_token_param_error(status, response_body) {
        format!("API 请求失败：当前服务可能不兼容该输出 token 参数，请切换输出 token 参数模式后重试。{model_hint}")
    } else {
        format!("API 请求失败：服务返回 HTTP {status}。{model_hint}")
    };

    format!(
        "{message}\n\n{}",
        chat_completion_diagnostics(
            Some(status),
            request,
            output_token_param_mode,
            request_body,
            Some(response_body),
        )
    )
}

fn is_output_token_param_error(status: u16, body: &str) -> bool {
    if !matches!(status, 400 | 422) {
        return false;
    }

    let body = body.to_ascii_lowercase();
    body.contains("max_tokens")
        || body.contains("max_completion_tokens")
        || body.contains("unsupported")
        || body.contains("unrecognized")
        || body.contains("invalid")
}

fn chat_completion_diagnostics(
    status: Option<u16>,
    request: &ChatCompletionRequest,
    output_token_param_mode: OutputTokenParamMode,
    request_body: &serde_json::Value,
    response_body: Option<&str>,
) -> String {
    let request_body_text = request_body.to_string();
    let response_preview = response_body
        .map(|body| response_body_preview(body, request.api_key.trim()))
        .unwrap_or_else(|| "无服务端返回体。".to_string());

    [
        "脱敏诊断信息：".to_string(),
        "endpoint: /chat/completions".to_string(),
        format!(
            "httpStatus: {}",
            status
                .map(|value| value.to_string())
                .unwrap_or_else(|| "无 HTTP 状态码".to_string())
        ),
        format!(
            "Provider: {}",
            sanitize_sensitive_text(&request.provider_name, request.api_key.trim())
        ),
        format!(
            "actualModel: {}",
            sanitize_sensitive_text(request.model.trim(), request.api_key.trim())
        ),
        format!("timeoutSeconds: {}", request.timeout_seconds.max(1)),
        format!("outputTokenParamMode: {}", output_token_param_mode.as_str()),
        format!(
            "sentTemperature: {}",
            request_body.get("temperature").is_some()
        ),
        format!("sentTopP: {}", request_body.get("top_p").is_some()),
        format!(
            "sentMaxTokens: {}",
            request_body.get("max_tokens").is_some()
        ),
        format!(
            "sentMaxCompletionTokens: {}",
            request_body.get("max_completion_tokens").is_some()
        ),
        format!("requestBodyChars: {}", request_body_text.chars().count()),
        "messages: 2".to_string(),
        "messageRoles: system, user".to_string(),
        format!(
            "messageContentChars: system={}, user={}",
            request.system_prompt.chars().count(),
            request.user_prompt.chars().count()
        ),
        format!(
            "containsOutputTokenParam: {}",
            output_token_param_label(request_body)
        ),
        format!("responseBodyPreview: {response_preview}"),
    ]
    .join("\n")
}

fn output_token_param_label(request_body: &serde_json::Value) -> &'static str {
    if request_body.get("max_tokens").is_some() {
        "max_tokens"
    } else if request_body.get("max_completion_tokens").is_some() {
        "max_completion_tokens"
    } else {
        "none"
    }
}

enum ProbeOutcome {
    Available { warning: Option<String> },
    Failed,
}

fn probe_models(client: &Client, base_url: &str, api_key: &str, model: &str) -> ProbeOutcome {
    let url = format!("{base_url}/models");
    let response = match client.get(url).bearer_auth(api_key).send() {
        Ok(response) => response,
        Err(error) if error.is_timeout() => return ProbeOutcome::Failed,
        Err(error) => {
            let _ = sanitize_error(error.to_string());
            return ProbeOutcome::Failed;
        }
    };

    response_to_json_probe(response, model)
}

fn probe_chat_completions(
    client: &Client,
    base_url: &str,
    api_key: &str,
    model: &str,
) -> ProbeOutcome {
    if model.is_empty() {
        return ProbeOutcome::Failed;
    }

    let body = serde_json::json!({
        "model": model,
        "messages": [
            {
                "role": "user",
                "content": "ping"
            }
        ],
        "max_tokens": 1,
        "stream": false
    });
    let response = match post_chat_completions(client, base_url, api_key, &body) {
        Ok(response) => response,
        Err(_) => return ProbeOutcome::Failed,
    };

    response_to_json_probe(response, "")
}

fn post_chat_completions(
    client: &Client,
    base_url: &str,
    api_key: &str,
    body: &serde_json::Value,
) -> Result<reqwest::blocking::Response, String> {
    let url = format!("{base_url}/chat/completions");
    client
        .post(url)
        .bearer_auth(api_key)
        .json(body)
        .send()
        .map_err(|error| {
            if error.is_timeout() {
                "API 请求失败：请求超时，请检查网络或 timeout 设置。".to_string()
            } else {
                format!("API 请求失败：{}", sanitize_error(error.to_string()))
            }
        })
}

fn response_to_json_probe(response: reqwest::blocking::Response, model: &str) -> ProbeOutcome {
    let status = response.status();
    let body = match response.text() {
        Ok(body) => body,
        Err(error) => {
            let _ = sanitize_error(error.to_string());
            return ProbeOutcome::Failed;
        }
    };

    if !status.is_success() {
        let _ = message_for_status(status.as_u16());
        return ProbeOutcome::Failed;
    }

    let json: serde_json::Value = match serde_json::from_str(&body) {
        Ok(json) => json,
        Err(_) => {
            return ProbeOutcome::Failed;
        }
    };

    ProbeOutcome::Available {
        warning: model_warning(&json, model),
    }
}

fn failed(message: &str) -> ConnectionTestResult {
    ConnectionTestResult {
        available: false,
        message: message.to_string(),
        warning: None,
    }
}

fn chat_diagnostic_failed(message: &str) -> ChatDiagnosticResult {
    ChatDiagnosticResult {
        available: false,
        message: message.to_string(),
    }
}

fn message_for_status(status: u16) -> String {
    match status {
        401 | 403 => "认证失败，请检查 API Key 或服务权限".to_string(),
        404 => "接口不存在，该服务可能不开放 /models，已尝试聊天接口轻量测试。".to_string(),
        _ => format!("连接失败：服务返回 HTTP {status}"),
    }
}

fn model_warning(json: &serde_json::Value, model: &str) -> Option<String> {
    if model.is_empty() {
        return None;
    }

    let Some(models) = json.get("data").and_then(|value| value.as_array()) else {
        return None;
    };

    let model_exists = models
        .iter()
        .filter_map(|item| item.get("id").and_then(|value| value.as_str()))
        .any(|id| id == model);

    if model_exists {
        None
    } else {
        Some("连接可用，但未在模型列表中确认该模型名，请确认模型名是否正确。".to_string())
    }
}

fn response_body_preview(body: &str, api_key: &str) -> String {
    let sanitized = sanitize_sensitive_text(body, api_key);
    let preview: String = sanitized.chars().take(500).collect();
    if preview.trim().is_empty() {
        "服务未返回错误正文。".to_string()
    } else {
        preview
    }
}

fn sanitize_sensitive_text(message: &str, api_key: &str) -> String {
    let mut sanitized = message
        .replace("Authorization", "[hidden-header]")
        .replace("authorization", "[hidden-header]")
        .replace("Bearer ", "Bearer [hidden]");
    if !api_key.trim().is_empty() {
        sanitized = sanitized.replace(api_key.trim(), "[hidden-api-key]");
    }
    sanitized
}

fn sanitize_error(message: String) -> String {
    sanitize_sensitive_text(&message, "")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Read, Write},
        net::TcpListener,
        thread,
    };

    #[test]
    fn normalizes_base_url_and_reports_model_warning() {
        let server = TestServer::respond_once(
            200,
            r#"{"object":"list","data":[{"id":"other-model","object":"model"}]}"#,
        );

        let result = test_openai_compatible_connection(ConnectionTestRequest {
            base_url: format!("{}/", server.url()),
            api_key: "sk-test-key".to_string(),
            model: "missing-model".to_string(),
            timeout_seconds: 5,
        })
        .expect("connection test");

        assert!(result.available);
        assert_eq!(
            result.warning.as_deref(),
            Some("连接可用，但未在模型列表中确认该模型名，请确认模型名是否正确。")
        );
        assert_eq!(server.received_path(), "/models");
        assert!(!result.message.contains("sk-test-key"));
    }

    #[test]
    fn http_error_is_sanitized_and_hints_at_v1() {
        let server = TestServer::respond_once(404, r#"{"error":{"message":"not found"}}"#);

        let result = test_openai_compatible_connection(ConnectionTestRequest {
            base_url: server.url(),
            api_key: "sk-test-key".to_string(),
            model: "gpt-test".to_string(),
            timeout_seconds: 5,
        })
        .expect("connection test");

        assert!(!result.available);
        assert!(result
            .message
            .contains("/models 与 /chat/completions 均不可用"));
        assert!(!result.message.contains("sk-test-key"));
    }

    #[test]
    fn falls_back_to_chat_completions_when_models_endpoint_is_unavailable() {
        let server = TestServer::respond_many(vec![
            TestResponse::json(404, r#"{"error":{"message":"not found"}}"#),
            TestResponse::json(200, r#"{"id":"chatcmpl-test","choices":[]}"#),
        ]);

        let result = test_openai_compatible_connection(ConnectionTestRequest {
            base_url: server.url(),
            api_key: "sk-test-key".to_string(),
            model: "gpt-5.x(high)".to_string(),
            timeout_seconds: 5,
        })
        .expect("connection test");

        assert!(result.available);
        assert_eq!(
            result.message,
            "连接成功：模型列表接口不可用，但聊天补全接口可用。"
        );
        assert_eq!(
            server.received_paths(),
            vec!["/models", "/chat/completions"]
        );
        assert!(server.received_body(1).contains("\"max_tokens\":1"));
        assert!(server.received_body(1).contains("\"content\":\"ping\""));
        assert!(!result.message.contains("sk-test-key"));
    }

    #[test]
    fn rejects_base_url_that_includes_chat_completions_endpoint() {
        let result = test_openai_compatible_connection(ConnectionTestRequest {
            base_url: "https://example.com/v1/chat/completions".to_string(),
            api_key: "sk-test-key".to_string(),
            model: "gpt-test".to_string(),
            timeout_seconds: 5,
        })
        .expect("connection test");

        assert!(!result.available);
        assert_eq!(
            result.message,
            "Base URL 请只填写到 /v1，不要包含 /chat/completions。"
        );
    }

    #[test]
    fn reports_both_probe_failure_without_leaking_api_key() {
        let server = TestServer::respond_many(vec![
            TestResponse::json(404, r#"{"error":{"message":"not found"}}"#),
            TestResponse::json(401, r#"{"error":{"message":"bad key sk-test-key"}}"#),
        ]);

        let result = test_openai_compatible_connection(ConnectionTestRequest {
            base_url: server.url(),
            api_key: "sk-test-key".to_string(),
            model: "gpt-test".to_string(),
            timeout_seconds: 5,
        })
        .expect("connection test");

        assert!(!result.available);
        assert!(result
            .message
            .contains("/models 与 /chat/completions 均不可用"));
        assert!(!result.message.contains("sk-test-key"));
    }

    #[test]
    fn sends_chat_completion_and_extracts_first_message_content() {
        let server = TestServer::respond_once(
            200,
            r#"{"choices":[{"message":{"content":"{\"genre\":\"奇幻\"}"}}]}"#,
        );

        let content = send_chat_completion(ChatCompletionRequest {
            provider_name: "Test Provider".to_string(),
            base_url: server.url(),
            api_key: "sk-test-key".to_string(),
            model: "gpt-test".to_string(),
            system_prompt: "只返回 JSON".to_string(),
            user_prompt: "生成小说设计".to_string(),
            max_tokens: 512,
            output_token_param_mode: OutputTokenParamMode::MaxTokens,
            include_temperature: true,
            include_top_p: true,
            temperature: 0.6,
            top_p: 0.9,
            timeout_seconds: 5,
        })
        .expect("send chat completion");

        assert_eq!(content, r#"{"genre":"奇幻"}"#);
        assert_eq!(server.received_path(), "/chat/completions");
        let request_body = server.received_body(0);
        assert!(request_body.contains("\"model\":\"gpt-test\""));
        assert!(request_body.contains("\"max_tokens\":512"));
        assert!(request_body.contains("\"temperature\":0.6"));
        assert!(request_body.contains("\"top_p\":0.9"));
        assert!(request_body.contains("\"content\":\"只返回 JSON\""));
        assert!(!content.contains("sk-test-key"));
    }

    #[test]
    fn chat_completion_uses_max_completion_tokens_when_requested() {
        let server = TestServer::respond_once(
            200,
            r#"{"choices":[{"message":{"content":"{\"ok\":true}"}}]}"#,
        );

        let _ = send_chat_completion(ChatCompletionRequest {
            provider_name: "Test Provider".to_string(),
            base_url: server.url(),
            api_key: "sk-test-key".to_string(),
            model: "gpt-test".to_string(),
            system_prompt: "只返回 JSON".to_string(),
            user_prompt: "ping".to_string(),
            max_tokens: 2000,
            output_token_param_mode: OutputTokenParamMode::MaxCompletionTokens,
            include_temperature: true,
            include_top_p: true,
            temperature: 0.6,
            top_p: 0.9,
            timeout_seconds: 5,
        })
        .expect("send chat completion");

        let request_body = server.received_body(0);
        assert!(request_body.contains("\"max_completion_tokens\":2000"));
        assert!(!request_body.contains("\"max_tokens\""));
    }

    #[test]
    fn chat_completion_omits_output_token_limit_when_requested() {
        let server = TestServer::respond_once(
            200,
            r#"{"choices":[{"message":{"content":"{\"ok\":true}"}}]}"#,
        );

        let _ = send_chat_completion(ChatCompletionRequest {
            provider_name: "Test Provider".to_string(),
            base_url: server.url(),
            api_key: "sk-test-key".to_string(),
            model: "gpt-test".to_string(),
            system_prompt: "只返回 JSON".to_string(),
            user_prompt: "ping".to_string(),
            max_tokens: 2000,
            output_token_param_mode: OutputTokenParamMode::None,
            include_temperature: true,
            include_top_p: true,
            temperature: 0.6,
            top_p: 0.9,
            timeout_seconds: 5,
        })
        .expect("send chat completion");

        let request_body = server.received_body(0);
        assert!(!request_body.contains("\"max_tokens\""));
        assert!(!request_body.contains("\"max_completion_tokens\""));
        assert!(!request_body.contains("\"max_output_tokens\""));
    }

    #[test]
    fn auto_mode_retries_parameter_incompatibility_without_retrying_gateway_timeout() {
        let incompatible = TestServer::respond_many(vec![
            TestResponse::json(
                400,
                r#"{"error":{"message":"unsupported parameter: max_tokens"}}"#,
            ),
            TestResponse::json(
                422,
                r#"{"error":{"message":"unrecognized parameter: max_completion_tokens"}}"#,
            ),
            TestResponse::json(200, r#"{"choices":[{"message":{"content":"done"}}]}"#),
        ]);

        let content = send_chat_completion(ChatCompletionRequest {
            provider_name: "Test Provider".to_string(),
            base_url: incompatible.url(),
            api_key: "sk-test-key".to_string(),
            model: "gpt-test".to_string(),
            system_prompt: "只返回 JSON".to_string(),
            user_prompt: "ping".to_string(),
            max_tokens: 1024,
            output_token_param_mode: OutputTokenParamMode::Auto,
            include_temperature: true,
            include_top_p: true,
            temperature: 0.6,
            top_p: 0.9,
            timeout_seconds: 5,
        })
        .expect("auto mode should fallback");

        assert_eq!(content, "done");
        assert!(incompatible
            .received_body(0)
            .contains("\"max_tokens\":1024"));
        assert!(incompatible
            .received_body(1)
            .contains("\"max_completion_tokens\":1024"));
        assert!(!incompatible.received_body(2).contains("\"max_tokens\""));
        assert!(!incompatible
            .received_body(2)
            .contains("\"max_completion_tokens\""));

        let timeout = TestServer::respond_many(vec![TestResponse::json(
            504,
            r#"{"error":{"message":"gateway timeout"}}"#,
        )]);
        let error = send_chat_completion(ChatCompletionRequest {
            provider_name: "Test Provider".to_string(),
            base_url: timeout.url(),
            api_key: "sk-test-key".to_string(),
            model: "gpt-test".to_string(),
            system_prompt: "只返回 JSON".to_string(),
            user_prompt: "ping".to_string(),
            max_tokens: 4096,
            output_token_param_mode: OutputTokenParamMode::Auto,
            include_temperature: true,
            include_top_p: true,
            temperature: 0.6,
            top_p: 0.9,
            timeout_seconds: 5,
        })
        .expect_err("504 should not be retried automatically");

        assert_eq!(timeout.received_paths().len(), 1);
        assert!(error.contains("HTTP 504"));
        assert!(error.contains("最大输出调低到 1024"));
        assert!(!error.contains("sk-test-key"));
    }

    #[test]
    fn chat_diagnostic_auto_mode_uses_minimal_body_without_output_token_param() {
        let server =
            TestServer::respond_once(200, r#"{"choices":[{"message":{"content":"pong"}}]}"#);

        let result = test_chat_completions_diagnostic(ChatDiagnosticRequest {
            provider_name: "诊断 Provider".to_string(),
            base_url: server.url(),
            api_key: "sk-test-key".to_string(),
            model: "gpt-test".to_string(),
            timeout_seconds: 5,
        })
        .expect("diagnostic test");

        assert!(result.available);
        assert_eq!(result.message, "聊天接口可用。实际发送 model: gpt-test");
        let request_body = server.received_body(0);
        assert!(request_body.contains("\"content\":\"ping\""));
        assert!(!request_body.contains("\"max_tokens\""));
        assert!(!request_body.contains("\"max_completion_tokens\""));
        assert!(!request_body.contains("\"temperature\""));
        assert!(!request_body.contains("\"top_p\""));
        assert!(!request_body.contains("sk-test-key"));
    }

    #[test]
    fn chat_completion_504_error_includes_sanitized_diagnostics() {
        let server = TestServer::respond_once(
            504,
            r#"{"error":{"message":"gateway failed for sk-test-key because prompt is too large"}}"#,
        );

        let error = send_chat_completion(ChatCompletionRequest {
            provider_name: "诊断 Provider".to_string(),
            base_url: server.url(),
            api_key: "sk-test-key".to_string(),
            model: "gpt-test".to_string(),
            system_prompt: "只返回 JSON".to_string(),
            user_prompt: "ping".to_string(),
            max_tokens: 4096,
            output_token_param_mode: OutputTokenParamMode::MaxTokens,
            include_temperature: true,
            include_top_p: true,
            temperature: 0.6,
            top_p: 0.9,
            timeout_seconds: 180,
        })
        .expect_err("504 should return diagnostics");

        assert!(error.contains("HTTP 504"));
        assert!(error.contains("endpoint: /chat/completions"));
        assert!(error.contains("Provider: 诊断 Provider"));
        assert!(error.contains("actualModel: gpt-test"));
        assert!(error.contains("timeoutSeconds: 180"));
        assert!(error.contains("outputTokenParamMode: max_tokens"));
        assert!(error.contains("sentTemperature: true"));
        assert!(error.contains("sentTopP: true"));
        assert!(error.contains("sentMaxTokens: true"));
        assert!(error.contains("sentMaxCompletionTokens: false"));
        assert!(error.contains("requestBodyChars:"));
        assert!(error.contains("messages: 2"));
        assert!(error.contains("messageRoles: system, user"));
        assert!(error.contains("messageContentChars:"));
        assert!(error.contains("containsOutputTokenParam: max_tokens"));
        assert!(error.contains("responseBodyPreview:"));
        assert!(!error.contains("sk-test-key"));
        assert!(!error.contains("Authorization"));
    }

    struct TestServer {
        url: String,
        requests: std::sync::Arc<std::sync::Mutex<Vec<TestRequest>>>,
    }

    struct TestRequest {
        path: String,
        body: String,
    }

    struct TestResponse {
        status: u16,
        body: &'static str,
    }

    impl TestServer {
        fn respond_once(status: u16, body: &'static str) -> Self {
            Self::respond_many(vec![TestResponse::json(status, body)])
        }

        fn respond_many(responses: Vec<TestResponse>) -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind test server");
            let address = listener.local_addr().expect("local addr");
            let requests = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
            let requests_for_thread = requests.clone();

            thread::spawn(move || {
                for response in responses {
                    let (mut stream, _) = listener.accept().expect("accept request");
                    let mut buffer = [0; 4096];
                    let size = stream.read(&mut buffer).expect("read request");
                    let request = String::from_utf8_lossy(&buffer[..size]);
                    let request_line = request.lines().next().unwrap_or_default();
                    let received_path = request_line.split_whitespace().nth(1).unwrap_or_default();
                    let body = request
                        .split("\r\n\r\n")
                        .nth(1)
                        .unwrap_or_default()
                        .to_string();
                    requests_for_thread
                        .lock()
                        .expect("lock requests")
                        .push(TestRequest {
                            path: received_path.to_string(),
                            body,
                        });

                    let body = response.body;
                    let raw_response = format!(
                        "HTTP/1.1 {} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                        response.status,
                        body.len(),
                        body
                    );
                    stream
                        .write_all(raw_response.as_bytes())
                        .expect("write response");
                }
            });

            Self {
                url: format!("http://{address}"),
                requests,
            }
        }

        fn url(&self) -> String {
            self.url.clone()
        }

        fn received_path(&self) -> String {
            self.received_paths().first().cloned().unwrap_or_default()
        }

        fn received_paths(&self) -> Vec<String> {
            self.requests
                .lock()
                .expect("lock requests")
                .iter()
                .map(|request| request.path.clone())
                .collect()
        }

        fn received_body(&self, index: usize) -> String {
            self.requests
                .lock()
                .expect("lock requests")
                .get(index)
                .map(|request| request.body.clone())
                .unwrap_or_default()
        }
    }

    impl TestResponse {
        fn json(status: u16, body: &'static str) -> Self {
            Self { status, body }
        }
    }
}
