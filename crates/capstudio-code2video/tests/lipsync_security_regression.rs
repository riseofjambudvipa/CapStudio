// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_code2video::lipsync_viseme::{
    MAX_GRAPHEME_INPUT_BYTES, build_lipsync_timeline, sample_lipsync_at, text_to_grapheme_cues,
};

#[test]
fn multibyte_utf8_phrase_does_not_panic_and_extracts_ascii_cues() {
    let cues = text_to_grapheme_cues("éa café 你好 shoo", 1_200);
    assert!(!cues.is_empty());
    let timeline = build_lipsync_timeline(&cues, 40).expect("valid timeline");
    let sample = sample_lipsync_at(&timeline, 400);
    assert!(sample.jaw_open_0_to_1.is_finite());
}

#[test]
fn pure_multibyte_utf8_phrase_returns_empty_without_panic() {
    let cues = text_to_grapheme_cues("ééé 你好世界 🚀", 1_000);
    assert!(cues.is_empty());
}

#[test]
fn oversized_phrase_is_bounded_without_unbounded_allocation() {
    let huge = "a".repeat(MAX_GRAPHEME_INPUT_BYTES * 4);
    let cues = text_to_grapheme_cues(&huge, 5_000);
    assert!(cues.len() <= MAX_GRAPHEME_INPUT_BYTES);
    assert!(!cues.is_empty());
}
