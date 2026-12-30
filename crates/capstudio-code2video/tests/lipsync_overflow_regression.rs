// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_code2video::lipsync_viseme::text_to_grapheme_cues;

#[test]
fn grapheme_fallback_handles_extreme_u64_duration_without_overflow() {
    let cues = text_to_grapheme_cues("hello world", u64::MAX);
    assert!(!cues.is_empty());
    let normal = text_to_grapheme_cues("hello", 1000);
    assert!(!normal.is_empty());
}
