// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Provider-Agnostic AI & Privacy Contracts
// Module:      crates/capstudio-api/src/ai.rs
// Purpose:     Uniform `LlmProvider` and `SecretRedactor` traits enabling
//              OpenRouter (:free & BYOK), local Ollama/llama.cpp, and offline
//              models with zero vendor hardcoding.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web (WASM)
// Invariants:  All cloud-bound prompts MUST pass through a `SecretRedactor`.
// Inputs:      `LlmRequest` containing role-tagged messages and model ID.
// Outputs:     `LlmResponse` and `ProviderCapabilities` metadata.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

use serde::{Deserialize, Serialize};

use crate::error::ApiResult;

/// Role of a message in a provider-agnostic conversation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChatRole {
    /// System instruction message.
    System,
    /// User prompt message.
    User,
    /// Assistant reply message.
    Assistant,
}

/// Single message sent to or returned by an LLM provider.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatMessage {
    /// Message speaker role.
    pub role: ChatRole,
    /// UTF-8 message content.
    pub content: String,
}

/// Provider-agnostic LLM completion request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LlmRequest {
    /// Target model identifier (e.g., `meta-llama/llama-3.3-70b-instruct:free`).
    pub model: String,
    /// Ordered conversation messages.
    pub messages: Vec<ChatMessage>,
    /// Maximum output tokens requested.
    pub max_tokens: u32,
}

/// Provider-agnostic LLM completion response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LlmResponse {
    /// Provider identifier that served the response.
    pub provider_id: String,
    /// Resolved model identifier.
    pub model: String,
    /// Returned assistant text content.
    pub content: String,
}

/// Static capability descriptor for an AI provider adapter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderCapabilities {
    /// Unique provider slug (e.g., `openrouter`, `local-openai`).
    pub id: String,
    /// Display name for UI registries.
    pub display_name: String,
    /// Base API endpoint URL.
    pub base_url: String,
    /// Whether the provider offers zero-cost `:free` or local offline inference.
    pub supports_free_tier: bool,
    /// Whether requests leave the local machine (triggers mandatory redaction).
    pub requires_cloud_redaction: bool,
}

/// Scrubs secrets and local sensitive paths before outbound cloud calls.
pub trait SecretRedactor: Send + Sync {
    /// Returns a redacted copy of `input` with secrets replaced by placeholders.
    fn redact(&self, input: &str) -> String;
}

/// Uniform trait implemented by OpenRouter, local Ollama, and BYOK adapters.
pub trait LlmProvider: Send + Sync {
    /// Returns static provider metadata for registry discovery.
    fn capabilities(&self) -> ProviderCapabilities;

    /// Validates and prepares a redacted JSON payload for the target backend.
    fn build_wire_payload(
        &self,
        request: &LlmRequest,
        redactor: &dyn SecretRedactor,
    ) -> ApiResult<serde_json::Value>;
}
