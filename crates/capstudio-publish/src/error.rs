// SPDX-License-Identifier: Apache-2.0

//! Typed error definitions for safe-zone overlays, cross-post validation, retention CSV parsing,
//! and retention pacing analysis.

use thiserror::Error;

/// Result alias for all `capstudio-publish` operations.
pub type PublishResult<T> = Result<T, PublishError>;

/// Errors returned by publishing validators, safe-zone math, and retention analyzers.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum PublishError {
    /// Canvas dimensions are zero or unsupported.
    #[error("invalid canvas dimensions: {width}x{height}")]
    InvalidCanvasDimensions { width: u32, height: u32 },

    /// Normalized overlay rectangle is outside `[0.0, 1.0]` or has non-positive area.
    #[error("invalid normalized overlay rect: {reason}")]
    InvalidOverlayRect { reason: &'static str },

    /// Cross-post metadata violates one or more platform rules.
    #[error("metadata validation failed for {platform}: {reasons:?}")]
    MetadataViolation {
        platform: &'static str,
        reasons: Vec<String>,
    },

    /// Retention CSV input is empty, malformed, out of bounds, or non-monotonic.
    #[error("invalid retention CSV at line {line}: {reason}")]
    InvalidRetentionCsv { line: usize, reason: String },

    /// Retention pacing analyzer input is empty, inverted, or out of timeline bounds.
    #[error("invalid retention timeline input: {reason}")]
    InvalidRetentionTimeline { reason: String },
}
