// SPDX-License-Identifier: Apache-2.0

//! Error types for CapStudio MCP localhost security, dry-run diffing, and `.vskill` verification.

use thiserror::Error;

/// Unified result alias for `capstudio-mcp` operations.
pub type McpResult<T> = Result<T, McpError>;

/// Security, protocol, dry-run patch, and signature verification errors.
#[derive(Debug, Error)]
pub enum McpError {
    /// Non-POST HTTP method rejected by MCP `2026-07-28` hardening.
    #[error("HTTP method `{0}` not allowed; MCP localhost endpoint is strictly POST-only")]
    MethodNotAllowed(String),

    /// Missing or unsupported `MCP-Protocol-Version` header.
    #[error("invalid MCP-Protocol-Version `{0}` (expected `2026-07-28`)")]
    InvalidProtocolVersion(String),

    /// Host header failed strict loopback + allowed-port DNS-rebinding check.
    #[error("forbidden Host header `{0}` (must be loopback on an allowed port)")]
    ForbiddenHost(String),

    /// Origin header failed strict loopback cross-origin check.
    #[error("forbidden Origin header `{0}` (cross-origin browser requests are blocked)")]
    ForbiddenOrigin(String),

    /// Missing or invalid Bearer authorization token.
    #[error("unauthorized MCP request: {0}")]
    Unauthorized(String),

    /// Request body exceeded configured maximum byte limit or wrong content type.
    #[error("invalid MCP request payload: {0}")]
    InvalidPayload(String),

    /// RFC 6902 JSON Patch dry-run application failed.
    #[error("dry-run json-patch failed: {0}")]
    DryRunPatchFailed(String),

    /// Ed25519 `.vskill` signature or trust-anchor verification failed.
    #[error("invalid .vskill signature or trust anchor: {0}")]
    InvalidSkillSignature(String),

    /// Caller supplied an invalid configuration or argument.
    #[error("invalid MCP argument: {0}")]
    InvalidArgument(String),
}
