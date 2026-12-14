// SPDX-License-Identifier: Apache-2.0

//! Typed error definitions for ADR-004 opt-in anonymous diagnostics and bug reporting.

use thiserror::Error;

/// Result alias for all `capstudio-diagnostics` operations.
pub type DiagnosticsResult<T> = Result<T, DiagnosticsError>;

/// Errors returned during diagnostic redaction, consent gating, or GitHub Issue export.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum DiagnosticsError {
    /// ADR-004: Exporting or opening a bug report requires explicit user review and consent.
    #[error("explicit user review and opt-in consent is required before exporting diagnostics")]
    ConsentRequired,

    /// Bug report summary title is empty.
    #[error("bug report title must not be empty")]
    EmptyTitle,

    /// GitHub `owner/repo` slug failed strict character validation.
    #[error("invalid GitHub repository slug: '{slug}'")]
    InvalidRepositorySlug { slug: String },

    /// JSON serialization failed.
    #[error("failed to serialize diagnostic bundle: {0}")]
    SerializationError(String),
}
