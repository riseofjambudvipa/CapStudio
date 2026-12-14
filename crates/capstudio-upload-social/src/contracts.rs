// SPDX-License-Identifier: Apache-2.0

//! Shared contracts, media specifications, and adapter trait for social video publishing.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{SocialUploadError, SocialUploadResult};

/// Supported official social video networks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SocialNetwork {
    InstagramReels,
    FacebookReels,
    TikTok,
    X,
    LinkedIn,
}

impl SocialNetwork {
    /// Stable lowercase identifier for logs and error diagnostics.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InstagramReels => "instagram_reels",
            Self::FacebookReels => "facebook_reels",
            Self::TikTok => "tiktok",
            Self::X => "x",
            Self::LinkedIn => "linkedin",
        }
    }
}

/// Technical specification of the rendered video asset to be uploaded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoMediaSpec {
    pub width: u32,
    pub height: u32,
    pub duration_sec: u32,
    pub file_size_bytes: u64,
    pub mime_type: String,
}

/// Outbound publishing request validated before any HTTP call is issued.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SocialPostRequest {
    pub account_id: String,
    pub caption: String,
    pub media: VideoMediaSpec,
    /// Marks AI-generated content (`is_aigc` on TikTok and disclosure flags where supported).
    pub is_ai_generated: bool,
    /// Explicit creator confirmation gate preventing unapproved autonomous posting.
    pub user_approved: bool,
}

/// Validated, secret-free HTTP upload plan ready for execution by an authenticated transport.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PreparedUploadPlan {
    pub network: SocialNetwork,
    pub endpoint_url: String,
    pub http_method: &'static str,
    pub payload_json: Value,
    pub auth_header_preview: &'static str,
}

/// Trait implemented by every official social network adapter.
pub trait SocialPublisherAdapter: Send + Sync {
    /// Target social network served by this adapter.
    fn network(&self) -> SocialNetwork;

    /// Validates `request` against platform rules and produces a deterministic `PreparedUploadPlan`.
    fn prepare_upload(&self, request: &SocialPostRequest) -> SocialUploadResult<PreparedUploadPlan>;
}

/// Common pre-flight guard checking human approval, account ID safety, and MP4/MOV MIME type.
pub fn validate_common_preflight(
    network: SocialNetwork,
    request: &SocialPostRequest,
) -> SocialUploadResult<()> {
    if !request.user_approved {
        return Err(SocialUploadError::ApprovalRequired {
            network: network.as_str(),
        });
    }
    if request.account_id.trim().is_empty()
        || !request
            .account_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b':'))
    {
        return Err(SocialUploadError::InvalidAccountId {
            network: network.as_str(),
        });
    }
    if request.media.width == 0 || request.media.height == 0 || request.media.file_size_bytes == 0 {
        return Err(SocialUploadError::InvalidMediaSpec {
            network: network.as_str(),
            reason: "video dimensions and file size must be strictly positive".to_owned(),
        });
    }
    let mime = request.media.mime_type.trim().to_ascii_lowercase();
    if mime != "video/mp4" && mime != "video/quicktime" {
        return Err(SocialUploadError::InvalidMediaSpec {
            network: network.as_str(),
            reason: format!("unsupported MIME type '{mime}' (expected video/mp4 or video/quicktime)"),
        });
    }
    Ok(())
}

/// Counts `#hashtag` tokens in a caption.
#[must_use]
pub fn count_caption_hashtags(caption: &str) -> usize {
    caption
        .split_whitespace()
        .filter(|tok| {
            let trimmed = tok.trim_matches(|c: char| !c.is_alphanumeric() && c != '#' && c != '_');
            trimmed.starts_with('#') && trimmed.len() > 1
        })
        .count()
}
