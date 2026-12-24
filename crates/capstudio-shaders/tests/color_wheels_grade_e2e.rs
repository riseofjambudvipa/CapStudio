// SPDX-License-Identifier: Apache-2.0

//! End-to-end verification tests for M26.1 primary color wheels grading.

use capstudio_shaders::color_wheels_math::{
    D65_XY, acescct_to_linear_f32, apply_color_wheels_pixel_f32, cct_to_xy_f64,
    chromatic_adaptation_xyz_f64, compute_white_balance_matrix_f64, identity_3x3,
    linear_to_acescct_f32, log_zone_weights, mat3_vec3, xy_to_xyz,
};
use capstudio_shaders::{
    AdaptationMethod, ColorWheelTriplet, ColorWheelsConfig, ContrastMode, ShaderError,
    WhiteBalanceConfig, apply_color_wheels_rgba8, validate_color_wheels_wgsl,
};

#[test]
fn wgsl_validates_in_naga() {
    validate_color_wheels_wgsl().expect("color_wheels_grade.wgsl must validate cleanly in naga");
}

#[test]
fn identity_grade_exact_bit_parity() {
    let mut frame = Vec::with_capacity(64 * 4);
    for i in 0..64_u8 {
        frame.extend_from_slice(&[i.wrapping_mul(4), 255 - i.wrapping_mul(3), i, 200]);
    }
    let cfg = ColorWheelsConfig::default();
    let uniforms = cfg.to_uniforms().expect("default uniforms valid");
    assert_eq!(uniforms.log_ranges[3], 1.0);

    let (out, report) = apply_color_wheels_rgba8(&frame, 8, 8, &cfg).expect("identity pass");
    assert!(report.is_identity);
    assert_eq!(report.max_channel_delta_lsb, 0);
    assert_eq!(report.mean_abs_delta_lsb, 0.0);
    assert_eq!(out, frame);

    // ACEScct round-trip sanity check.
    for x in [0.001_f32, 0.01, 0.18, 1.0, 4.0] {
        let rt = acescct_to_linear_f32(linear_to_acescct_f32(x));
        assert!((rt - x).abs() <= 1.0e-5 * x.max(1.0));
    }
}

#[test]
fn bradford_vs_cat16_d65_to_a_matrix_accuracy() {
    let ill_a_xy = cct_to_xy_f64(2856.0);
    let m_bradford = chromatic_adaptation_xyz_f64(D65_XY, ill_a_xy, AdaptationMethod::Bradford);
    let m_cat16 = chromatic_adaptation_xyz_f64(D65_XY, ill_a_xy, AdaptationMethod::Cat16);

    // Bruce Lindbloom published Bradford D65 -> Illuminant A XYZ adaptation matrix.
    let ref_bradford = [
        [1.216_455_7, 0.110_991_6, -0.154_932_5],
        [0.153_333_7, 0.915_231_3, -0.055_991_9],
        [-0.023_947_2, 0.035_898_4, 0.314_731_8],
    ];
    let mut max_err = 0.0_f64;
    for r in 0..3 {
        for c in 0..3 {
            max_err = max_err.max((m_bradford[r][c] - ref_bradford[r][c]).abs());
        }
    }
    assert!(
        max_err <= 2.0e-3,
        "Bradford D65->A max_err={max_err:.6} unexpectedly large"
    );

    // Both Bradford and CAT16 must map D65 white exactly onto Illuminant A white.
    let d65_xyz = xy_to_xyz(D65_XY);
    let a_xyz = xy_to_xyz(ill_a_xy);
    for (name, m) in [("Bradford", m_bradford), ("CAT16", m_cat16)] {
        let mapped = mat3_vec3(m, d65_xyz);
        for i in 0..3 {
            assert!(
                (mapped[i] - a_xyz[i]).abs() < 1.0e-9,
                "{name} white point mismatch on ch {i}"
            );
        }
    }

    // Confirm Bradford and CAT16 produce distinct cone matrices.
    let diff = (m_bradford[0][0] - m_cat16[0][0]).abs();
    assert!(diff > 1.0e-3, "expected Bradford != CAT16, diff={diff}");

    // Neutral D65 WB matrix in linear sRGB is exact identity.
    let wb_id = compute_white_balance_matrix_f64(6504.0, 0.0, AdaptationMethod::Bradford);
    assert_eq!(wb_id, identity_3x3());
}

#[test]
fn log_wheel_zone_isolation() {
    let cfg = ColorWheelsConfig {
        log_shadow: ColorWheelTriplet::new(0.25, 0.25, 0.25),
        low_range: 0.35,
        high_range: 0.65,
        ..ColorWheelsConfig::default()
    };

    // Exact partition of unity across luminance range.
    for i in 0..=20 {
        let y = i as f32 / 20.0;
        let [ws, wm, wh] = log_zone_weights(y, cfg.low_range, cfg.high_range);
        assert!(ws >= 0.0 && wm >= 0.0 && wh >= 0.0);
        assert!((ws + wm + wh - 1.0).abs() < 1.0e-6);
    }

    let dark_in = [0.08_f32, 0.08, 0.08];
    let dark_out = apply_color_wheels_pixel_f32(dark_in, identity_3x3(), &cfg);
    let dark_shift = dark_out[0] - dark_in[0];
    assert!(
        dark_shift >= 0.12,
        "expected shadow boost at Y=0.08 >= 0.12, got {dark_shift}"
    );

    let bright_in = [0.85_f32, 0.85, 0.85];
    let bright_out = apply_color_wheels_pixel_f32(bright_in, identity_3x3(), &cfg);
    let bright_shift = (bright_out[0] - bright_in[0]).abs();
    assert!(
        bright_shift < 1.0e-4,
        "expected shadow boost leak at Y=0.85 < 1e-4, got {bright_shift}"
    );
}

#[test]
fn pivot_contrast_fixed_point() {
    for mode in [ContrastMode::Power, ContrastMode::Linear] {
        let cfg = ColorWheelsConfig {
            contrast: 2.2,
            pivot: 0.25,
            contrast_mode: mode,
            ..ColorWheelsConfig::default()
        };
        let p = [cfg.pivot, cfg.pivot, cfg.pivot];
        let out = apply_color_wheels_pixel_f32(p, identity_3x3(), &cfg);
        for &val in &out {
            assert!(
                (val - cfg.pivot).abs() <= 1.0e-6,
                "pivot not fixed for {mode:?}: out={val} expected={}",
                cfg.pivot
            );
        }
    }
}

#[test]
fn fail_closed_invalid_uniforms_and_buffers() {
    let valid_buf = vec![128_u8; 4 * 4 * 4];

    let bad_gamma = ColorWheelsConfig {
        gamma: ColorWheelTriplet::new(1.0, 0.0, 1.0),
        ..ColorWheelsConfig::default()
    };
    assert!(matches!(
        apply_color_wheels_rgba8(&valid_buf, 4, 4, &bad_gamma),
        Err(ShaderError::InvalidUniform { field: "gamma", .. })
    ));

    let bad_ranges = ColorWheelsConfig {
        low_range: 0.7,
        high_range: 0.65,
        ..ColorWheelsConfig::default()
    };
    assert!(matches!(
        bad_ranges.validate(),
        Err(ShaderError::InvalidUniform {
            field: "low_range",
            ..
        })
    ));

    let bad_kelvin = ColorWheelsConfig {
        white_balance: WhiteBalanceConfig {
            kelvin: f64::NAN,
            ..WhiteBalanceConfig::default()
        },
        ..ColorWheelsConfig::default()
    };
    assert!(matches!(
        bad_kelvin.validate(),
        Err(ShaderError::InvalidUniform {
            field: "kelvin",
            ..
        })
    ));

    let bad_contrast = ColorWheelsConfig {
        contrast: f32::INFINITY,
        ..ColorWheelsConfig::default()
    };
    assert!(matches!(
        bad_contrast.validate(),
        Err(ShaderError::InvalidUniform {
            field: "contrast",
            ..
        })
    ));

    let cfg = ColorWheelsConfig::default();
    assert!(matches!(
        apply_color_wheels_rgba8(&valid_buf[..12], 4, 4, &cfg),
        Err(ShaderError::InvalidBuffer { .. })
    ));
    assert!(matches!(
        apply_color_wheels_rgba8(&[], 8193, 1, &cfg),
        Err(ShaderError::InvalidBuffer { .. })
    ));
}
