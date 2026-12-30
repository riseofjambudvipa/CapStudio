// SPDX-License-Identifier: Apache-2.0

//! 153-language offline Unicode CLDR + custom Ultra-HD Emoji Pack index (`ADR-005`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::{TextError, TextResult};

/// Supported raster/vector formats inside downloadable CapStudio Ultra-HD Emoji Packs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EmojiAssetFormat {
    /// Static Ultra-HD PNG with alpha channel.
    Png,
    /// Static or animated WebP.
    Webp,
    /// Vector Lottie animation JSON.
    LottieJson,
    /// Scalable vector SVG.
    Svg,
}

/// A single emoji entry indexed across Unicode CLDR locales and pack asset paths.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmojiEntry {
    /// Canonical Unicode codepoint sequence (e.g. `"1f525"` or `"2764-fe0f"`).
    pub codepoint: String,
    /// Canonical ASCII shortcode (e.g. `"fire"`, `"red_heart"`).
    pub shortcode: String,
    /// Owning emoji pack identifier (e.g. `"google_noto_animated"`, `"custom_uhd_pack"`).
    pub pack_id: String,
    /// Relative asset path inside the verified pack directory (no `..` or root prefix).
    pub asset_rel_path: String,
    /// Whether the asset contains frame/vector animation.
    pub animated: bool,
    /// Asset file format.
    pub format: EmojiAssetFormat,
    /// Localized search keywords keyed by BCP-47 locale tag (e.g. `"en"`, `"hi"`, `"ar"`).
    pub keywords_by_locale: BTreeMap<String, Vec<String>>,
}

/// Offline multilingual search index for CLDR + custom Ultra-HD Emoji Packs.
#[derive(Debug, Default, Clone)]
pub struct EmojiPackIndex {
    entries: Vec<EmojiEntry>,
}

impl EmojiPackIndex {
    /// Creates an empty emoji pack index.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Validates and registers an [`EmojiEntry`], rejecting path-traversal asset paths.
    pub fn register_entry(&mut self, entry: EmojiEntry) -> TextResult<()> {
        if entry.shortcode.trim().is_empty() || entry.pack_id.trim().is_empty() {
            return Err(TextError::InvalidArgument(
                "emoji shortcode and pack_id must not be empty".to_string(),
            ));
        }
        validate_safe_rel_path(&entry.asset_rel_path)?;
        self.entries.push(entry);
        Ok(())
    }

    /// Returns total indexed emoji entries across all registered packs.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns `true` if no emoji entries are registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Searches indexed emojis by localized CLDR keywords (`locale` + `"en"` fallback) and shortcode.
    pub fn search(&self, query: &str, locale: &str, limit: usize) -> TextResult<Vec<&EmojiEntry>> {
        let needle = query.trim().to_lowercase();
        if needle.is_empty() {
            return Err(TextError::InvalidArgument(
                "emoji search query must not be empty".to_string(),
            ));
        }
        if limit == 0 {
            return Ok(Vec::new());
        }

        let normalized_locale = locale.trim().to_lowercase();
        let mut scored: Vec<(u8, &EmojiEntry)> = Vec::new();

        for entry in &self.entries {
            if let Some(score) = score_entry(entry, &needle, &normalized_locale) {
                scored.push((score, entry));
            }
        }

        scored.sort_by(|(sa, ea), (sb, eb)| {
            sb.cmp(sa).then_with(|| ea.shortcode.cmp(&eb.shortcode))
        });
        Ok(scored.into_iter().take(limit).map(|(_, e)| e).collect())
    }
}

fn score_entry(entry: &EmojiEntry, needle: &str, locale: &str) -> Option<u8> {
    let mut best: Option<u8> = None;

    let shortcode = entry.shortcode.to_lowercase();
    if shortcode == needle {
        best = Some(100);
    } else if shortcode.starts_with(needle) {
        best = Some(best.unwrap_or(0).max(80));
    } else if shortcode.contains(needle) {
        best = Some(best.unwrap_or(0).max(60));
    }

    for loc in [locale, "en"] {
        if let Some(keywords) = entry.keywords_by_locale.get(loc) {
            for kw in keywords {
                let lower = kw.to_lowercase();
                let score = if lower == needle {
                    95
                } else if lower.starts_with(needle) {
                    75
                } else if lower.contains(needle) {
                    55
                } else {
                    0
                };
                if score > 0 {
                    best = Some(best.unwrap_or(0).max(score));
                }
            }
        }
    }

    best
}

fn validate_safe_rel_path(path: &str) -> TextResult<()> {
    let bad_chars = path.bytes().any(|b| b == 0 || b < 0x20 || b == 0x7F);
    let bad_seg = path.split('/').any(|s| s.is_empty() || s == "." || s == "..");
    if path.is_empty()
        || path != path.trim()
        || bad_chars
        || path.starts_with('/')
        || path.contains('\\')
        || path.contains(':')
        || bad_seg
    {
        return Err(TextError::InvalidArgument(format!(
            "unsafe emoji asset relative path: `{path}`"
        )));
    }
    Ok(())
}
