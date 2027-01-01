// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_audio::sroll_foley::{SRollFoleyConfig, render_sroll_foley_mono};

#[test]
fn sroll_foley_allows_normal_render_and_blocks_combined_oom() {
    let small = SRollFoleyConfig { sample_rate_hz: 48_000, duration_ms: 500, ..Default::default() };
    let rep = render_sroll_foley_mono(&[], &small).expect("500ms 48kHz render should succeed");
    assert_eq!(rep.samples.len(), 24_000);

    let huge = SRollFoleyConfig { sample_rate_hz: 192_000, duration_ms: 600_000, ..Default::default() };
    assert!(render_sroll_foley_mono(&[], &huge).is_err(), "115.2M sample render must fail closed");
}
