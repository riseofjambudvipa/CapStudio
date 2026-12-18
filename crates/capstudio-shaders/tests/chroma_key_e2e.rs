// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for Broadcast Chroma Key + Luma-Preserving Despill +
//! Background Light-Wrap WGSL validation and CPU parity oracle.

use capstudio_shaders::{
    CHROMA_KEY_WGSL, ChromaKeyUniforms, ShaderError, apply_chroma_key_rgba8,
    validate_chroma_key_wgsl,
};

#[test]
fn chroma_key_wgsl_parses_and_validates_cleanly_in_naga() {
    validate_chroma_key_wgsl().expect("CHROMA_KEY_WGSL must validate cleanly in naga");
    assert!(CHROMA_KEY_WGSL.contains("fn rgb_to_cbcr"));
    assert!(CHROMA_KEY_WGSL.contains("fn bt709_luma"));
    assert!(CHROMA_KEY_WGSL.contains("fn despill_preserve_luma"));
    assert!(CHROMA_KEY_WGSL.contains("edge_gamma"));
}

#[test]
fn pure_green_screen_keys_to_background_and_foreground_remains_opaque() {
    // 3x1 strip:
    // pixel 0: pure green screen [0, 255, 0, 255]
    // pixel 1: pure red foreground [220, 35, 35, 255]
    // pixel 2: natural skin tone [215, 165, 135, 255]
    let fg: Vec<u8> = vec![
        0, 255, 0, 255,
        220, 35, 35, 255,
        215, 165, 135, 255,
    ];
    let bg: Vec<u8> = vec![
        25, 60, 190, 255,
        10, 20, 30, 255,
        10, 20, 30, 255,
    ];
    let uniforms = ChromaKeyUniforms::green_screen_default();
    let out = apply_chroma_key_rgba8(&fg, &bg, 3, 1, &uniforms).expect("key 3x1 green screen");

    // Pure green keys cleanly to background
    assert_eq!(&out[0..4], &[25, 60, 190, 255]);
    // Pure red and skin tone remain opaque and unchanged
    assert_eq!(&out[4..8], &[220, 35, 35, 255]);
    assert_eq!(&out[8..12], &[215, 165, 135, 255]);

    // Transparent background verifies alpha -> 0 on green screen and alpha -> 255 on foreground
    let transparent_bg = vec![0_u8; 12];
    let out_alpha = apply_chroma_key_rgba8(&fg, &transparent_bg, 3, 1, &uniforms)
        .expect("key over transparent bg");
    assert_eq!(out_alpha[3], 0, "pure green pixel must yield alpha 0");
    assert_eq!(out_alpha[7], 255, "pure red pixel must remain opaque");
    assert_eq!(out_alpha[11], 255, "skin-tone pixel must remain opaque");
}

#[test]
fn blue_screen_default_keys_blue_and_preserves_skin_tone() {
    let fg: Vec<u8> = vec![
        0, 0, 255, 255,
        215, 165, 135, 255,
    ];
    let bg: Vec<u8> = vec![
        180, 90, 40, 255,
        0, 0, 0, 0,
    ];
    let uniforms = ChromaKeyUniforms::blue_screen_default();
    let out = apply_chroma_key_rgba8(&fg, &bg, 2, 1, &uniforms).expect("key blue screen");

    assert_eq!(&out[0..4], &[180, 90, 40, 255]);
    assert_eq!(&out[4..8], &[215, 165, 135, 255]);
}

#[test]
fn despill_neutralizes_green_spill_while_preserving_luma() {
    // Foreground pixel with heavy green spill but outside the key matte (opaque edge/hair)
    let fg: Vec<u8> = vec![80, 175, 80, 255];
    let bg: Vec<u8> = vec![0, 0, 0, 255];

    let no_despill = ChromaKeyUniforms {
        similarity: 0.15,
        smoothness: 0.05,
        despill_strength: 0.0,
        light_wrap_strength: 0.0,
        ..ChromaKeyUniforms::green_screen_default()
    };
    let with_despill = ChromaKeyUniforms {
        despill_strength: 1.0,
        ..no_despill
    };

    let out_raw = apply_chroma_key_rgba8(&fg, &bg, 1, 1, &no_despill).expect("no despill");
    let out_clean = apply_chroma_key_rgba8(&fg, &bg, 1, 1, &with_despill).expect("with despill");

    let raw_green_excess = i16::from(out_raw[1]) - (i16::from(out_raw[0]) + i16::from(out_raw[2])) / 2;
    let clean_green_excess =
        i16::from(out_clean[1]) - (i16::from(out_clean[0]) + i16::from(out_clean[2])) / 2;

    assert!(
        raw_green_excess > 60,
        "expected strong green spill without despill, got {raw_green_excess}"
    );
    assert!(
        clean_green_excess.abs() <= 2,
        "expected neutralized green spill with despill=1.0, got {clean_green_excess}"
    );

    // Verify BT.709 luma is preserved within quantization tolerance
    let luma = |px: &[u8]| -> f32 {
        0.2126 * f32::from(px[0]) + 0.7152 * f32::from(px[1]) + 0.0722 * f32::from(px[2])
    };
    assert!(
        (luma(&out_raw) - luma(&out_clean)).abs() < 2.0,
        "luma drifted during despill: raw={} clean={}",
        luma(&out_raw),
        luma(&out_clean)
    );
}

#[test]
fn light_wrap_blends_background_tint_onto_semi_transparent_edge() {
    // Pixel with CbCr distance ~0.335 from pure green -> falls inside [0.25, 0.35] feather band
    let fg: Vec<u8> = vec![70, 165, 70, 255];
    // Warm bright orange/red background
    let bg: Vec<u8> = vec![250, 90, 20, 255];

    let no_wrap = ChromaKeyUniforms {
        despill_strength: 1.0,
        light_wrap_strength: 0.0,
        ..ChromaKeyUniforms::green_screen_default()
    };
    let with_wrap = ChromaKeyUniforms {
        light_wrap_strength: 1.0,
        ..no_wrap
    };

    let out_no_wrap = apply_chroma_key_rgba8(&fg, &bg, 1, 1, &no_wrap).expect("no light-wrap");
    let out_wrap = apply_chroma_key_rgba8(&fg, &bg, 1, 1, &with_wrap).expect("with light-wrap");

    // Warm background has R=250 >> B=20, so light-wrap must push R up and B down on the edge
    assert!(
        out_wrap[0] > out_no_wrap[0],
        "expected light-wrap to increase red channel: wrap={} no_wrap={}",
        out_wrap[0],
        out_no_wrap[0]
    );
    assert!(
        out_wrap[2] < out_no_wrap[2],
        "expected light-wrap to decrease blue channel: wrap={} no_wrap={}",
        out_wrap[2],
        out_no_wrap[2]
    );
}

#[test]
fn negative_validation_rejects_bad_dimensions_buffers_and_uniforms() {
    let valid = ChromaKeyUniforms::green_screen_default();
    let px = [0_u8; 4];

    // Zero dimensions
    assert!(matches!(
        apply_chroma_key_rgba8(&px, &px, 0, 1, &valid),
        Err(ShaderError::InvalidBuffer { .. })
    ));
    assert!(matches!(
        apply_chroma_key_rgba8(&px, &px, 1, 0, &valid),
        Err(ShaderError::InvalidBuffer { .. })
    ));

    // Mismatched buffer lengths
    assert!(matches!(
        apply_chroma_key_rgba8(&[0_u8; 3], &px, 1, 1, &valid),
        Err(ShaderError::InvalidBuffer { .. })
    ));
    assert!(matches!(
        apply_chroma_key_rgba8(&px, &[0_u8; 8], 1, 1, &valid),
        Err(ShaderError::InvalidBuffer { .. })
    ));

    // Out-of-range and NaN uniforms
    let invalid_cases: [(&'static str, ChromaKeyUniforms); 10] = [
        (
            "key_rgb",
            ChromaKeyUniforms {
                key_rgb: [f32::NAN, 1.0, 0.0],
                ..valid
            },
        ),
        (
            "key_rgb",
            ChromaKeyUniforms {
                key_rgb: [-0.1, 1.0, 0.0],
                ..valid
            },
        ),
        (
            "similarity",
            ChromaKeyUniforms {
                similarity: 0.005,
                ..valid
            },
        ),
        (
            "similarity",
            ChromaKeyUniforms {
                similarity: f32::INFINITY,
                ..valid
            },
        ),
        (
            "smoothness",
            ChromaKeyUniforms {
                smoothness: 0.0,
                ..valid
            },
        ),
        (
            "smoothness",
            ChromaKeyUniforms {
                smoothness: 0.6,
                ..valid
            },
        ),
        (
            "despill_strength",
            ChromaKeyUniforms {
                despill_strength: 1.2,
                ..valid
            },
        ),
        (
            "light_wrap_strength",
            ChromaKeyUniforms {
                light_wrap_strength: -0.05,
                ..valid
            },
        ),
        (
            "edge_gamma",
            ChromaKeyUniforms {
                edge_gamma: 0.1,
                ..valid
            },
        ),
        (
            "edge_gamma",
            ChromaKeyUniforms {
                edge_gamma: f32::NAN,
                ..valid
            },
        ),
    ];

    for (expected_field, bad_uniforms) in invalid_cases {
        let err = apply_chroma_key_rgba8(&px, &px, 1, 1, &bad_uniforms)
            .expect_err("invalid uniform must fail closed");
        assert!(
            matches!(err, ShaderError::InvalidUniform { field, .. } if field == expected_field),
            "expected InvalidUniform for `{expected_field}`, got {err:?}"
        );
    }
}
