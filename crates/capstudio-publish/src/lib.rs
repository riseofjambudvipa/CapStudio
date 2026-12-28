// SPDX-License-Identifier: Apache-2.0

//! Platform safe-zone masks, cross-post metadata validators, local Retention CSV heatmap
//! importer, and Viral Hook-Score & Retention Pacing Analyzer for CapStudio.

pub mod abr_delivery_validator;
pub mod error;
pub mod metadata_validator;
pub mod retention_analyzer;
pub mod retention_csv;
pub mod safe_zones;

pub use abr_delivery_validator::{
    AbrLadderRung, CicpColorTag, DeliveryAuditInput, DeliveryAuditReport, DeliveryPlatform2026,
    audit_delivery_2026,
};
pub use error::{PublishError, PublishResult};
pub use metadata_validator::{
    CrossPostMetadata, INSTAGRAM_MAX_CAPTION_CHARS, INSTAGRAM_MAX_HASHTAGS, MetadataAuditSummary,
    TIKTOK_MAX_CAPTION_UTF16_UNITS, YOUTUBE_MAX_DESCRIPTION_BYTES, YOUTUBE_MAX_TAGS_CHARS,
    YOUTUBE_MAX_TITLE_CHARS, count_hashtags, validate_cross_post_metadata,
};
pub use retention_analyzer::{
    CaptionWordTiming, PacingFixKind, PacingSuggestion, RetentionAuditReport, RetentionPlatform,
    VisualEvent, VisualEventKind, analyze_retention,
};
pub use retention_csv::{DropOffMarker, RetentionHeatmap, RetentionPoint};
pub use safe_zones::{NormalizedRect, PixelRect, PublishPlatform, SafeZoneMask};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_zone_masks_validate_overlays_and_reject_occluded_regions() {
        let shorts_mask = SafeZoneMask::for_platform(PublishPlatform::YouTubeShorts);
        let centered_caption = NormalizedRect::new(0.10, 0.40, 0.65, 0.15).expect("valid rect");
        assert!(shorts_mask.contains_overlay(centered_caption));

        // Bottom-right overlay collides with YouTube Shorts action rail & channel chrome.
        let occluded_cta = NormalizedRect::new(0.75, 0.80, 0.20, 0.15).expect("valid rect");
        assert!(!shorts_mask.contains_overlay(occluded_cta));

        let px = shorts_mask
            .safe_area
            .to_pixel_rect(1080, 1920)
            .expect("pixel rect");
        assert!(px.width > 0 && px.height > 0);

        // Negative: zero canvas or out-of-bounds rect must be rejected.
        assert!(matches!(
            shorts_mask.safe_area.to_pixel_rect(0, 1920),
            Err(PublishError::InvalidCanvasDimensions { .. })
        ));
        assert!(matches!(
            NormalizedRect::new(0.8, 0.8, 0.5, 0.5),
            Err(PublishError::InvalidOverlayRect { .. })
        ));
    }

    #[test]
    fn cross_post_validator_enforces_utf8_utf16_and_instagram_five_hashtag_limits() {
        let valid_ig = CrossPostMetadata {
            title: String::new(),
            description_or_caption: "Kinetic captions built in Rust #capstudio #rust #video #creator #editing".to_owned(),
            tags: vec![],
            contains_synthetic_media: true,
        };
        let ig_audit = validate_cross_post_metadata(PublishPlatform::InstagramReels, &valid_ig)
            .expect("5 hashtags allowed");
        assert_eq!(ig_audit.hashtag_count, 5);
        assert!(ig_audit.contains_synthetic_media);

        // Negative: 6 hashtags on Instagram Reels must fail.
        let six_tags_ig = CrossPostMetadata {
            description_or_caption: "#a #b #c #d #e #f".to_owned(),
            ..valid_ig
        };
        assert!(matches!(
            validate_cross_post_metadata(PublishPlatform::InstagramReels, &six_tags_ig),
            Err(PublishError::MetadataViolation {
                platform: "instagram_reels",
                ..
            })
        ));

        // Negative: TikTok measures UTF-16 code units; 1,101 astral emojis = 2,202 UTF-16 units (> 2,200).
        let emoji_flood_tiktok = CrossPostMetadata {
            title: String::new(),
            description_or_caption: "🔥".repeat(1_101),
            tags: vec![],
            contains_synthetic_media: false,
        };
        assert!(matches!(
            validate_cross_post_metadata(PublishPlatform::TikTok, &emoji_flood_tiktok),
            Err(PublishError::MetadataViolation {
                platform: "tiktok",
                ..
            })
        ));

        // Negative: YouTube forbids '<' and '>' in titles and caps description at 5,000 UTF-8 bytes.
        let bad_yt = CrossPostMetadata {
            title: "My <Broken> Title".to_owned(),
            description_or_caption: "अ".repeat(1_700), // 3 bytes each = 5,100 UTF-8 bytes > 5,000
            tags: vec!["rust".to_owned()],
            contains_synthetic_media: false,
        };
        assert!(matches!(
            validate_cross_post_metadata(PublishPlatform::YouTubeLongForm, &bad_yt),
            Err(PublishError::MetadataViolation {
                platform: "youtube_long_form",
                reasons,
            }) if reasons.len() == 2
        ));
    }

    #[test]
    fn retention_csv_importer_detects_drop_offs_and_rejects_corrupt_curves() {
        let csv = "\
timestamp_sec,retention_pct
0.0,100.0
5.0,108.5
10.0,92.0
15.0,68.0
20.0,65.0
";
        let heatmap = RetentionHeatmap::from_csv(csv, 15.0).expect("valid retention csv");
        assert_eq!(heatmap.points.len(), 5);
        assert!((heatmap.peak_retention_pct - 108.5).abs() < 1e-6);
        assert_eq!(heatmap.drop_offs.len(), 2);
        assert!((heatmap.drop_offs[0].start_sec - 5.0).abs() < 1e-6);
        assert!((heatmap.drop_offs[1].drop_pct - 24.0).abs() < 1e-6);

        // Negative: non-monotonic timestamps and out-of-range percentages must fail.
        let unsorted = "0.0,100.0\n10.0,80.0\n5.0,70.0\n";
        assert!(matches!(
            RetentionHeatmap::from_csv(unsorted, 10.0),
            Err(PublishError::InvalidRetentionCsv { line: 3, .. })
        ));

        let out_of_range = "0.0,100.0\n5.0,250.0\n";
        assert!(matches!(
            RetentionHeatmap::from_csv(out_of_range, 10.0),
            Err(PublishError::InvalidRetentionCsv { line: 2, .. })
        ));
    }
}
