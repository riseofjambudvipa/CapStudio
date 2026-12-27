// SPDX-License-Identifier: Apache-2.0

//! CapStudio text, vector stroke-draw, sparse-strip caption rasterizer, and offline emoji indexing crate:
//! - `fontique`-backed cross-platform font catalog with Devanagari, RTL, and COLR v1 fallback planning
//! - `kurbo` exact arclength SVG `trim_path` stroke-draw animation
//! - Pure-Rust compute-free Vello Sparse-Strip vector tile rasterizer (`vello_captions`)
//! - 153-language offline Unicode CLDR + custom Ultra-HD Emoji Pack index (`ADR-005`)

#![deny(clippy::all)]
#![deny(missing_docs)]

/// Clean-room dotLottie v2.0 archive, FSM, and Oklab vector rig (`M38.2`).
pub mod dotlottie_rig;
pub mod emoji_index;
pub mod error;
pub mod fonts;
pub mod svg_trim;
pub mod vello_captions;

pub use dotlottie_rig::{
    DotLottieFsm, DotLottieManifest, DotLottieRigSummary, LottieFsmEvent, LottieFsmTransition,
    LottieLayerNode, MAX_LOTTIE_ARCHIVE_BYTES, MAX_LOTTIE_ENTRIES, MAX_PRECOMP_DEPTH, OklabColor,
    hex_to_oklab, inspect_dotlottie_v2_rig, oklab_to_hex, parse_dotlottie_v2_zip,
    trim_lottie_svg_path, validate_lottie_archive_entry_path, validate_precomp_hierarchy,
};
pub use emoji_index::{EmojiAssetFormat, EmojiEntry, EmojiPackIndex};
pub use error::{TextError, TextResult};
pub use fonts::{
    ColorFontSupport, FontCatalog, ScriptProfile, TextDirection, TextRunContract,
    detect_script_and_direction,
};
pub use svg_trim::{TrimPathSpec, TrimmedStrokeResult, trim_svg_path};
pub use vello_captions::{
    CaptionGlyphStrip, CaptionPillStyle, CaptionWordSpan, EmojiBitmapStrip,
    MAX_CAPTION_CANVAS_DIM, SPARSE_STRIP_HEIGHT, SparseStripRasterizer, VelloParityTarget,
};

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    #[test]
    fn kurbo_trim_svg_path_slices_exact_arclength_on_lines_and_beziers() {
        // Horizontal line of length 100 followed by vertical line of length 100 (total = 200).
        let d = "M 0 0 L 100 0 L 100 100";
        let half = trim_svg_path(
            d,
            TrimPathSpec {
                start_fraction: 0.0,
                end_fraction: 0.5,
                accuracy: 1e-4,
            },
        )
        .expect("trim first half");

        assert!((half.total_arclength - 200.0).abs() < 1e-3);
        assert!((half.trimmed_arclength - 100.0).abs() < 1e-2);
        assert_eq!(half.segment_count, 1);
        assert!(!half.svg_path_data.is_empty());

        // Cubic Bézier curve trimmed to middle 50% (0.25..0.75).
        let cubic = "M 0 0 C 30 80 70 80 100 0";
        let mid = trim_svg_path(
            cubic,
            TrimPathSpec {
                start_fraction: 0.25,
                end_fraction: 0.75,
                accuracy: 1e-4,
            },
        )
        .expect("trim cubic middle");

        assert!(mid.total_arclength > 100.0);
        assert!((mid.trimmed_arclength - mid.total_arclength * 0.5).abs() < 0.2);
        assert!(mid.svg_path_data.starts_with('M'));
    }

    #[test]
    fn font_catalog_plans_devanagari_rtl_and_colr_v1_fallbacks() {
        let catalog = FontCatalog::new_isolated();

        let hindi = catalog
            .plan_text_run("नमस्ते CapStudio", Some("Poppins"))
            .expect("plan Devanagari");
        assert_eq!(hindi.script, ScriptProfile::Devanagari);
        assert_eq!(hindi.direction, TextDirection::Ltr);
        assert!(hindi.requires_complex_shaping);
        assert_eq!(hindi.color_font_preference, ColorFontSupport::ColrV1);
        assert!(hindi.fallback_families.iter().any(|f| f == "Noto Sans Devanagari"));

        let arabic = catalog
            .plan_text_run("مرحبا بالعالم", None)
            .expect("plan Arabic RTL");
        assert_eq!(arabic.script, ScriptProfile::Arabic);
        assert_eq!(arabic.direction, TextDirection::Rtl);
        assert!(arabic.requires_complex_shaping);
    }

    #[test]
    fn offline_cldr_emoji_index_searches_hindi_and_english_and_blocks_zip_slip() {
        let mut index = EmojiPackIndex::new();
        let mut kw = BTreeMap::new();
        kw.insert("en".to_string(), vec!["fire".to_string(), "flame".to_string()]);
        kw.insert("hi".to_string(), vec!["आग".to_string(), "ज्वाला".to_string()]);

        index
            .register_entry(EmojiEntry {
                codepoint: "1f525".to_string(),
                shortcode: "fire".to_string(),
                pack_id: "google_noto_animated".to_string(),
                asset_rel_path: "animated/1f525.webp".to_string(),
                animated: true,
                format: EmojiAssetFormat::Webp,
                keywords_by_locale: kw,
            })
            .expect("register fire emoji");

        let hi_hits = index.search("आग", "hi", 5).expect("search Hindi");
        assert_eq!(hi_hits.len(), 1);
        assert_eq!(hi_hits[0].shortcode, "fire");

        let en_hits = index.search("fla", "en", 5).expect("search English prefix");
        assert_eq!(en_hits.len(), 1);

        // Path traversal must be rejected (ADR-005 Zip-Slip defense).
        let bad = index.register_entry(EmojiEntry {
            codepoint: "1f4a3".to_string(),
            shortcode: "bomb".to_string(),
            pack_id: "untrusted".to_string(),
            asset_rel_path: "../../etc/passwd".to_string(),
            animated: false,
            format: EmojiAssetFormat::Png,
            keywords_by_locale: BTreeMap::new(),
        });
        assert!(matches!(bad, Err(TextError::InvalidArgument(_))));
    }

    #[test]
    fn invalid_svg_and_trim_ranges_are_rejected() {
        assert!(matches!(
            trim_svg_path(
                "M 0 0 L 10 10",
                TrimPathSpec {
                    start_fraction: 0.8,
                    end_fraction: 0.2,
                    accuracy: 1e-3,
                }
            ),
            Err(TextError::InvalidTrimRange(_))
        ));

        assert!(matches!(
            trim_svg_path(
                "NOT_A_PATH $$$",
                TrimPathSpec {
                    start_fraction: 0.0,
                    end_fraction: 1.0,
                    accuracy: 1e-3,
                }
            ),
            Err(TextError::InvalidSvgPath(_))
        ));
    }
}
