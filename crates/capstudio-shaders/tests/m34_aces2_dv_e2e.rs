// SPDX-License-Identifier: Apache-2.0

use capstudio_shaders::{
    Aces2OutputConfig, DolbyVisionTrimMetadata, apply_aces2_output_rgba8,
    validate_aces2_output_wgsl, validate_dolby_vision_trim,
};

#[test]
fn aces2_wgsl_validates_in_naga_and_cpu_oracle_has_zero_lsb_bypass() {
    validate_aces2_output_wgsl().expect("naga validates aces2_output.wgsl");

    let input = vec![200_u8, 120, 40, 255, 15, 240, 180, 128];
    let bypass_cfg = Aces2OutputConfig {
        bypass: true,
        ..Aces2OutputConfig::default()
    };
    let bypassed = apply_aces2_output_rgba8(&input, &bypass_cfg).expect("bypass");
    assert_eq!(bypassed, input);

    let active_cfg = Aces2OutputConfig {
        exposure_scale: 1.5,
        peak_nits: 1000.0,
        chroma_preserve: 0.65,
        bypass: false,
    };
    let mapped = apply_aces2_output_rgba8(&input, &active_cfg).expect("mapped");
    assert_eq!(mapped.len(), input.len());
    assert_eq!(mapped[3], 255);
    assert_eq!(mapped[7], 128);
}

#[test]
fn dolby_vision_trim_validator_enforces_l0_l1_l2_l5_l6_and_xxe_guards() {
    let valid_meta = DolbyVisionTrimMetadata {
        l0_target_display_id: 1,
        l1_min_pq: 0.01,
        l1_mid_pq: 0.35,
        l1_max_pq: 0.72,
        shot_duration_ms: 2_500,
        l2_l8_lift: 0.0,
        l5_margins_px: [132, 132, 0, 0],
        l6_max_cll_nits: 1_000,
        l6_max_fall_nits: 240,
    };
    let ok = validate_dolby_vision_trim(&valid_meta, Some("<DolbyVisionGlobalData/>"));
    assert!(ok.valid);

    let bad_meta = DolbyVisionTrimMetadata {
        l0_target_display_id: 999,
        l1_min_pq: 0.0,
        l1_mid_pq: 0.0,
        l1_max_pq: 0.0,
        shot_duration_ms: 1_500,
        l2_l8_lift: 0.05,
        l5_margins_px: [100, 100, 50, 50],
        l6_max_cll_nits: 200,
        l6_max_fall_nits: 400,
    };
    let bad = validate_dolby_vision_trim(&bad_meta, Some("<!DOCTYPE foo><DolbyVision/>"));
    assert!(!bad.valid);
    assert!(bad.issues.len() >= 5);
}
