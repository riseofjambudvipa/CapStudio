// SPDX-License-Identifier: Apache-2.0

//! Error types for Evidence Wall PDF ingestion, Paste-a-Link extraction, and Oklab Brand-Kit.

use thiserror::Error;

/// Unified result alias for `capstudio-ingest` operations.
pub type IngestResult<T> = Result<T, IngestError>;

/// Errors returned during PDF inspection, HTML link extraction, or WCAG contrast checks.
#[derive(Debug, Error)]
pub enum IngestError {
    /// Input bytes could not be parsed as a valid PDF document by `hayro-syntax`.
    #[error("invalid PDF evidence document: {0}")]
    InvalidPdf(String),

    /// URL failed public HTTP/HTTPS validation or triggered SSRF loopback/private-network protection.
    #[error("unsafe or unsupported URL `{url}`: {reason}")]
    UnsafeUrl {
        /// Rejected URL string.
        url: String,
        /// Reason for rejection.
        reason: String,
    },

    /// Foreground/background color pair failed the required WCAG 2.x contrast threshold.
    #[error("WCAG contrast ratio {actual:.2}:1 is below required {required:.2}:1")]
    InsufficientContrast {
        /// Measured WCAG 2.x contrast ratio.
        actual: f64,
        /// Required minimum contrast ratio.
        required: f64,
    },

    /// Caller supplied an invalid color hex, HTML input, or parameter.
    #[error("invalid ingest argument: {0}")]
    InvalidArgument(String),
}
