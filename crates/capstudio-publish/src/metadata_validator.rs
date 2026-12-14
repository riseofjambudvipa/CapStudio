// SPDX-License-Identifier: Apache-2.0

//! Cross-post metadata validator enforcing YouTube UTF-8 byte limits, TikTok UTF-16 code unit
//! limits, Instagram Reels max-5 hashtag rules, and AI synthetic media disclosures.

use serde::{Deserialize, Serialize};

use crate::error::{PublishError, PublishResult};
use crate::safe_zones::PublishPlatform;

/// YouTube title character ceiling.
pub const YOUTUBE_MAX_TITLE_CHARS: usize = 100;
/// YouTube description UTF-8 byte ceiling.
pub const YOUTUBE_MAX_DESCRIPTION_BYTES: usize = 5_000;
/// YouTube combined tags length ceiling.
pub const YOUTUBE_MAX_TAGS_CHARS: usize = 500;
/// Instagram Reels caption character ceiling.
pub const INSTAGRAM_MAX_CAPTION_CHARS: usize = 2_200;
/// Instagram Reels strict hashtag limit (anti-spam best practice & API limit).
pub const INSTAGRAM_MAX_HASHTAGS: usize = 5;
/// TikTok caption limit measured strictly in UTF-16 code units.
pub const TIKTOK_MAX_CAPTION_UTF16_UNITS: usize = 2_200;

/// Metadata payload submitted for cross-platform validation prior to upload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrossPostMetadata {
    pub title: String,
    pub description_or_caption: String,
    pub tags: Vec<String>,
    /// Marks AI-generated or synthetically altered content (`containsSyntheticMedia` / `is_aigc`).
    pub contains_synthetic_media: bool,
}

/// Quantitative metrics computed during metadata validation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MetadataAuditSummary {
    pub platform: PublishPlatform,
    pub title_chars: usize,
    pub caption_utf8_bytes: usize,
    pub caption_utf16_units: usize,
    pub hashtag_count: usize,
    pub contains_synthetic_media: bool,
}

/// Counts distinct `#hashtag` tokens inside a caption string.
#[must_use]
pub fn count_hashtags(text: &str) -> usize {
    text.split_whitespace()
        .filter(|token| {
            let trimmed = token.trim_matches(|c: char| !c.is_alphanumeric() && c != '#' && c != '_');
            trimmed.starts_with('#') && trimmed.len() > 1
        })
        .count()
}

/// Validates `metadata` against the exact encoding and policy limits of `platform`.
pub fn validate_cross_post_metadata(
    platform: PublishPlatform,
    metadata: &CrossPostMetadata,
) -> PublishResult<MetadataAuditSummary> {
    let mut violations = Vec::new();
    let title_chars = metadata.title.chars().count();
    let caption_utf8_bytes = metadata.description_or_caption.len();
    let caption_utf16_units = metadata.description_or_caption.encode_utf16().count();
    let hashtag_count = count_hashtags(&metadata.description_or_caption);

    match platform {
        PublishPlatform::YouTubeLongForm | PublishPlatform::YouTubeShorts => {
            if metadata.title.trim().is_empty() {
                violations.push("YouTube title must not be empty".to_owned());
            }
            if title_chars > YOUTUBE_MAX_TITLE_CHARS {
                violations.push(format!(
                    "YouTube title has {title_chars} chars (max {YOUTUBE_MAX_TITLE_CHARS})"
                ));
            }
            if metadata.title.contains('<') || metadata.title.contains('>') {
                violations.push("YouTube title must not contain '<' or '>'".to_owned());
            }
            if caption_utf8_bytes > YOUTUBE_MAX_DESCRIPTION_BYTES {
                violations.push(format!(
                    "YouTube description is {caption_utf8_bytes} UTF-8 bytes (max {YOUTUBE_MAX_DESCRIPTION_BYTES})"
                ));
            }
            let tags_total: usize = metadata.tags.iter().map(|t| t.chars().count()).sum();
            if tags_total > YOUTUBE_MAX_TAGS_CHARS {
                violations.push(format!(
                    "YouTube tags total {tags_total} chars (max {YOUTUBE_MAX_TAGS_CHARS})"
                ));
            }
        }
        PublishPlatform::InstagramReels => {
            let caption_chars = metadata.description_or_caption.chars().count();
            if caption_chars > INSTAGRAM_MAX_CAPTION_CHARS {
                violations.push(format!(
                    "Instagram Reels caption has {caption_chars} chars (max {INSTAGRAM_MAX_CAPTION_CHARS})"
                ));
            }
            if hashtag_count > INSTAGRAM_MAX_HASHTAGS {
                violations.push(format!(
                    "Instagram Reels caption has {hashtag_count} hashtags (max {INSTAGRAM_MAX_HASHTAGS})"
                ));
            }
        }
        PublishPlatform::TikTok => {
            if caption_utf16_units > TIKTOK_MAX_CAPTION_UTF16_UNITS {
                violations.push(format!(
                    "TikTok caption has {caption_utf16_units} UTF-16 code units (max {TIKTOK_MAX_CAPTION_UTF16_UNITS})"
                ));
            }
        }
    }

    if !violations.is_empty() {
        return Err(PublishError::MetadataViolation {
            platform: platform.as_str(),
            reasons: violations,
        });
    }

    Ok(MetadataAuditSummary {
        platform,
        title_chars,
        caption_utf8_bytes,
        caption_utf16_units,
        hashtag_count,
        contains_synthetic_media: metadata.contains_synthetic_media,
    })
}
