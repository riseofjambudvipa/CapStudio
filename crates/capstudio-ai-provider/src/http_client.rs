// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Real `rustls`-backed HTTP/HTTPS transport for live OpenRouter (`:free`/BYOK)
//! and local Ollama/llama.cpp inference with mandatory secret redaction and
//! non-loopback HTTPS enforcement.

use std::io::Read;
use std::time::Duration;

use capstudio_api::{ApiError, ApiResult, LlmProvider, LlmRequest, SecretRedactor};
use serde::{Deserialize, Serialize};
use ureq::Agent;
use ureq::config::Config;

use crate::is_loopback_url;

/// Maximum response payload size accepted from an LLM provider (4 MiB).
pub const MAX_LLM_RESPONSE_BYTES: usize = 4 * 1024 * 1024;

/// Parsed completion returned by an OpenAI-compatible `/chat/completions` endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatCompletionResponse {
    /// Provider identifier that handled the request.
    pub provider_id: String,
    /// Model name echoed by the server (or requested model if omitted).
    pub model: String,
    /// Assistant message text returned in `choices[0].message.content`.
    pub content: String,
    /// Prompt tokens reported by the server (`0` if omitted).
    pub prompt_tokens: u32,
    /// Completion tokens reported by the server (`0` if omitted).
    pub completion_tokens: u32,
}

/// Real `ureq` (`rustls`) HTTP/HTTPS client for CapStudio LLM providers.
#[derive(Debug, Clone)]
pub struct HttpLlmClient {
    agent: Agent,
    max_response_bytes: usize,
}

impl Default for HttpLlmClient {
    fn default() -> Self {
        Self::with_timeout(Duration::from_secs(30))
    }
}

impl HttpLlmClient {
    /// Creates an `HttpLlmClient` backed by `rustls` with redirects disabled and a global timeout.
    #[must_use]
    pub fn with_timeout(timeout: Duration) -> Self {
        let config = Config::builder()
            .timeout_global(Some(timeout))
            .max_redirects(0)
            .http_status_as_error(false)
            .build();
        Self {
            agent: Agent::new_with_config(config),
            max_response_bytes: MAX_LLM_RESPONSE_BYTES,
        }
    }

    /// Executes a live OpenAI-compatible `POST <base_url>/chat/completions` call.
    ///
    /// Security invariants:
    /// - Non-loopback endpoints MUST use `https://`.
    /// - Cloud providers always run `redactor.redact(...)` on every message before sending.
    /// - API keys are never echoed in returned errors.
    pub fn chat_completion(
        &self,
        provider: &dyn LlmProvider,
        request: &LlmRequest,
        api_key: Option<&str>,
        redactor: &dyn SecretRedactor,
    ) -> ApiResult<ChatCompletionResponse> {
        let caps = provider.capabilities();
        let endpoint = build_completions_url(&caps.base_url)?;
        let payload = provider.build_wire_payload(request, redactor)?;

        let mut req_builder = self
            .agent
            .post(&endpoint)
            .header("Content-Type", "application/json")
            .header("User-Agent", "CapStudio-AI/0.1");

        if caps.id == "openrouter" {
            req_builder = req_builder
                .header("HTTP-Referer", "https://capstudio.local")
                .header("X-Title", "CapStudio");
        }
        if let Some(key) = api_key.map(str::trim).filter(|k| !k.is_empty()) {
            if key.bytes().any(|b| b < 0x20 || b == 0x7f) {
                return Err(ApiError::ProviderError(
                    "provider api_key contains forbidden control characters".into(),
                ));
            }
            req_builder = req_builder.header("Authorization", &format!("Bearer {key}"));
        }

        let mut response = req_builder.send_json(&payload).map_err(|err| {
            ApiError::ProviderError(scrub_key(&redactor.redact(&err.to_string()), api_key))
        })?;

        let status = response.status().as_u16();
        let body_bytes = read_bounded(response.body_mut().as_reader(), self.max_response_bytes)?;
        let body_text = String::from_utf8(body_bytes).map_err(|_| {
            ApiError::ProviderError("provider returned non-UTF-8 response body".into())
        })?;

        if !(200..300).contains(&status) {
            let safe_snippet = scrub_key(&redactor.redact(&body_text), api_key);
            let truncated: String = safe_snippet.chars().take(240).collect();
            return Err(ApiError::ProviderError(format!(
                "provider HTTP {status}: {truncated}"
            )));
        }

        parse_openai_completion(&caps.id, &request.model, &body_text)
    }
}

fn build_completions_url(base_url: &str) -> ApiResult<String> {
    let trimmed = base_url.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Err(ApiError::ProviderError("provider base_url is empty".into()));
    }
    if trimmed.bytes().any(|b| b < 0x20 || b == 0x7f) || trimmed.contains('\\') {
        return Err(ApiError::ProviderError("provider base_url contains forbidden characters".into()));
    }
    let lower = trimmed.to_ascii_lowercase();
    let is_https = lower.starts_with("https://");
    let is_http = lower.starts_with("http://");
    if !is_https && !is_http {
        return Err(ApiError::ProviderError(
            "provider base_url must use https:// (or http:// on loopback)".into(),
        ));
    }
    if is_http && !is_loopback_url(trimmed) {
        return Err(ApiError::ProviderError(
            "insecure http:// blocked for non-loopback LLM provider; use https://".into(),
        ));
    }
    if trimmed.ends_with("/chat/completions") {
        Ok(trimmed.to_string())
    } else {
        Ok(format!("{trimmed}/chat/completions"))
    }
}

fn read_bounded<R: Read>(reader: R, max_bytes: usize) -> ApiResult<Vec<u8>> {
    let mut buf = Vec::new();
    let mut limited = reader.take((max_bytes as u64).saturating_add(1));
    limited
        .read_to_end(&mut buf)
        .map_err(|e| ApiError::ProviderError(format!("failed to read HTTP body: {e}")))?;
    if buf.len() > max_bytes {
        return Err(ApiError::ProviderError(format!(
            "provider response exceeded {max_bytes} byte limit"
        )));
    }
    Ok(buf)
}

fn parse_openai_completion(
    provider_id: &str,
    fallback_model: &str,
    body_text: &str,
) -> ApiResult<ChatCompletionResponse> {
    let val: serde_json::Value = serde_json::from_str(body_text).map_err(|e| {
        ApiError::ProviderError(format!("invalid JSON from provider: {e}"))
    })?;

    let content = val
        .get("choices")
        .and_then(|c| c.get(0))
        .and_then(|c0| c0.get("message"))
        .and_then(|m| m.get("content"))
        .and_then(|s| s.as_str())
        .ok_or_else(|| {
            ApiError::ProviderError("provider JSON missing choices[0].message.content".into())
        })?
        .to_string();

    let model = val
        .get("model")
        .and_then(|m| m.as_str())
        .unwrap_or(fallback_model)
        .to_string();

    let prompt_tokens = val
        .get("usage")
        .and_then(|u| u.get("prompt_tokens"))
        .and_then(|n| n.as_u64())
        .map_or(0, |n| u32::try_from(n).unwrap_or(u32::MAX));
    let completion_tokens = val
        .get("usage")
        .and_then(|u| u.get("completion_tokens"))
        .and_then(|n| n.as_u64())
        .map_or(0, |n| u32::try_from(n).unwrap_or(u32::MAX));

    Ok(ChatCompletionResponse {
        provider_id: provider_id.to_string(),
        model,
        content,
        prompt_tokens,
        completion_tokens,
    })
}

fn scrub_key(text: &str, api_key: Option<&str>) -> String {
    match api_key.map(str::trim).filter(|k| !k.is_empty()) {
        Some(key) => text.replace(key, "[REDACTED]"),
        None => text.to_string(),
    }
}
