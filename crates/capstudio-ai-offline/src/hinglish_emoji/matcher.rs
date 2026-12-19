// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Three-tier `ADR-005` Hinglish & multilingual semantic emoji matcher.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::{OfflineAiError, OfflineAiResult};
use crate::semantic_emoji::{EmojiEmbeddingEntry, SemanticEmojiMatcher};

/// Default built-in animated emoji pack ID for Tier-1 Hinglish idiom hits.
pub const DEFAULT_EMOJI_PACK_ID: &str = "google_noto_animated";

/// Resolution tier that satisfied a caption emoji lookup (`ADR-005`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EmojiMatchTier {
    /// Tier 1: Zero-RAM CLDR / Hinglish creator idiom or custom UHD emoji pack alias hit.
    Tier1IdiomCldr,
    /// Tier 2: Offline cosine-similarity semantic vector fallback (`MiniLM-L12-v2`).
    Tier2SemanticVector,
    /// Tier 3: Opt-in cloud fallback descriptor returned because offline tiers missed.
    Tier3CloudFallbackOptIn,
    /// No offline match found and cloud fallback is disabled.
    NoMatch,
}

/// Single emoji hit returned by `HinglishEmojiMatcher`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HinglishEmojiHit {
    /// Canonical emoji shortcode (e.g. `"fire"`, `"money_bag"`).
    pub shortcode: String,
    /// Owning emoji pack ID (built-in or custom UHD pack).
    pub pack_id: String,
    /// Optional Unicode glyph or asset label for preview rendering.
    pub glyph: Option<String>,
    /// Matched phrase (for Tier 1) or `"semantic_vector"` (for Tier 2).
    pub matched_phrase: String,
    /// Confidence / cosine score in `[-1.0, 1.0]`.
    pub score: f32,
    /// Tier that produced this hit.
    pub tier: EmojiMatchTier,
}

/// Descriptor for `ADR-005` Tier-3 opt-in cloud fallback (never invoked without user consent).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudFallbackDescriptor {
    /// Logical cloud endpoint capability identifier.
    pub capability: String,
    /// Normalized caption text eligible for user-approved cloud lookup.
    pub query_text: String,
    /// Always `true` to enforce explicit opt-in consent before any network call.
    pub requires_explicit_user_consent: bool,
}

/// Full resolution result from `HinglishEmojiMatcher::match_caption`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HinglishEmojiResolution {
    /// Winning tier for this caption query.
    pub tier: EmojiMatchTier,
    /// Ranked emoji hits (empty for `Tier3CloudFallbackOptIn` and `NoMatch`).
    pub hits: Vec<HinglishEmojiHit>,
    /// Populated only when offline tiers miss and `cloud_fallback_opt_in == true`.
    pub cloud_fallback: Option<CloudFallbackDescriptor>,
}

#[derive(Debug, Clone)]
struct IdiomEntry {
    shortcode: String,
    pack_id: String,
    glyph: Option<String>,
    priority: u8,
}

/// Three-tier `ADR-005` Hinglish & multilingual semantic emoji matcher with curated Indian
/// creator idioms and custom UHD emoji pack alias support.
#[derive(Debug, Clone)]
pub struct HinglishEmojiMatcher {
    idioms: BTreeMap<String, IdiomEntry>,
    semantic_index: SemanticEmojiMatcher,
    cloud_fallback_opt_in: bool,
}

impl HinglishEmojiMatcher {
    /// Creates a new matcher seeded with curated Indian Hinglish creator idioms and a
    /// Tier-2 `SemanticEmojiMatcher` of dimensionality `embedding_dim`.
    pub fn new(embedding_dim: usize, cloud_fallback_opt_in: bool) -> OfflineAiResult<Self> {
        let semantic_index = SemanticEmojiMatcher::new(embedding_dim)?;
        let mut idioms = BTreeMap::new();
        for &(phrase, shortcode, glyph) in CURATED_HINGLISH_IDIOMS {
            idioms.insert(
                normalize_phrase(phrase),
                IdiomEntry {
                    shortcode: shortcode.to_string(),
                    pack_id: DEFAULT_EMOJI_PACK_ID.to_string(),
                    glyph: Some(glyph.to_string()),
                    priority: 1,
                },
            );
        }
        Ok(Self {
            idioms,
            semantic_index,
            cloud_fallback_opt_in,
        })
    }

    /// Registers a custom UHD emoji pack alias for a Hinglish or English phrase.
    ///
    /// Custom UHD aliases receive higher priority than built-in idioms so creator packs
    /// can override or extend default mappings.
    pub fn register_custom_uhd_alias(
        &mut self,
        phrase: &str,
        shortcode: &str,
        pack_id: &str,
        glyph: Option<&str>,
    ) -> OfflineAiResult<()> {
        let norm = normalize_phrase(phrase);
        if norm.is_empty() || shortcode.trim().is_empty() || pack_id.trim().is_empty() {
            return Err(OfflineAiError::InvalidArgument(
                "custom UHD alias phrase, shortcode, and pack_id must not be empty".into(),
            ));
        }
        self.idioms.insert(
            norm,
            IdiomEntry {
                shortcode: shortcode.trim().to_string(),
                pack_id: pack_id.trim().to_string(),
                glyph: glyph.map(str::to_string),
                priority: 2,
            },
        );
        Ok(())
    }

    /// Registers a Tier-2 multilingual semantic emoji embedding vector.
    pub fn register_semantic_embedding(
        &mut self,
        entry: EmojiEmbeddingEntry,
    ) -> OfflineAiResult<()> {
        self.semantic_index.register(entry)
    }

    /// Enables or disables `ADR-005` Tier-3 opt-in cloud fallback descriptors.
    pub fn set_cloud_fallback_opt_in(&mut self, enabled: bool) {
        self.cloud_fallback_opt_in = enabled;
    }

    /// Returns `true` when `ADR-005` Tier-3 opt-in cloud fallback is enabled.
    #[must_use]
    pub const fn is_cloud_fallback_opt_in(&self) -> bool {
        self.cloud_fallback_opt_in
    }

    /// Returns the number of registered Tier-1 idiom and custom UHD alias entries.
    #[must_use]
    pub fn idiom_count(&self) -> usize {
        self.idioms.len()
    }

    /// Resolves emojis for a Roman Hinglish or multilingual caption using the `ADR-005`
    /// three-tier cascade:
    /// 1. Tier-1 CLDR / Hinglish idiom & custom UHD alias phrase lookup
    /// 2. Tier-2 cosine-similarity semantic vector fallback (when `query_embedding` is supplied)
    /// 3. Tier-3 opt-in cloud fallback descriptor (only if `cloud_fallback_opt_in == true`)
    pub fn match_caption(
        &self,
        caption: &str,
        query_embedding: Option<&[f32]>,
        min_cosine_score: f32,
        limit: usize,
    ) -> OfflineAiResult<HinglishEmojiResolution> {
        let norm_caption = normalize_phrase(caption);
        if limit == 0 || norm_caption.is_empty() {
            return Ok(HinglishEmojiResolution {
                tier: EmojiMatchTier::NoMatch,
                hits: Vec::new(),
                cloud_fallback: None,
            });
        }

        // Tier 1: Longest/highest-priority word-boundary phrase match.
        let mut tier1_hits: Vec<(u8, usize, HinglishEmojiHit)> = Vec::new();
        for (phrase, entry) in &self.idioms {
            if contains_phrase_boundary(&norm_caption, phrase) {
                tier1_hits.push((
                    entry.priority,
                    phrase.len(),
                    HinglishEmojiHit {
                        shortcode: entry.shortcode.clone(),
                        pack_id: entry.pack_id.clone(),
                        glyph: entry.glyph.clone(),
                        matched_phrase: phrase.clone(),
                        score: 1.0,
                        tier: EmojiMatchTier::Tier1IdiomCldr,
                    },
                ));
            }
        }

        if !tier1_hits.is_empty() {
            tier1_hits.sort_by(|a, b| {
                b.0.cmp(&a.0)
                    .then_with(|| b.1.cmp(&a.1))
                    .then_with(|| a.2.shortcode.cmp(&b.2.shortcode))
            });
            let mut deduped = Vec::with_capacity(limit.min(tier1_hits.len()));
            for (_, _, hit) in tier1_hits {
                if !deduped.iter().any(|h: &HinglishEmojiHit| {
                    h.shortcode == hit.shortcode && h.pack_id == hit.pack_id
                }) {
                    deduped.push(hit);
                    if deduped.len() == limit {
                        break;
                    }
                }
            }
            return Ok(HinglishEmojiResolution {
                tier: EmojiMatchTier::Tier1IdiomCldr,
                hits: deduped,
                cloud_fallback: None,
            });
        }

        // Tier 2: Offline cosine-similarity semantic vector fallback.
        if let Some(vec) = query_embedding {
            let semantic_hits = self.semantic_index.query(vec, min_cosine_score, limit)?;
            if !semantic_hits.is_empty() {
                let hits = semantic_hits
                    .into_iter()
                    .map(|m| HinglishEmojiHit {
                        shortcode: m.shortcode,
                        pack_id: m.pack_id,
                        glyph: None,
                        matched_phrase: "semantic_vector".to_string(),
                        score: m.cosine_similarity,
                        tier: EmojiMatchTier::Tier2SemanticVector,
                    })
                    .collect();
                return Ok(HinglishEmojiResolution {
                    tier: EmojiMatchTier::Tier2SemanticVector,
                    hits,
                    cloud_fallback: None,
                });
            }
        }

        // Tier 3: Opt-in cloud fallback descriptor.
        if self.cloud_fallback_opt_in {
            return Ok(HinglishEmojiResolution {
                tier: EmojiMatchTier::Tier3CloudFallbackOptIn,
                hits: Vec::new(),
                cloud_fallback: Some(CloudFallbackDescriptor {
                    capability: "adr005.tier3.semantic_emoji_cloud".to_string(),
                    query_text: norm_caption,
                    requires_explicit_user_consent: true,
                }),
            });
        }

        Ok(HinglishEmojiResolution {
            tier: EmojiMatchTier::NoMatch,
            hits: Vec::new(),
            cloud_fallback: None,
        })
    }
}

/// Curated Indian Roman Hinglish creator idioms for Tier-1 zero-RAM lookup.
const CURATED_HINGLISH_IDIOMS: &[(&str, &str, &str)] = &[
    ("ekdum mast", "fire", "🔥"),
    ("paisa vasool", "money_bag", "💰"),
    ("dhamaka", "boom", "💥"),
    ("subscribe karo", "bell", "🔔"),
    ("bhai", "folded_hands", "🙏"),
    ("shuru karte hain", "clapper", "🎬"),
    ("kamaal", "star_struck", "🤩"),
    ("jhakaas", "sunglasses", "😎"),
    ("bawaal", "100", "💯"),
    ("namaste", "folded_hands", "🙏"),
    ("like karo", "thumbs_up", "👍"),
    ("share karo", "rocket", "🚀"),
    ("comment karo", "speech_balloon", "💬"),
    ("khatarnak", "skull", "💀"),
    ("mazaa aa gaya", "partying_face", "🥳"),
    ("tension mat lo", "relieved", "😌"),
];

fn normalize_phrase(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut prev_space = true;
    for ch in input.chars() {
        if ch.is_alphanumeric() {
            for lower in ch.to_lowercase() {
                out.push(lower);
            }
            prev_space = false;
        } else if !prev_space {
            out.push(' ');
            prev_space = true;
        }
    }
    if out.ends_with(' ') {
        out.pop();
    }
    out
}

fn contains_phrase_boundary(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() || needle.len() > haystack.len() {
        return false;
    }
    let bytes = haystack.as_bytes();
    let mut start = 0;
    while let Some(pos) = haystack[start..].find(needle) {
        let abs = start + pos;
        let end = abs + needle.len();
        let left_ok = abs == 0 || bytes[abs - 1] == b' ';
        let right_ok = end == bytes.len() || bytes[end] == b' ';
        if left_ok && right_ok {
            return true;
        }
        start = abs + 1;
    }
    false
}
