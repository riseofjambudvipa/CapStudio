// SPDX-License-Identifier: Apache-2.0

//! Official publishing adapters for Instagram Reels, Facebook Reels, TikTok, X, and LinkedIn.

use serde_json::json;

use crate::contracts::{
    PreparedUploadPlan, SocialNetwork, SocialPostRequest, SocialPublisherAdapter,
    count_caption_hashtags, validate_common_preflight,
};
use crate::error::{SocialUploadError, SocialUploadResult};

/// Redacted Authorization header preview ensuring OAuth tokens never leak into logs or plans.
const REDACTED_AUTH_PREVIEW: &str = "Bearer [REDACTED_TOKEN]";

/// Official Instagram Reels publishing adapter (Meta Graph API, max 5 hashtags).
#[derive(Debug, Default, Clone, Copy)]
pub struct InstagramReelsAdapter;

impl SocialPublisherAdapter for InstagramReelsAdapter {
    fn network(&self) -> SocialNetwork {
        SocialNetwork::InstagramReels
    }

    fn prepare_upload(&self, request: &SocialPostRequest) -> SocialUploadResult<PreparedUploadPlan> {
        let net = self.network();
        validate_common_preflight(net, request)?;

        if !(3..=90).contains(&request.media.duration_sec) {
            return Err(SocialUploadError::InvalidMediaSpec {
                network: net.as_str(),
                reason: format!(
                    "Instagram Reels duration must be 3..=90s (got {}s)",
                    request.media.duration_sec
                ),
            });
        }
        let chars = request.caption.chars().count();
        if chars > 2_200 {
            return Err(SocialUploadError::CaptionValidationFailed {
                network: net.as_str(),
                reason: format!("caption has {chars} chars (max 2200)"),
            });
        }
        let hashtags = count_caption_hashtags(&request.caption);
        if hashtags > 5 {
            return Err(SocialUploadError::CaptionValidationFailed {
                network: net.as_str(),
                reason: format!("Instagram Reels allows at most 5 hashtags (got {hashtags})"),
            });
        }

        Ok(PreparedUploadPlan {
            network: net,
            endpoint_url: format!("https://graph.facebook.com/v22.0/{}/media", request.account_id),
            http_method: "POST",
            payload_json: json!({
                "media_type": "REELS",
                "caption": request.caption,
                "share_to_feed": true,
                "is_ai_generated": request.is_ai_generated,
            }),
            auth_header_preview: REDACTED_AUTH_PREVIEW,
        })
    }
}

/// Official Facebook Reels publishing adapter (Meta Graph API).
#[derive(Debug, Default, Clone, Copy)]
pub struct FacebookReelsAdapter;

impl SocialPublisherAdapter for FacebookReelsAdapter {
    fn network(&self) -> SocialNetwork {
        SocialNetwork::FacebookReels
    }

    fn prepare_upload(&self, request: &SocialPostRequest) -> SocialUploadResult<PreparedUploadPlan> {
        let net = self.network();
        validate_common_preflight(net, request)?;

        if !(3..=90).contains(&request.media.duration_sec) {
            return Err(SocialUploadError::InvalidMediaSpec {
                network: net.as_str(),
                reason: format!(
                    "Facebook Reels duration must be 3..=90s (got {}s)",
                    request.media.duration_sec
                ),
            });
        }
        let chars = request.caption.chars().count();
        if chars > 2_200 {
            return Err(SocialUploadError::CaptionValidationFailed {
                network: net.as_str(),
                reason: format!("caption has {chars} chars (max 2200)"),
            });
        }

        Ok(PreparedUploadPlan {
            network: net,
            endpoint_url: format!(
                "https://graph.facebook.com/v22.0/{}/video_reels",
                request.account_id
            ),
            http_method: "POST",
            payload_json: json!({
                "upload_phase": "start",
                "description": request.caption,
                "file_size": request.media.file_size_bytes,
            }),
            auth_header_preview: REDACTED_AUTH_PREVIEW,
        })
    }
}

/// Official TikTok Content Posting API v2 adapter (`is_aigc` + strict 2,200 UTF-16 unit guard).
#[derive(Debug, Default, Clone, Copy)]
pub struct TikTokAdapter;

impl SocialPublisherAdapter for TikTokAdapter {
    fn network(&self) -> SocialNetwork {
        SocialNetwork::TikTok
    }

    fn prepare_upload(&self, request: &SocialPostRequest) -> SocialUploadResult<PreparedUploadPlan> {
        let net = self.network();
        validate_common_preflight(net, request)?;

        if request.media.duration_sec == 0 || request.media.duration_sec > 600 {
            return Err(SocialUploadError::InvalidMediaSpec {
                network: net.as_str(),
                reason: format!(
                    "TikTok video duration must be 1..=600s (got {}s)",
                    request.media.duration_sec
                ),
            });
        }
        let utf16_units = request.caption.encode_utf16().count();
        if utf16_units > 2_200 {
            return Err(SocialUploadError::CaptionValidationFailed {
                network: net.as_str(),
                reason: format!(
                    "TikTok caption has {utf16_units} UTF-16 code units (max 2200)"
                ),
            });
        }

        Ok(PreparedUploadPlan {
            network: net,
            endpoint_url: "https://open.tiktokapis.com/v2/post/publish/video/init/".to_owned(),
            http_method: "POST",
            payload_json: json!({
                "post_info": {
                    "title": request.caption,
                    "privacy_level": "SELF_ONLY",
                    "is_aigc": request.is_ai_generated,
                },
                "source_info": {
                    "source": "FILE_UPLOAD",
                    "video_size": request.media.file_size_bytes,
                }
            }),
            auth_header_preview: REDACTED_AUTH_PREVIEW,
        })
    }
}

/// Official X API v2 video publishing adapter (280-char standard limit, 140s / 512 MiB cap).
#[derive(Debug, Default, Clone, Copy)]
pub struct XAdapter;

impl SocialPublisherAdapter for XAdapter {
    fn network(&self) -> SocialNetwork {
        SocialNetwork::X
    }

    fn prepare_upload(&self, request: &SocialPostRequest) -> SocialUploadResult<PreparedUploadPlan> {
        let net = self.network();
        validate_common_preflight(net, request)?;

        const MAX_X_BYTES: u64 = 512 * 1024 * 1024;
        if request.media.duration_sec == 0 || request.media.duration_sec > 140 {
            return Err(SocialUploadError::InvalidMediaSpec {
                network: net.as_str(),
                reason: format!(
                    "X standard video duration must be 1..=140s (got {}s)",
                    request.media.duration_sec
                ),
            });
        }
        if request.media.file_size_bytes > MAX_X_BYTES {
            return Err(SocialUploadError::InvalidMediaSpec {
                network: net.as_str(),
                reason: "X video exceeds 512 MiB limit".to_owned(),
            });
        }
        let chars = request.caption.chars().count();
        if chars > 280 {
            return Err(SocialUploadError::CaptionValidationFailed {
                network: net.as_str(),
                reason: format!("X post has {chars} chars (max 280)"),
            });
        }

        Ok(PreparedUploadPlan {
            network: net,
            endpoint_url: "https://api.x.com/2/tweets".to_owned(),
            http_method: "POST",
            payload_json: json!({
                "text": request.caption,
                "media_spec": {
                    "total_bytes": request.media.file_size_bytes,
                    "media_type": request.media.mime_type,
                    "media_category": "tweet_video",
                }
            }),
            auth_header_preview: REDACTED_AUTH_PREVIEW,
        })
    }
}

/// Official LinkedIn Posts API video publishing adapter (3,000-char limit, 600s / 200 MiB cap).
#[derive(Debug, Default, Clone, Copy)]
pub struct LinkedInAdapter;

impl SocialPublisherAdapter for LinkedInAdapter {
    fn network(&self) -> SocialNetwork {
        SocialNetwork::LinkedIn
    }

    fn prepare_upload(&self, request: &SocialPostRequest) -> SocialUploadResult<PreparedUploadPlan> {
        let net = self.network();
        validate_common_preflight(net, request)?;

        const MAX_LINKEDIN_BYTES: u64 = 200 * 1024 * 1024;
        if request.media.duration_sec == 0 || request.media.duration_sec > 600 {
            return Err(SocialUploadError::InvalidMediaSpec {
                network: net.as_str(),
                reason: format!(
                    "LinkedIn video duration must be 1..=600s (got {}s)",
                    request.media.duration_sec
                ),
            });
        }
        if request.media.file_size_bytes > MAX_LINKEDIN_BYTES {
            return Err(SocialUploadError::InvalidMediaSpec {
                network: net.as_str(),
                reason: "LinkedIn video exceeds 200 MiB limit".to_owned(),
            });
        }
        let chars = request.caption.chars().count();
        if chars > 3_000 {
            return Err(SocialUploadError::CaptionValidationFailed {
                network: net.as_str(),
                reason: format!("LinkedIn commentary has {chars} chars (max 3000)"),
            });
        }

        Ok(PreparedUploadPlan {
            network: net,
            endpoint_url: "https://api.linkedin.com/rest/posts".to_owned(),
            http_method: "POST",
            payload_json: json!({
                "author": format!("urn:li:person:{}", request.account_id),
                "commentary": request.caption,
                "visibility": "PUBLIC",
                "lifecycleState": "PUBLISHED",
                "distribution": {
                    "feedDistribution": "MAIN_FEED",
                }
            }),
            auth_header_preview: REDACTED_AUTH_PREVIEW,
        })
    }
}
