// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Typed API Errors
// Module:      crates/capstudio-api/src/error.rs
// Purpose:     Structured, serializable error taxonomy shared across all
//              CapStudio crates, CLI, MCP, and Flutter bridge boundaries.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web (WASM)
// Invariants:  No raw internal panics leak across crate boundaries.
// Inputs:      Domain invariant violations and provider failures.
// Outputs:     `ApiError` and `ApiResult<T>`.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

use thiserror::Error;

/// Convenience result alias for all CapStudio Software-API calls.
pub type ApiResult<T> = Result<T, ApiError>;

/// Canonical error variants across CapStudio subsystems.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ApiError {
    /// Invalid rational time or frame-rate value.
    #[error("invalid time: {0}")]
    InvalidTime(String),

    /// Referenced track or clip does not exist.
    #[error("not found: {0}")]
    NotFound(String),

    /// Timeline domain invariant violated (overlap, negative duration, etc.).
    #[error("timeline invariant violated: {0}")]
    InvariantViolation(String),

    /// Invalid transaction group state (e.g., commit without active group).
    #[error("transaction error: {0}")]
    TransactionError(String),

    /// Undo or redo stack is empty.
    #[error("history unavailable: {0}")]
    HistoryEmpty(String),

    /// AI provider configuration or transport failure.
    #[error("provider error: {0}")]
    ProviderError(String),
}
