// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Provider-Agnostic AI Registry & Local Secret Redactor
// Module:      crates/capstudio-ai-provider/src/lib.rs
// Purpose:     Implements `OpenRouterProvider` (supporting `:free` models and
//              BYOK keys), `LocalOpenAiCompatibleProvider` (Ollama/llama.cpp),
//              and `LocalSecretRedactor` so outbound cloud prompts never leak
//              local secrets or user paths across Linux, macOS, and Windows.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web (WASM)
// Invariants:  Zero hardcoded vendor lock-in; non-loopback calls always redact.
// Inputs:      `LlmRequest` and provider registry queries.
// Outputs:     Redacted OpenAI-compatible JSON payloads and provider metadata.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

#![deny(clippy::all)]
#![deny(missing_docs)]

//! Provider-agnostic LLM registry with first-class OpenRouter `:free` and
//! offline local OpenAI-compatible adapters.

pub mod http_client;

pub use http_client::{ChatCompletionResponse, HttpLlmClient, MAX_LLM_RESPONSE_BYTES};

use std::collections::BTreeMap;

use capstudio_api::{
    ApiError, ApiResult, ChatRole, LlmProvider, LlmRequest, ProviderCapabilities, SecretRedactor,
};
use serde_json::json;

/// Default local secret redactor scrubbing API keys and OS home paths before
/// any cloud request leaves the device.
#[derive(Debug, Default, Clone, Copy)]
pub struct LocalSecretRedactor;

impl SecretRedactor for LocalSecretRedactor {
    fn redact(&self, input: &str) -> String {
        let mut out = String::with_capacity(input.len());
        let mut token_start: Option<usize> = None;
        let mut redact_next_bearer = false;

        for (idx, ch) in input.char_indices() {
            if ch.is_whitespace() {
                if let Some(start) = token_start.take() {
                    let tok = &input[start..idx];
                    if redact_next_bearer {
                        out.push_str("[REDACTED]");
                        redact_next_bearer = false;
                    } else {
                        push_redacted_token(&mut out, tok);
                        redact_next_bearer = tok.eq_ignore_ascii_case("bearer") || tok.to_ascii_lowercase().ends_with(":bearer");
                    }
                }
                out.push(ch);
            } else if token_start.is_none() {
                token_start = Some(idx);
            }
        }
        if let Some(start) = token_start {
            let tok = &input[start..];
            if redact_next_bearer {
                out.push_str("[REDACTED]");
            } else {
                push_redacted_token(&mut out, tok);
            }
        }
        out
    }
}

fn push_redacted_token(out: &mut String, token: &str) {
    if token.contains('?') || token.contains('&') || token.contains('@') {
        let mut rebuilt = String::with_capacity(token.len());
        let mut changed = false;
        let (base, query_opt) = match token.split_once('?') {
            Some((b, q)) => (b, Some(q)),
            None => (token, None),
        };
        if let Some((scheme_user, host_rest)) = base.rsplit_once('@')
            && scheme_user.contains("://")
            && let Some((scheme_or_user, cred)) = scheme_user.rsplit_once(':')
            && !cred.is_empty()
        {
            rebuilt.push_str(scheme_or_user);
            rebuilt.push_str(":[REDACTED]@");
            rebuilt.push_str(host_rest);
            changed = true;
        } else if is_sensitive_token(base) {
            rebuilt.push_str("[REDACTED]");
            changed = true;
        } else {
            rebuilt.push_str(base);
        }
        if let Some(query) = query_opt {
            rebuilt.push('?');
            for (idx, pair) in query.split('&').enumerate() {
                if idx > 0 {
                    rebuilt.push('&');
                }
                if let Some((k, v)) = pair.split_once('=')
                    && is_sensitive_token(v)
                {
                    rebuilt.push_str(k);
                    rebuilt.push_str("=[REDACTED]");
                    changed = true;
                } else {
                    rebuilt.push_str(pair);
                }
            }
        }
        if changed {
            out.push_str(&rebuilt);
            return;
        }
    }
    if let Some((prefix, value)) = token.rsplit_once('=')
        && is_sensitive_token(value)
    {
        out.push_str(prefix);
        out.push_str("=[REDACTED]");
        return;
    }
    if let Some((prefix, value)) = token.rsplit_once(':')
        && !prefix.is_empty()
        && (is_sensitive_token(value)
            || prefix.eq_ignore_ascii_case("authorization")
            || prefix.eq_ignore_ascii_case("bearer"))
    {
        out.push_str(prefix);
        out.push_str(":[REDACTED]");
        return;
    }
    if is_sensitive_token(token) {
        out.push_str("[REDACTED]");
    } else {
        out.push_str(token);
    }
}

fn is_sensitive_token(token: &str) -> bool {
    let trimmed = token.trim_matches(|c: char| matches!(c, '"' | '\'' | ',' | ';' | ')' | '(' | '{' | '}' | '[' | ']'));
    let lower = trimmed.to_ascii_lowercase();
    let path_lower = lower
        .strip_prefix("file://localhost")
        .or_else(|| lower.strip_prefix("file://"))
        .unwrap_or(&lower);
    let path_lower = path_lower
        .strip_prefix('/')
        .filter(|rest| is_windows_user_path(rest))
        .unwrap_or(path_lower);
    trimmed.starts_with("sk-or-")
        || trimmed.starts_with("sk-")
        || trimmed.starts_with("sk_live_")
        || trimmed.starts_with("rk_live_")
        || trimmed.starts_with("ghp_")
        || trimmed.starts_with("gho_")
        || trimmed.starts_with("ghs_")
        || trimmed.starts_with("github_pat_")
        || trimmed.starts_with("AIza")
        || trimmed.starts_with("ya29.")
        || trimmed.starts_with("eyJ")
        || trimmed.starts_with("gsk_")
        || trimmed.starts_with("xoxb-")
        || trimmed.starts_with("xoxp-")
        || trimmed.starts_with("AKIA")
        || trimmed.starts_with("ASIA")
        || trimmed.starts_with("glpat-")
        || trimmed.starts_with("hf_")
        || trimmed.starts_with("-----BEGIN")
        || path_lower.starts_with("/home/")
        || path_lower.starts_with("/users/")
        || is_windows_user_path(path_lower)
}

fn is_windows_user_path(lower: &str) -> bool {
    let bytes = lower.as_bytes();
    bytes.len() >= 9
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (lower[2..].starts_with("\\users\\") || lower[2..].starts_with("/users/"))
}

pub(crate) fn is_loopback_url(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    let Some(rest) = lower
        .strip_prefix("http://")
        .or_else(|| lower.strip_prefix("https://"))
    else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if authority.is_empty() || authority.contains('@') {
        return false;
    }
    let host = if let Some(inner) = authority.strip_prefix('[') {
        let Some((h, tail)) = inner.split_once(']') else {
            return false;
        };
        if !tail.is_empty() && !tail.starts_with(':') {
            return false;
        }
        h
    } else {
        authority.split(':').next().unwrap_or_default()
    };
    matches!(host, "127.0.0.1" | "localhost" | "::1")
}

/// OpenRouter provider adapter supporting `:free` tier and BYOK models.
#[derive(Debug, Clone)]
pub struct OpenRouterProvider {
    base_url: String,
    app_title: String,
}

impl Default for OpenRouterProvider {
    fn default() -> Self {
        Self {
            base_url: "https://openrouter.ai/api/v1".into(),
            app_title: "CapStudio".into(),
        }
    }
}

impl LlmProvider for OpenRouterProvider {
    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities {
            id: "openrouter".into(),
            display_name: "OpenRouter (Free & BYOK)".into(),
            base_url: self.base_url.clone(),
            supports_free_tier: true,
            requires_cloud_redaction: true,
        }
    }

    fn build_wire_payload(
        &self,
        request: &LlmRequest,
        redactor: &dyn SecretRedactor,
    ) -> ApiResult<serde_json::Value> {
        validate_request(request)?;
        let messages: Vec<serde_json::Value> = request
            .messages
            .iter()
            .map(|m| {
                json!({
                    "role": role_str(m.role),
                    "content": redactor.redact(&m.content),
                })
            })
            .collect();
        Ok(json!({
            "model": request.model,
            "max_tokens": request.max_tokens,
            "messages": messages,
            "x_title": self.app_title,
        }))
    }
}

/// Local offline OpenAI-compatible provider (e.g., Ollama or `llama.cpp`).
#[derive(Debug, Clone)]
pub struct LocalOpenAiCompatibleProvider {
    base_url: String,
}

impl LocalOpenAiCompatibleProvider {
    /// Creates a local provider bound to an endpoint. Non-loopback endpoints
    /// automatically fail-safe into mandatory cloud redaction.
    #[must_use]
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
        }
    }
}

impl Default for LocalOpenAiCompatibleProvider {
    fn default() -> Self {
        Self::new("http://127.0.0.1:11434/v1")
    }
}

impl LlmProvider for LocalOpenAiCompatibleProvider {
    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities {
            id: "local-openai".into(),
            display_name: "Local Offline (Ollama / llama.cpp)".into(),
            base_url: self.base_url.clone(),
            supports_free_tier: true,
            requires_cloud_redaction: !is_loopback_url(&self.base_url),
        }
    }

    fn build_wire_payload(
        &self,
        request: &LlmRequest,
        redactor: &dyn SecretRedactor,
    ) -> ApiResult<serde_json::Value> {
        validate_request(request)?;
        let should_redact = !is_loopback_url(&self.base_url);
        let messages: Vec<serde_json::Value> = request
            .messages
            .iter()
            .map(|m| {
                let content = if should_redact {
                    redactor.redact(&m.content)
                } else {
                    m.content.clone()
                };
                json!({
                    "role": role_str(m.role),
                    "content": content,
                })
            })
            .collect();
        Ok(json!({
            "model": request.model,
            "max_tokens": request.max_tokens,
            "messages": messages,
        }))
    }
}

/// Data-driven registry of configured LLM providers (zero hardcoded switches).
#[derive(Default)]
pub struct ProviderRegistry {
    providers: BTreeMap<String, Box<dyn LlmProvider>>,
}

impl ProviderRegistry {
    /// Creates a registry pre-loaded with OpenRouter (`:free`/BYOK) and Local Offline providers.
    #[must_use]
    pub fn with_defaults() -> Self {
        let mut reg = Self::default();
        reg.register(Box::new(OpenRouterProvider::default()));
        reg.register(Box::new(LocalOpenAiCompatibleProvider::default()));
        reg
    }

    /// Registers a provider under its capability ID.
    pub fn register(&mut self, provider: Box<dyn LlmProvider>) {
        let id = provider.capabilities().id;
        self.providers.insert(id, provider);
    }

    /// Looks up a registered provider by ID.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&dyn LlmProvider> {
        self.providers.get(id).map(Box::as_ref)
    }

    /// Lists capabilities of all registered providers in deterministic order.
    #[must_use]
    pub fn list(&self) -> Vec<ProviderCapabilities> {
        self.providers.values().map(|p| p.capabilities()).collect()
    }
}

fn validate_request(request: &LlmRequest) -> ApiResult<()> {
    if request.model.trim().is_empty() {
        return Err(ApiError::ProviderError("model cannot be empty".into()));
    }
    if request.messages.is_empty() {
        return Err(ApiError::ProviderError("messages cannot be empty".into()));
    }
    Ok(())
}

const fn role_str(role: ChatRole) -> &'static str {
    match role {
        ChatRole::System => "system",
        ChatRole::User => "user",
        ChatRole::Assistant => "assistant",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use capstudio_api::ChatMessage;

    #[test]
    fn openrouter_redacts_api_keys_and_cross_platform_home_paths() {
        let registry = ProviderRegistry::with_defaults();
        let provider = registry.get("openrouter").unwrap();
        let req = LlmRequest {
            model: "meta-llama/llama-3.3-70b-instruct:free".into(),
            max_tokens: 512,
            messages: vec![ChatMessage {
                role: ChatRole::User,
                content: "Edit /home/user/secret.mp4\nWin: C:\\Users\\dev\\clip.mp4\nAPI_KEY=sk-or-v1-abc123\nPAT=github_pat_xyz987".into(),
            }],
        };
        let payload = provider
            .build_wire_payload(&req, &LocalSecretRedactor)
            .unwrap();
        let content = payload["messages"][0]["content"].as_str().unwrap();
        assert!(!content.contains("sk-or-v1-abc123"));
        assert!(!content.contains("github_pat_xyz987"));
        assert!(!content.contains("/home/user/secret.mp4"));
        assert!(!content.contains("C:\\Users\\dev\\clip.mp4"));
        assert!(content.contains("API_KEY=[REDACTED]"));
        assert!(content.contains("PAT=[REDACTED]"));
    }

    #[test]
    fn non_loopback_local_provider_fails_safe_with_redaction() {
        let remote = LocalOpenAiCompatibleProvider::new("https://remote-llm.example/v1");
        assert!(remote.capabilities().requires_cloud_redaction);
        let req = LlmRequest {
            model: "llama3".into(),
            max_tokens: 128,
            messages: vec![ChatMessage {
                role: ChatRole::User,
                content: "Token sk-or-v1-secret999".into(),
            }],
        };
        let payload = remote
            .build_wire_payload(&req, &LocalSecretRedactor)
            .unwrap();
        let content = payload["messages"][0]["content"].as_str().unwrap();
        assert!(!content.contains("sk-or-v1-secret999"));
        assert!(content.contains("[REDACTED]"));
    }
}
