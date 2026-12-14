// SPDX-License-Identifier: Apache-2.0

//! Typed error definitions for multi-platform social video publishing adapters.

use thiserror::Error;

/// Result alias for all `capstudio-upload-social` operations.
pub type SocialUploadResult<T> = Result<T, SocialUploadError>;

/// Errors returned while validating or preparing official social publishing payloads.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum SocialUploadError {
    /// Human-in-the-loop approval is required before preparing an outbound publish request.
    #[error("explicit user approval is required before publishing to {network}")]
    ApprovalRequired { network: &'static str },

    /// Account identifier is missing or contains unsafe characters.
    #[error("invalid account identifier for {network}")]
    InvalidAccountId { network: &'static str },

    /// Media file properties violate the platform's container, duration, or size limits.
    #[error("invalid media specification for {network}: {reason}")]
    InvalidMediaSpec {
        network: &'static str,
        reason: String,
    },

    /// Caption or metadata violates platform-specific limits (hashtags, UTF-16 units, chars).
    #[error("caption validation failed for {network}: {reason}")]
    CaptionValidationFailed {
        network: &'static str,
        reason: String,
    },
}
