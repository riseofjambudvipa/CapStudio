// SPDX-License-Identifier: Apache-2.0

//! Official YouTube Data API v3 resumable upload initializer and 256 KiB chunk state machine.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::error::{YouTubeUploadError, YouTubeUploadResult};

/// Mandatory chunk granularity (256 KiB) required by Google/YouTube resumable uploads.
pub const YOUTUBE_CHUNK_GRANULARITY_BYTES: u64 = 256 * 1024;
/// Maximum YouTube title length in Unicode characters.
pub const YOUTUBE_MAX_TITLE_CHARS: usize = 100;
/// Maximum YouTube description length in UTF-8 bytes.
pub const YOUTUBE_MAX_DESCRIPTION_BYTES: usize = 5_000;
/// Maximum combined YouTube tags length in characters.
pub const YOUTUBE_MAX_TAGS_CHARS: usize = 500;
/// Redacted auth header preview (never logs raw OAuth bearer tokens).
pub const REDACTED_AUTH_PREVIEW: &str = "Bearer [REDACTED_TOKEN]";

/// YouTube video visibility state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum YouTubePrivacyStatus {
    Private,
    Unlisted,
    Public,
}

impl YouTubePrivacyStatus {
    /// Exact YouTube Data API v3 `status.privacyStatus` string value.
    #[must_use]
    pub const fn as_api_str(self) -> &'static str {
        match self {
            Self::Private => "private",
            Self::Unlisted => "unlisted",
            Self::Public => "public",
        }
    }
}

/// Complete YouTube Data API v3 video metadata with explicit compliance & status preservation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct YouTubeVideoMetadata {
    pub title: String,
    pub description: String,
    pub tags: Vec<String>,
    pub category_id: String,
    pub default_language: Option<String>,
    pub privacy_status: YouTubePrivacyStatus,
    /// Mandatory AI / altered synthetic media disclosure (`status.containsSyntheticMedia`).
    pub contains_synthetic_media: bool,
    /// Explicitly preserved to prevent accidental reset on API writes (`status.embeddable`).
    pub embeddable: bool,
    /// Explicitly preserved to prevent accidental reset (`status.publicStatsViewable`).
    pub public_stats_viewable: bool,
    pub self_declared_made_for_kids: bool,
    /// Human-in-the-loop gate preventing unapproved autonomous uploads.
    pub user_approved: bool,
}

/// Prepared `POST` initiation request for a YouTube Data API v3 resumable upload session.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResumableInitRequest {
    pub endpoint_url: String,
    pub http_method: &'static str,
    pub content_length_bytes: u64,
    pub content_type: String,
    pub auth_header_preview: &'static str,
    pub payload_json: Value,
}

/// Single HTTP `PUT` chunk instruction in a resumable upload session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResumableChunkRequest {
    pub session_url: String,
    pub byte_start: u64,
    pub byte_end_inclusive: u64,
    pub total_bytes: u64,
    pub content_range_header: String,
}

/// Validates `metadata` and prepares a compliant YouTube Data API v3 resumable init request.
pub fn build_resumable_init_request(
    metadata: &YouTubeVideoMetadata,
    total_bytes: u64,
    mime_type: &str,
) -> YouTubeUploadResult<ResumableInitRequest> {
    if !metadata.user_approved {
        return Err(YouTubeUploadError::ApprovalRequired);
    }
    if metadata.title.trim().is_empty() {
        return Err(YouTubeUploadError::InvalidMetadata {
            reason: "title must not be empty".to_owned(),
        });
    }
    let title_chars = metadata.title.chars().count();
    if title_chars > YOUTUBE_MAX_TITLE_CHARS {
        return Err(YouTubeUploadError::InvalidMetadata {
            reason: format!("title exceeds {YOUTUBE_MAX_TITLE_CHARS} chars (got {title_chars})"),
        });
    }
    if metadata.title.contains('<') || metadata.title.contains('>') {
        return Err(YouTubeUploadError::InvalidMetadata {
            reason: "title must not contain '<' or '>'".to_owned(),
        });
    }
    let desc_bytes = metadata.description.len();
    if desc_bytes > YOUTUBE_MAX_DESCRIPTION_BYTES {
        return Err(YouTubeUploadError::InvalidMetadata {
            reason: format!(
                "description exceeds {YOUTUBE_MAX_DESCRIPTION_BYTES} UTF-8 bytes (got {desc_bytes})"
            ),
        });
    }
    let tags_chars: usize = metadata.tags.iter().map(|t| t.chars().count()).sum();
    if tags_chars > YOUTUBE_MAX_TAGS_CHARS {
        return Err(YouTubeUploadError::InvalidMetadata {
            reason: format!("tags exceed {YOUTUBE_MAX_TAGS_CHARS} chars (got {tags_chars})"),
        });
    }
    if total_bytes == 0 {
        return Err(YouTubeUploadError::InvalidMetadata {
            reason: "video file size must be > 0 bytes".to_owned(),
        });
    }
    let mime = mime_type.trim().to_ascii_lowercase();
    if !mime.starts_with("video/")
        || mime.len() == 6
        || mime.bytes().any(|b| !(b.is_ascii_alphanumeric() || matches!(b, b'/' | b'-' | b'.' | b'+')))
    {
        return Err(YouTubeUploadError::InvalidMetadata {
            reason: format!("expected clean video/* MIME type (got '{mime}')"),
        });
    }

    let mut snippet = json!({
        "title": metadata.title,
        "description": metadata.description,
        "tags": metadata.tags,
        "categoryId": metadata.category_id,
    });
    if let Some(ref lang) = metadata.default_language
        && !lang.trim().is_empty()
    {
        snippet["defaultLanguage"] = json!(lang);
    }

    let payload_json = json!({
        "snippet": snippet,
        "status": {
            "privacyStatus": metadata.privacy_status.as_api_str(),
            "containsSyntheticMedia": metadata.contains_synthetic_media,
            "embeddable": metadata.embeddable,
            "publicStatsViewable": metadata.public_stats_viewable,
            "selfDeclaredMadeForKids": metadata.self_declared_made_for_kids,
        }
    });

    Ok(ResumableInitRequest {
        endpoint_url:
            "https://www.googleapis.com/upload/youtube/v3/videos?uploadType=resumable&part=snippet,status"
                .to_owned(),
        http_method: "POST",
        content_length_bytes: total_bytes,
        content_type: mime,
        auth_header_preview: REDACTED_AUTH_PREVIEW,
        payload_json,
    })
}

/// Crash-resilient 256 KiB-aligned resumable upload session tracker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResumableUploadSession {
    session_url: String,
    total_bytes: u64,
    bytes_uploaded: u64,
    chunk_size_bytes: u64,
}

impl ResumableUploadSession {
    /// Creates a new validated resumable upload session.
    pub fn new(
        session_url: impl Into<String>,
        total_bytes: u64,
        chunk_size_bytes: u64,
    ) -> YouTubeUploadResult<Self> {
        let session_url = session_url.into();
        const PREFIX: &str = "https://www.googleapis.com/upload/youtube/v3/videos";
        let Some(rest) = session_url.strip_prefix(PREFIX) else {
            return Err(YouTubeUploadError::UnsafeSessionUrl);
        };
        if !(rest.is_empty() || rest.starts_with('?'))
            || session_url.contains("..")
            || session_url.contains('\\')
            || session_url.bytes().any(|b| b < 0x20 || b == 0x7f)
        {
            return Err(YouTubeUploadError::UnsafeSessionUrl);
        }
        if total_bytes == 0 {
            return Err(YouTubeUploadError::InvalidMetadata {
                reason: "total_bytes must be > 0".to_owned(),
            });
        }
        if chunk_size_bytes == 0 || !chunk_size_bytes.is_multiple_of(YOUTUBE_CHUNK_GRANULARITY_BYTES)
        {
            return Err(YouTubeUploadError::InvalidChunkAlignment {
                chunk_bytes: chunk_size_bytes,
                reason: "chunk size must be a positive multiple of 256 KiB (262144 bytes)",
            });
        }
        Ok(Self {
            session_url,
            total_bytes,
            bytes_uploaded: 0,
            chunk_size_bytes,
        })
    }

    /// Returns `true` when all bytes have been uploaded.
    #[must_use]
    pub const fn is_complete(&self) -> bool {
        self.bytes_uploaded >= self.total_bytes
    }

    /// Returns the next `Content-Range` chunk request, or `None` if upload is complete.
    #[must_use]
    pub fn next_chunk(&self) -> Option<ResumableChunkRequest> {
        if self.is_complete() {
            return None;
        }
        let start = self.bytes_uploaded;
        let remaining = self.total_bytes - start;
        let len = remaining.min(self.chunk_size_bytes);
        let end_inclusive = start + len - 1;
        Some(ResumableChunkRequest {
            session_url: self.session_url.clone(),
            byte_start: start,
            byte_end_inclusive: end_inclusive,
            total_bytes: self.total_bytes,
            content_range_header: format!("bytes {start}-{end_inclusive}/{}", self.total_bytes),
        })
    }

    /// Advances the uploaded byte offset after a confirmed `308 Resume Incomplete` / `200 OK`.
    pub fn record_chunk_acknowledged(&mut self, byte_end_inclusive: u64) -> YouTubeUploadResult<()> {
        if byte_end_inclusive >= self.total_bytes {
            return Err(YouTubeUploadError::InvalidRangeHeader {
                header: format!("bytes=0-{byte_end_inclusive}"),
            });
        }
        let next_offset = byte_end_inclusive + 1;
        if next_offset < self.bytes_uploaded {
            return Err(YouTubeUploadError::InvalidRangeHeader {
                header: format!("bytes=0-{byte_end_inclusive} regresses past {}", self.bytes_uploaded),
            });
        }
        self.bytes_uploaded = next_offset;
        Ok(())
    }

    /// Recovers exact upload progress from a YouTube `308` response `Range: bytes=0-<end>` header.
    pub fn resume_from_range_header(&mut self, range_header: &str) -> YouTubeUploadResult<u64> {
        let trimmed = range_header.trim();
        let rest = trimmed
            .strip_prefix("bytes=0-")
            .ok_or_else(|| YouTubeUploadError::InvalidRangeHeader {
                header: trimmed.to_owned(),
            })?;
        let end_inclusive =
            rest.parse::<u64>()
                .map_err(|_| YouTubeUploadError::InvalidRangeHeader {
                    header: trimmed.to_owned(),
                })?;
        self.record_chunk_acknowledged(end_inclusive)?;
        Ok(self.bytes_uploaded)
    }

    /// Returns bytes acknowledged so far.
    #[must_use]
    pub const fn bytes_uploaded(&self) -> u64 {
        self.bytes_uploaded
    }
}
