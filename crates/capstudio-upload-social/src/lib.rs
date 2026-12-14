// SPDX-License-Identifier: Apache-2.0

//! Official publishing adapters for Instagram Reels, Facebook Reels, TikTok (`is_aigc` + UTF-16
//! guard), X, and LinkedIn with strict pre-flight human approval and platform validators.

pub mod adapters;
pub mod contracts;
pub mod error;

pub use adapters::{
    FacebookReelsAdapter, InstagramReelsAdapter, LinkedInAdapter, TikTokAdapter, XAdapter,
};
pub use contracts::{
    PreparedUploadPlan, SocialNetwork, SocialPostRequest, SocialPublisherAdapter, VideoMediaSpec,
    count_caption_hashtags, validate_common_preflight,
};
pub use error::{SocialUploadError, SocialUploadResult};

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_request() -> SocialPostRequest {
        SocialPostRequest {
            account_id: "creator_42".to_owned(),
            caption: "Offline Rust video editing #capstudio #rust #video".to_owned(),
            media: VideoMediaSpec {
                width: 1080,
                height: 1920,
                duration_sec: 30,
                file_size_bytes: 12 * 1024 * 1024,
                mime_type: "video/mp4".to_owned(),
            },
            is_ai_generated: true,
            user_approved: true,
        }
    }

    #[test]
    fn all_five_social_adapters_prepare_valid_redacted_plans() {
        let req = sample_request();

        let ig = InstagramReelsAdapter
            .prepare_upload(&req)
            .expect("IG Reels plan");
        assert_eq!(ig.payload_json["media_type"], "REELS");
        assert_eq!(ig.auth_header_preview, "Bearer [REDACTED_TOKEN]");

        let fb = FacebookReelsAdapter
            .prepare_upload(&req)
            .expect("FB Reels plan");
        assert_eq!(fb.payload_json["upload_phase"], "start");

        let tt = TikTokAdapter.prepare_upload(&req).expect("TikTok plan");
        assert_eq!(tt.payload_json["post_info"]["is_aigc"], true);
        assert_eq!(tt.payload_json["post_info"]["privacy_level"], "SELF_ONLY");

        let x = XAdapter.prepare_upload(&req).expect("X plan");
        assert!(x.endpoint_url.contains("/2/tweets"));

        let li = LinkedInAdapter.prepare_upload(&req).expect("LinkedIn plan");
        assert_eq!(li.payload_json["author"], "urn:li:person:creator_42");
    }

    #[test]
    fn platform_validators_block_ig_hashtag_spam_tiktok_utf16_overflow_and_x_length() {
        // Negative 1: Instagram Reels >5 hashtags blocked.
        let mut ig_spam = sample_request();
        ig_spam.caption = "#one #two #three #four #five #six".to_owned();
        assert!(matches!(
            InstagramReelsAdapter.prepare_upload(&ig_spam),
            Err(SocialUploadError::CaptionValidationFailed {
                network: "instagram_reels",
                ..
            })
        ));

        // Negative 2: TikTok >2,200 UTF-16 code units (1,101 astral emojis = 2,202 UTF-16 units).
        let mut tt_overflow = sample_request();
        tt_overflow.caption = "🎬".repeat(1_101);
        assert!(matches!(
            TikTokAdapter.prepare_upload(&tt_overflow),
            Err(SocialUploadError::CaptionValidationFailed {
                network: "tiktok",
                ..
            })
        ));

        // Negative 3: X >280 chars blocked.
        let mut x_long = sample_request();
        x_long.caption = "a".repeat(281);
        assert!(matches!(
            XAdapter.prepare_upload(&x_long),
            Err(SocialUploadError::CaptionValidationFailed { network: "x", .. })
        ));

        // Negative 4: LinkedIn >3,000 chars blocked.
        let mut li_long = sample_request();
        li_long.caption = "b".repeat(3_001);
        assert!(matches!(
            LinkedInAdapter.prepare_upload(&li_long),
            Err(SocialUploadError::CaptionValidationFailed {
                network: "linkedin",
                ..
            })
        ));
    }

    #[test]
    fn human_approval_gate_and_media_mime_guards_fail_closed() {
        let mut unapproved = sample_request();
        unapproved.user_approved = false;
        assert!(matches!(
            TikTokAdapter.prepare_upload(&unapproved),
            Err(SocialUploadError::ApprovalRequired { network: "tiktok" })
        ));

        let mut bad_mime = sample_request();
        bad_mime.media.mime_type = "video/x-msvideo".to_owned();
        assert!(matches!(
            InstagramReelsAdapter.prepare_upload(&bad_mime),
            Err(SocialUploadError::InvalidMediaSpec {
                network: "instagram_reels",
                ..
            })
        ));
    }
}
