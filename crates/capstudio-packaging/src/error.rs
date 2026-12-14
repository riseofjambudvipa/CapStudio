// SPDX-License-Identifier: Apache-2.0

//! Typed errors for `.capstudio` portable archives and `ADR-005` Ultra-HD Emoji Pack installation.

use thiserror::Error;

/// Result alias for `capstudio-packaging` operations.
pub type PackagingResult<T> = Result<T, PackagingError>;

/// Failures raised while validating archive paths, packing/unpacking `.capstudio`
/// archives, or verifying downloadable Ultra-HD Emoji Packs.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum PackagingError {
    /// Entry path attempted Zip-Slip directory traversal or absolute/drive-prefix escape.
    #[error("zip-slip / path traversal blocked for `{path}`: {reason}")]
    ZipSlipDetected { path: String, reason: String },

    /// Entry path violated cross-platform portability rules (e.g. Windows reserved names).
    #[error("invalid archive path `{path}`: {reason}")]
    InvalidArchivePath { path: String, reason: String },

    /// Duplicate normalized entry path supplied to the packager.
    #[error("duplicate archive entry `{path}`")]
    DuplicateEntry { path: String },

    /// Archive entry count or total uncompressed byte budget exceeded safe limits.
    #[error("archive resource limit exceeded: {reason}")]
    SizeLimitExceeded { reason: String },

    /// SHA-256 digest of an archive entry or emoji pack asset did not match.
    #[error("SHA-256 mismatch for `{path}`: expected `{expected}`, computed `{actual}`")]
    ChecksumMismatch {
        path: String,
        expected: String,
        actual: String,
    },

    /// Binary `.capstudio` framing or manifest metadata is invalid.
    #[error("invalid .capstudio archive: {reason}")]
    InvalidArchive { reason: String },

    /// `ADR-005` `pack.json` metadata or license failed verification.
    #[error("invalid emoji pack `{pack_id}`: {reason}")]
    InvalidEmojiPack { pack_id: String, reason: String },

    /// JSON serialization or deserialization error.
    #[error("serialization error: {0}")]
    Serialization(String),
}
