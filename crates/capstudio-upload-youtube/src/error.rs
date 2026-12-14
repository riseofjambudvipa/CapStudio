// SPDX-License-Identifier: Apache-2.0

//! Typed error definitions for YouTube Data API v3 resumable video, thumbnail, and caption uploads.

use thiserror::Error;

/// Result alias for all `capstudio-upload-youtube` operations.
pub type YouTubeUploadResult<T> = Result<T, YouTubeUploadError>;

/// Errors returned while validating YouTube metadata, chunk alignment, or asset uploads.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum YouTubeUploadError {
    /// Explicit creator approval is required before preparing an upload request.
    #[error("explicit user approval is required before uploading to YouTube")]
    ApprovalRequired,

    /// Video metadata violates YouTube Data API v3 title, description, or tag constraints.
    #[error("invalid YouTube video metadata: {reason}")]
    InvalidMetadata { reason: String },

    /// Upload session URI is not an official HTTPS Google APIs endpoint.
    #[error("unsafe or non-official YouTube upload session URL blocked")]
    UnsafeSessionUrl,

    /// Chunk size violates YouTube's mandatory 256 KiB granularity for non-final chunks.
    #[error("invalid resumable chunk size {chunk_bytes}: {reason}")]
    InvalidChunkAlignment {
        chunk_bytes: u64,
        reason: &'static str,
    },

    /// Server `Range` header could not be parsed or exceeds total file size.
    #[error("invalid resumable Range header: '{header}'")]
    InvalidRangeHeader { header: String },

    /// YouTube video ID failed strict format validation.
    #[error("invalid YouTube video id: '{video_id}'")]
    InvalidVideoId { video_id: String },

    /// Thumbnail exceeds 2 MiB or uses an unsupported image MIME type.
    #[error("invalid YouTube thumbnail: {reason}")]
    InvalidThumbnail { reason: String },

    /// Caption track language, format, or size is invalid.
    #[error("invalid YouTube caption track: {reason}")]
    InvalidCaption { reason: String },
}
