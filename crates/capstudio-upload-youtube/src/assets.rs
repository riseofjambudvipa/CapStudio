// SPDX-License-Identifier: Apache-2.0

//! YouTube Data API v3 thumbnail (`thumbnails.set`) and caption (`captions.insert`) planners.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::error::{YouTubeUploadError, YouTubeUploadResult};
use crate::resumable::REDACTED_AUTH_PREVIEW;

/// Maximum YouTube custom thumbnail file size (2 MiB).
pub const YOUTUBE_MAX_THUMBNAIL_BYTES: u64 = 2 * 1024 * 1024;

/// Supported subtitle/caption formats for YouTube Data API v3 `captions.insert`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CaptionFormat {
    Srt,
    WebVtt,
    Sbv,
}

impl CaptionFormat {
    /// Returns the MIME content type for the caption format.
    #[must_use]
    pub const fn mime_type(self) -> &'static str {
        match self {
            Self::Srt => "application/x-subrip",
            Self::WebVtt => "text/vtt",
            Self::Sbv => "text/plain",
        }
    }
}

/// Prepared thumbnail upload request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreparedThumbnailUpload {
    pub endpoint_url: String,
    pub mime_type: String,
    pub size_bytes: u64,
    pub auth_header_preview: &'static str,
}

/// Prepared caption track upload request.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PreparedCaptionUpload {
    pub endpoint_url: String,
    pub caption_mime_type: &'static str,
    pub metadata_json: Value,
    pub auth_header_preview: &'static str,
}

/// Validates a YouTube 11-character base64url video ID.
pub fn validate_youtube_video_id(video_id: &str) -> YouTubeUploadResult<()> {
    if video_id.len() != 11
        || !video_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(YouTubeUploadError::InvalidVideoId {
            video_id: video_id.to_owned(),
        });
    }
    Ok(())
}

/// Validates and prepares a `thumbnails.set` upload request (`<= 2 MiB`, JPEG or PNG).
pub fn prepare_thumbnail_upload(
    video_id: &str,
    mime_type: &str,
    size_bytes: u64,
) -> YouTubeUploadResult<PreparedThumbnailUpload> {
    validate_youtube_video_id(video_id)?;
    let mime = mime_type.trim().to_ascii_lowercase();
    if mime != "image/jpeg" && mime != "image/png" {
        return Err(YouTubeUploadError::InvalidThumbnail {
            reason: format!("unsupported thumbnail MIME '{mime}' (expected image/jpeg or image/png)"),
        });
    }
    if size_bytes == 0 || size_bytes > YOUTUBE_MAX_THUMBNAIL_BYTES {
        return Err(YouTubeUploadError::InvalidThumbnail {
            reason: format!(
                "thumbnail size must be 1..={YOUTUBE_MAX_THUMBNAIL_BYTES} bytes (got {size_bytes})"
            ),
        });
    }

    Ok(PreparedThumbnailUpload {
        endpoint_url: format!(
            "https://www.googleapis.com/upload/youtube/v3/thumbnails/set?videoId={video_id}&uploadType=media"
        ),
        mime_type: mime,
        size_bytes,
        auth_header_preview: REDACTED_AUTH_PREVIEW,
    })
}

/// Validates and prepares a `captions.insert` multipart metadata upload request.
pub fn prepare_caption_upload(
    video_id: &str,
    language_bcp47: &str,
    track_name: &str,
    format: CaptionFormat,
    size_bytes: u64,
    is_draft: bool,
) -> YouTubeUploadResult<PreparedCaptionUpload> {
    validate_youtube_video_id(video_id)?;
    let lang = language_bcp47.trim();
    if lang.is_empty()
        || lang.len() > 16
        || !lang
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
    {
        return Err(YouTubeUploadError::InvalidCaption {
            reason: format!("invalid BCP-47 language tag '{lang}'"),
        });
    }
    if size_bytes == 0 {
        return Err(YouTubeUploadError::InvalidCaption {
            reason: "caption payload must be > 0 bytes".to_owned(),
        });
    }

    Ok(PreparedCaptionUpload {
        endpoint_url:
            "https://www.googleapis.com/upload/youtube/v3/captions?part=snippet&uploadType=multipart"
                .to_owned(),
        caption_mime_type: format.mime_type(),
        metadata_json: json!({
            "snippet": {
                "videoId": video_id,
                "language": lang,
                "name": track_name.trim(),
                "isDraft": is_draft,
            }
        }),
        auth_header_preview: REDACTED_AUTH_PREVIEW,
    })
}
