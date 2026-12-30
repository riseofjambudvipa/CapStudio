// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_shaders::{
    Aces2OutputConfig, DolbyVisionTrimMetadata, FilmHalationOpticsConfig, TetrahedralLut3D,
    apply_aces2_output_rgba8, apply_film_halation_optics_rgba8, validate_dolby_vision_trim,
};

#[test]
fn tetrahedral_lut_rejects_excess_cube_entries_early() {
    let mut cube = String::from("LUT_3D_SIZE 2\n");
    for _ in 0..12 {
        cube.push_str("0.5 0.5 0.5\n");
    }
    assert!(TetrahedralLut3D::parse_cube_strict(&cube).is_err());

    let valid = "LUT_3D_SIZE 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n";
    assert!(TetrahedralLut3D::parse_cube_strict(valid).is_ok());
}

#[test]
fn film_halation_rejects_oversized_dimensions() {
    let cfg = FilmHalationOpticsConfig::default();
    assert!(apply_film_halation_optics_rgba8(&[], 8193, 1, &cfg).is_err());
    let px = vec![128_u8; 4 * 4 * 4];
    assert!(apply_film_halation_optics_rgba8(&px, 4, 4, &cfg).is_ok());
}

#[test]
fn aces2_and_dv_trim_reject_nan_and_extreme_exposure() {
    let rgba = [120_u8, 150, 200, 255];
    let bad_chroma = Aces2OutputConfig {
        chroma_preserve: f32::NAN,
        ..Aces2OutputConfig::default()
    };
    assert!(apply_aces2_output_rgba8(&rgba, &bad_chroma).is_err());

    let bad_exp = Aces2OutputConfig {
        exposure_scale: f32::MAX,
        ..Aces2OutputConfig::default()
    };
    assert!(apply_aces2_output_rgba8(&rgba, &bad_exp).is_err());

    let bad_dv = DolbyVisionTrimMetadata {
        l0_target_display_id: 1,
        l1_min_pq: 0.0,
        l1_mid_pq: 0.4,
        l1_max_pq: 0.8,
        shot_duration_ms: 500,
        l2_l8_lift: f32::NAN,
        l5_margins_px: [0, 0, 0, 0],
        l6_max_cll_nits: 1000,
        l6_max_fall_nits: 400,
    };
    assert!(!validate_dolby_vision_trim(&bad_dv, None).valid);

    assert!(apply_aces2_output_rgba8(&rgba, &Aces2OutputConfig::default()).is_ok());
}
