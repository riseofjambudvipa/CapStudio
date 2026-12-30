// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_text::emoji_index::{EmojiAssetFormat, EmojiEntry, EmojiPackIndex};
use capstudio_text::vello_captions::{
    CaptionPillStyle, CaptionWordSpan, SparseStripRasterizer, VelloParityTarget,
};

#[test]
fn emoji_index_rejects_whitespace_nul_and_traversal_paths() {
    let good = EmojiEntry {
        codepoint: "1f525".to_owned(),
        shortcode: "fire".to_owned(),
        pack_id: "default".to_owned(),
        asset_rel_path: "icons/fire.png".to_owned(),
        animated: false,
        format: EmojiAssetFormat::Png,
        keywords_by_locale: std::collections::BTreeMap::new(),
    };
    let mut index = EmojiPackIndex::new();
    assert!(index.register_entry(good.clone()).is_ok());

    for bad_path in [" /etc/passwd", "icons/a\0.png", "icons/../secret.png", "icons\\a.png"] {
        let mut bad = good.clone();
        bad.asset_rel_path = bad_path.to_owned();
        assert!(
            index.register_entry(bad).is_err(),
            "unsafe path `{bad_path}` must be rejected"
        );
    }
}

#[test]
fn caption_rasterizer_caps_word_count_and_accepts_normal_caption() {
    let raster = SparseStripRasterizer::new(640, 360).expect("rasterizer");
    let ok_words = vec![CaptionWordSpan {
        text: "Hello".to_owned(),
        is_active: true,
        x: 20.0,
        y: 40.0,
        width: 80.0,
        height: 28.0,
    }];
    let ok = raster.rasterize_caption(
        &ok_words,
        &CaptionPillStyle::default(),
        &[],
        None,
        VelloParityTarget::CpuU8,
    );
    assert!(ok.is_ok(), "normal caption strip should succeed");

    let too_many: Vec<CaptionWordSpan> = (0..260)
        .map(|i| CaptionWordSpan {
            text: "w".to_owned(),
            is_active: false,
            x: 10.0 + (i % 20) as f64 * 10.0,
            y: 10.0 + (i / 20) as f64 * 10.0,
            width: 8.0,
            height: 8.0,
        })
        .collect();
    let err = raster.rasterize_caption(
        &too_many,
        &CaptionPillStyle::default(),
        &[],
        None,
        VelloParityTarget::CpuU8,
    );
    assert!(err.is_err(), "> 256 words must be rejected");
}
