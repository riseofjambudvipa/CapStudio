// SPDX-License-Identifier: Apache-2.0

//! System & bundled font catalog (`fontique`) with Devanagari, RTL, and COLR v1 fallback planning.

use fontique::{Collection, CollectionOptions};
use serde::{Deserialize, Serialize};

use crate::error::{TextError, TextResult};

/// Visual writing direction for text layout and caption rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextDirection {
    /// Left-to-right scripts (Latin, Devanagari, CJK).
    Ltr,
    /// Right-to-left scripts (Arabic, Hebrew).
    Rtl,
}

/// Color font table capability supported by a font face.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColorFontSupport {
    /// Monochrome outline font only.
    Monochrome,
    /// Vector multi-layer color glyphs (`COLR` v1 / `CPAL`).
    ColrV1,
    /// Embedded bitmap color glyphs (`CBDT`/`CBLC` or `sbix`).
    BitmapColor,
}

/// Primary Unicode script bucket detected in a caption or title run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScriptProfile {
    /// Basic and extended Latin.
    Latin,
    /// Devanagari (`U+0900..=U+097F`, e.g., Hindi, Marathi, Sanskrit).
    Devanagari,
    /// Arabic (`U+0600..=U+06FF`, RTL).
    Arabic,
    /// Hebrew (`U+0590..=U+05FF`, RTL).
    Hebrew,
    /// CJK Unified Ideographs / Kana / Hangul.
    Cjk,
    /// Pictographic Emoji clusters.
    Emoji,
}

/// Shaping and fallback contract consumed by Parley / Skia / Vello text renderers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextRunContract {
    /// Primary detected Unicode script.
    pub script: ScriptProfile,
    /// Resolved writing direction (`Ltr` or `Rtl`).
    pub direction: TextDirection,
    /// Ordered list of font family names to try during shaping.
    pub fallback_families: Vec<String>,
    /// Preferred color glyph table for emoji or decorative glyphs.
    pub color_font_preference: ColorFontSupport,
    /// Whether complex OpenType shaping (GSUB/GPOS ligatures, matras, bidi) is required.
    pub requires_complex_shaping: bool,
}

/// Detects the dominant [`ScriptProfile`] and [`TextDirection`] for `text`.
#[must_use]
pub fn detect_script_and_direction(text: &str) -> (ScriptProfile, TextDirection) {
    let mut has_devanagari = false;
    let mut has_arabic = false;
    let mut has_hebrew = false;
    let mut has_cjk = false;
    let mut has_emoji = false;

    for ch in text.chars() {
        let cp = ch as u32;
        if (0x0900..=0x097F).contains(&cp) {
            has_devanagari = true;
        } else if (0x0600..=0x06FF).contains(&cp) || (0x0750..=0x077F).contains(&cp) {
            has_arabic = true;
        } else if (0x0590..=0x05FF).contains(&cp) {
            has_hebrew = true;
        } else if (0x4E00..=0x9FFF).contains(&cp)
            || (0x3040..=0x30FF).contains(&cp)
            || (0xAC00..=0xD7AF).contains(&cp)
        {
            has_cjk = true;
        } else if (0x1F300..=0x1FAFF).contains(&cp) || (0x2600..=0x27BF).contains(&cp) {
            has_emoji = true;
        }
    }

    if has_arabic {
        (ScriptProfile::Arabic, TextDirection::Rtl)
    } else if has_hebrew {
        (ScriptProfile::Hebrew, TextDirection::Rtl)
    } else if has_devanagari {
        (ScriptProfile::Devanagari, TextDirection::Ltr)
    } else if has_cjk {
        (ScriptProfile::Cjk, TextDirection::Ltr)
    } else if has_emoji {
        (ScriptProfile::Emoji, TextDirection::Ltr)
    } else {
        (ScriptProfile::Latin, TextDirection::Ltr)
    }
}

/// Cross-platform font catalog backed by `fontique::Collection`.
pub struct FontCatalog {
    collection: Collection,
    registered_families: Vec<String>,
}

impl Default for FontCatalog {
    fn default() -> Self {
        Self::new_isolated()
    }
}

impl FontCatalog {
    /// Creates a deterministic, pure-Rust font catalog with zero host OS filesystem side effects.
    #[must_use]
    pub fn new_isolated() -> Self {
        let collection = Collection::new(CollectionOptions {
            shared: false,
            system_fonts: false,
        });
        Self {
            collection,
            registered_families: Vec::new(),
        }
    }

    /// Registers an in-memory OpenType/TrueType font binary into the `fontique` collection.
    pub fn register_font_bytes(&mut self, data: Vec<u8>) -> TextResult<usize> {
        if data.len() < 12 {
            return Err(TextError::InvalidArgument(
                "font binary must be at least 12 bytes".to_string(),
            ));
        }
        let registered = self.collection.register_fonts(data.into(), None);
        for (family_id, _) in &registered {
            if let Some(name) = self.collection.family_name(*family_id)
                && !self.registered_families.iter().any(|f| f == name)
            {
                self.registered_families.push(name.to_string());
            }
        }
        Ok(registered.len())
    }

    /// Returns the number of registered font families in the catalog.
    #[must_use]
    pub fn registered_family_count(&self) -> usize {
        self.registered_families.len()
    }

    /// Builds a deterministic [`TextRunContract`] with script-aware Devanagari/RTL/COLR v1 fallbacks.
    pub fn plan_text_run(
        &self,
        text: &str,
        preferred_family: Option<&str>,
    ) -> TextResult<TextRunContract> {
        if text.is_empty() {
            return Err(TextError::InvalidArgument(
                "text run must not be empty".to_string(),
            ));
        }

        let (script, direction) = detect_script_and_direction(text);
        let mut fallback_families = Vec::new();

        if let Some(pref) = preferred_family {
            let trimmed = pref.trim();
            if !trimmed.is_empty() {
                fallback_families.push(trimmed.to_string());
            }
        }

        for reg in &self.registered_families {
            if !fallback_families.iter().any(|f| f == reg) {
                fallback_families.push(reg.clone());
            }
        }

        let script_defaults: &[&str] = match script {
            ScriptProfile::Devanagari => &["Noto Sans Devanagari", "Kohinoor Devanagari", "Noto Color Emoji"],
            ScriptProfile::Arabic => &["Noto Naskh Arabic", "Noto Sans Arabic", "Noto Color Emoji"],
            ScriptProfile::Hebrew => &["Noto Sans Hebrew", "Noto Color Emoji"],
            ScriptProfile::Cjk => &["Noto Sans CJK SC", "Noto Sans CJK JP", "Noto Color Emoji"],
            ScriptProfile::Emoji => &["Noto Color Emoji", "Twemoji COLR", "Noto Sans"],
            ScriptProfile::Latin => &["Inter", "Noto Sans", "Noto Color Emoji"],
        };

        for &family in script_defaults {
            if !fallback_families.iter().any(|f| f == family) {
                fallback_families.push(family.to_string());
            }
        }

        let requires_complex_shaping = matches!(
            script,
            ScriptProfile::Devanagari | ScriptProfile::Arabic | ScriptProfile::Hebrew | ScriptProfile::Emoji
        );

        Ok(TextRunContract {
            script,
            direction,
            fallback_families,
            color_font_preference: ColorFontSupport::ColrV1,
            requires_complex_shaping,
        })
    }
}
