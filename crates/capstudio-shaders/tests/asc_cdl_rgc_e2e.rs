// SPDX-License-Identifier: Apache-2.0

use capstudio_shaders::{
    ASC_CDL_RGC_WGSL, AcesRgcParams, AscCdlParams, AscCdlRgcConfig, MAX_ASC_CDL_RGC_DIM,
    RgcDirection, ShaderError, apply_aces_rgc_rgb_f32, apply_asc_cdl_rgb_f32,
    apply_asc_cdl_rgc_rgba8, validate_asc_cdl_rgc_wgsl,
};

#[test]
fn asc_cdl_rgc_wgsl_validates_in_naga() {
    assert!(!ASC_CDL_RGC_WGSL.is_empty());
    validate_asc_cdl_rgc_wgsl().expect("WGSL should validate cleanly in naga");
}

#[test]
fn asc_cdl_identity_preserves_rgb() {
    let cdl = AscCdlParams::default();
    let samples = [
        [0.0_f32, 0.0, 0.0],
        [0.18, 0.18, 0.18],
        [0.8, 0.3, 0.1],
        [1.0, 1.0, 1.0],
    ];
    for rgb in samples {
        let out = apply_asc_cdl_rgb_f32(rgb, &cdl).expect("identity CDL succeeds");
        for c in 0..3 {
            assert!((out[c] - rgb[c]).abs() < 1e-6);
        }
    }
}

#[test]
fn asc_cdl_sop_and_luma_saturation_match_spec() {
    let cdl = AscCdlParams {
        slope: [1.2, 0.9, 1.1],
        offset: [0.05, -0.02, 0.0],
        power: [1.5, 1.0, 0.8],
        saturation: 0.0,
    };
    let input = [0.5_f32, 0.4, 0.25];
    let out = apply_asc_cdl_rgb_f32(input, &cdl).expect("valid CDL");

    let vr = (0.5_f32 * 1.2 + 0.05).max(0.0).powf(1.5);
    let vg = (0.4_f32 * 0.9 - 0.02).max(0.0).powf(1.0);
    let vb = (0.25_f32 * 1.1).max(0.0).powf(0.8);
    let expected_luma = 0.2126 * vr + 0.7152 * vg + 0.0722 * vb;

    for ch in out {
        assert!((ch - expected_luma).abs() < 1e-6);
    }

    let cdl_sat = AscCdlParams {
        saturation: 1.5,
        ..cdl
    };
    let out_sat = apply_asc_cdl_rgb_f32(input, &cdl_sat).expect("valid CDL sat");
    let expected = [
        expected_luma + 1.5 * (vr - expected_luma),
        expected_luma + 1.5 * (vg - expected_luma),
        expected_luma + 1.5 * (vb - expected_luma),
    ];
    for c in 0..3 {
        assert!((out_sat[c] - expected[c]).abs() < 1e-6);
    }
}

#[test]
fn aces_rgc_compresses_out_of_gamut_and_roundtrips() {
    let fwd = AcesRgcParams::default();
    let inv = AcesRgcParams {
        direction: RgcDirection::Inverse,
        ..fwd
    };

    let out_of_gamut = [
        [-0.12_f32, 0.90, 1.00], // cyan
        [0.05, -0.18, 1.00],     // blue
        [1.00, -0.10, -0.15],    // red
    ];

    for rgb in out_of_gamut {
        let compressed = apply_aces_rgc_rgb_f32(rgb, &fwd).expect("forward RGC");
        let a_in = rgb[0].max(rgb[1]).max(rgb[2]);
        let a_out = compressed[0].max(compressed[1]).max(compressed[2]);
        assert!((a_in - a_out).abs() < 1e-6, "achromatic max preserved");

        let mut moved = false;
        for c in 0..3 {
            if rgb[c] < 0.0 {
                assert!(compressed[c] > rgb[c], "negative channel should compress upward");
                moved = true;
            }
        }
        assert!(moved);

        let restored = apply_aces_rgc_rgb_f32(compressed, &inv).expect("inverse RGC");
        for c in 0..3 {
            assert!(
                (restored[c] - rgb[c]).abs() < 1e-4,
                "round-trip mismatch on channel {c}: orig={} restored={}",
                rgb[c],
                restored[c]
            );
        }
    }

    // Near-black guard returns unchanged
    let tiny = [1e-7_f32, -1e-7, 0.0];
    let tiny_out = apply_aces_rgc_rgb_f32(tiny, &fwd).expect("near-black RGC");
    assert_eq!(tiny_out, tiny);

    // Disabled bypass returns unchanged
    let disabled = AcesRgcParams {
        enabled: false,
        ..fwd
    };
    assert_eq!(
        apply_aces_rgc_rgb_f32(out_of_gamut[0], &disabled).expect("disabled RGC"),
        out_of_gamut[0]
    );
}

#[test]
fn rgba8_batch_processes_pixels_and_reports_metrics() {
    let config = AscCdlRgcConfig {
        cdl: AscCdlParams {
            slope: [1.5, 1.0, 1.0],
            offset: [0.0, 0.0, 0.0],
            power: [1.0, 1.0, 1.0],
            saturation: 1.0,
        },
        rgc: AcesRgcParams::default(),
    };
    // 2x1: pixel 0 is saturated red (triggers RGC + highlight > 1.0), pixel 1 is neutral gray
    let rgba = vec![255, 0, 0, 200, 128, 128, 128, 255];
    let (out, report) = apply_asc_cdl_rgc_rgba8(&rgba, 2, 1, &config).expect("batch ok");

    assert_eq!(out.len(), 8);
    assert_eq!(out[3], 200);
    assert_eq!(out[7], 255);
    assert_eq!(report.width, 2);
    assert_eq!(report.height, 1);
    assert!(report.compressed_pixels >= 1);
    assert!(report.clipped_channels >= 1);
    assert!(report.max_channel_out > 1.0);
}

#[test]
fn fail_closed_validation_rejects_invalid_inputs() {
    // Non-finite CDL params & RGB
    assert!(matches!(
        AscCdlParams {
            slope: [f32::NAN, 1.0, 1.0],
            ..AscCdlParams::default()
        }
        .validate(),
        Err(ShaderError::InvalidUniform { field: "slope", .. })
    ));
    assert!(matches!(
        AscCdlParams {
            slope: [-0.1, 1.0, 1.0],
            ..AscCdlParams::default()
        }
        .validate(),
        Err(ShaderError::InvalidUniform { field: "slope", .. })
    ));
    assert!(matches!(
        AscCdlParams {
            offset: [f32::INFINITY, 0.0, 0.0],
            ..AscCdlParams::default()
        }
        .validate(),
        Err(ShaderError::InvalidUniform { field: "offset", .. })
    ));
    assert!(matches!(
        AscCdlParams {
            power: [1.0, 0.0, 1.0],
            ..AscCdlParams::default()
        }
        .validate(),
        Err(ShaderError::InvalidUniform { field: "power", .. })
    ));
    assert!(matches!(
        AscCdlParams {
            saturation: -0.5,
            ..AscCdlParams::default()
        }
        .validate(),
        Err(ShaderError::InvalidUniform {
            field: "saturation",
            ..
        })
    ));
    assert!(matches!(
        apply_asc_cdl_rgb_f32([f32::NAN, 0.5, 0.5], &AscCdlParams::default()),
        Err(ShaderError::InvalidBuffer { .. })
    ));

    // Invalid ACES RGC params
    for bad_thr in [0.0_f32, -0.1, 1.0, 1.2, f32::NAN] {
        assert!(matches!(
            AcesRgcParams {
                threshold: [bad_thr, 0.803, 0.880],
                ..AcesRgcParams::default()
            }
            .validate(),
            Err(ShaderError::InvalidUniform {
                field: "threshold",
                ..
            })
        ));
    }
    for bad_lim in [0.9_f32, 1.0, f32::INFINITY] {
        assert!(matches!(
            AcesRgcParams {
                limit: [bad_lim, 1.264, 1.312],
                ..AcesRgcParams::default()
            }
            .validate(),
            Err(ShaderError::InvalidUniform { field: "limit", .. })
        ));
    }
    assert!(matches!(
        AcesRgcParams {
            power: 0.0,
            ..AcesRgcParams::default()
        }
        .validate(),
        Err(ShaderError::InvalidUniform { field: "power", .. })
    ));

    // Buffer mismatch / empty / oversized
    let cfg = AscCdlRgcConfig::default();
    assert!(matches!(
        apply_asc_cdl_rgc_rgba8(&[], 0, 1, &cfg),
        Err(ShaderError::InvalidBuffer { .. })
    ));
    assert!(matches!(
        apply_asc_cdl_rgc_rgba8(&[0; 4], MAX_ASC_CDL_RGC_DIM + 1, 1, &cfg),
        Err(ShaderError::InvalidBuffer { .. })
    ));
    assert!(matches!(
        apply_asc_cdl_rgc_rgba8(&[0; 7], 2, 1, &cfg),
        Err(ShaderError::InvalidBuffer { .. })
    ));
}
