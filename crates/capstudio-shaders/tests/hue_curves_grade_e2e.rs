// SPDX-License-Identifier: Apache-2.0

//! End-to-end verification tests for M25.1 Periodic Cubic Spline Hue/Sat/Lum
//! Grading Curves (WGSL naga validation, periodic C^2 continuity, exact neutral
//! identity, achromatic protection, CPU vs 256-LUT parity, and fail-closed bounds).

use capstudio_shaders::{
    CurveKnot, HUE_CURVES_LUT_SIZE, HueCurvesGradeConfig, ShaderError,
    apply_hue_curves_grade_lut_rgba8, apply_hue_curves_grade_rgba8, hsl_to_rgb,
    measure_periodic_wrap_continuity, rgb_to_hsl, validate_hue_curves_grade_wgsl,
};

fn build_synthetic_color_chart(width: u32, height: u32) -> Vec<u8> {
    let mut buf = Vec::with_capacity((width as usize) * (height as usize) * 4);
    for y in 0..height {
        for x in 0..width {
            if y == 0 {
                // Row 0: pure grayscale ramp (achromatic pixels)
                let g = ((x * 255) / (width - 1).max(1)) as u8;
                buf.extend_from_slice(&[g, g, g, 255]);
            } else {
                let h = (x as f32) / (width as f32);
                let s = 0.25 + 0.75 * ((y as f32) / (height as f32));
                let l = 0.20 + 0.60 * (((x + y) % width) as f32 / (width as f32));
                let rgb = hsl_to_rgb([h, s, l]);
                buf.push((rgb[0] * 255.0 + 0.5).floor() as u8);
                buf.push((rgb[1] * 255.0 + 0.5).floor() as u8);
                buf.push((rgb[2] * 255.0 + 0.5).floor() as u8);
                buf.push(200);
            }
        }
    }
    buf
}

#[test]
fn hue_curves_grade_wgsl_validates_cleanly_in_naga() {
    validate_hue_curves_grade_wgsl().expect("hue_curves_grade.wgsl must pass naga validation");
}

#[test]
fn neutral_flat_curve_is_exact_zero_lsb_identity_pass() {
    let width = 32;
    let height = 16;
    let src = build_synthetic_color_chart(width, height);
    let cfg = HueCurvesGradeConfig::default();

    let (cpu_out, cpu_report) =
        apply_hue_curves_grade_rgba8(&src, width, height, &cfg).expect("cpu identity");
    let (lut_out, lut_report) =
        apply_hue_curves_grade_lut_rgba8(&src, width, height, &cfg).expect("lut identity");

    assert_eq!(cpu_out, src);
    assert_eq!(lut_out, src);
    assert!(cpu_report.is_identity);
    assert!(lut_report.is_identity);
    assert_eq!(cpu_report.max_channel_delta_lsb, 0);
    assert_eq!(lut_report.max_channel_delta_lsb, 0);
}

#[test]
fn periodic_splines_maintain_c0_and_c1_wrap_continuity() {
    let cfg = HueCurvesGradeConfig {
        hue_vs_hue: vec![
            CurveKnot::new(0.05, 0.08),
            CurveKnot::new(0.28, -0.12),
            CurveKnot::new(0.55, 0.15),
            CurveKnot::new(0.82, -0.04),
        ],
        hue_vs_sat: vec![
            CurveKnot::new(0.0, 1.45),
            CurveKnot::new(0.33, 0.65),
            CurveKnot::new(0.66, 1.25),
        ],
        hue_vs_lum: vec![
            CurveKnot::new(0.10, 0.12),
            CurveKnot::new(0.45, -0.18),
            CurveKnot::new(0.90, 0.09),
        ],
        ..HueCurvesGradeConfig::default()
    };

    let cont = measure_periodic_wrap_continuity(&cfg).expect("continuity check");
    assert!(
        cont.max_value_gap <= 1.0e-5,
        "C^0 periodic gap too large: {}",
        cont.max_value_gap
    );
    assert!(
        cont.max_derivative_gap <= 1.0e-4,
        "C^1 periodic derivative gap too large: {}",
        cont.max_derivative_gap
    );
}

#[test]
fn achromatic_pixels_bypass_hue_curves_cleanly() {
    let width = 8;
    let height = 2;
    let mut src = Vec::with_capacity((width * height * 4) as usize);
    for i in 0..(width * height) {
        let g = (i * 17) as u8;
        src.extend_from_slice(&[g, g, g, 180]);
    }

    let cfg = HueCurvesGradeConfig {
        hue_vs_hue: vec![CurveKnot::new(0.0, 0.25), CurveKnot::new(0.5, -0.25)],
        hue_vs_sat: vec![CurveKnot::new(0.0, 2.5), CurveKnot::new(0.5, 0.2)],
        hue_vs_lum: vec![CurveKnot::new(0.0, 0.35), CurveKnot::new(0.5, -0.35)],
        ..HueCurvesGradeConfig::default()
    };

    let (cpu_out, cpu_report) =
        apply_hue_curves_grade_rgba8(&src, width, height, &cfg).expect("cpu achromatic");
    let (lut_out, _) =
        apply_hue_curves_grade_lut_rgba8(&src, width, height, &cfg).expect("lut achromatic");

    assert_eq!(cpu_report.achromatic_pixels, (width * height) as usize);
    assert_eq!(cpu_out, src);
    assert_eq!(lut_out, src);
}

#[test]
fn cpu_oracle_and_256_lut_wgsl_path_match_within_one_lsb() {
    let width = 48;
    let height = 24;
    let src = build_synthetic_color_chart(width, height);
    let cfg = HueCurvesGradeConfig {
        hue_vs_hue: vec![
            CurveKnot::new(0.0, 0.06),
            CurveKnot::new(0.33, -0.05),
            CurveKnot::new(0.66, 0.04),
        ],
        hue_vs_sat: vec![
            CurveKnot::new(0.0, 1.35),
            CurveKnot::new(0.25, 0.80),
            CurveKnot::new(0.60, 1.20),
            CurveKnot::new(0.85, 0.90),
        ],
        hue_vs_lum: vec![CurveKnot::new(0.0, 0.05), CurveKnot::new(0.5, -0.06)],
        lum_vs_sat: vec![
            CurveKnot::new(0.0, 0.4),
            CurveKnot::new(0.5, 1.15),
            CurveKnot::new(1.0, 0.7),
        ],
        sat_vs_sat: vec![
            CurveKnot::new(0.0, 1.0),
            CurveKnot::new(0.6, 1.25),
            CurveKnot::new(1.0, 0.85),
        ],
        sat_vs_lum: vec![
            CurveKnot::new(0.0, 0.0),
            CurveKnot::new(0.5, 0.04),
            CurveKnot::new(1.0, -0.05),
        ],
        mix: 0.85,
    };

    let (cpu_out, cpu_report) =
        apply_hue_curves_grade_rgba8(&src, width, height, &cfg).expect("cpu grade");
    let (lut_out, lut_report) =
        apply_hue_curves_grade_lut_rgba8(&src, width, height, &cfg).expect("lut grade");

    assert!(!cpu_report.is_identity);
    assert!(!lut_report.is_identity);
    assert!(cpu_report.max_channel_delta_lsb > 5);

    let max_parity_diff = cpu_out
        .iter()
        .zip(lut_out.iter())
        .map(|(a, b)| a.abs_diff(*b))
        .max()
        .unwrap_or(0);
    assert!(
        max_parity_diff <= 1,
        "CPU vs 256-LUT parity exceeded 1 LSB: {max_parity_diff}"
    );

    for (s, o) in src.as_chunks::<4>().0.iter().zip(lut_out.as_chunks::<4>().0.iter()) {
        assert_eq!(s[3], o[3]);
    }
    let uniforms = cfg.bake_luts().expect("bake luts").to_wgsl_uniforms();
    assert_eq!(uniforms.hue_vs_hue.len() * 4, HUE_CURVES_LUT_SIZE);
    assert!((uniforms.params[0] - 0.85).abs() < 1.0e-6);
}

#[test]
fn rgb_hsl_round_trip_is_accurate_for_sdr_primaries() {
    let samples = [
        [1.0_f32, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.82, 0.41, 0.19],
        [0.15, 0.67, 0.72],
        [0.5, 0.5, 0.5],
    ];
    for rgb in samples {
        let rt = hsl_to_rgb(rgb_to_hsl(rgb));
        for c in 0..3 {
            assert!((rgb[c] - rt[c]).abs() < 1.0e-5);
        }
    }
}

#[test]
fn fail_closed_validation_rejects_malformed_curves_and_buffers() {
    let valid_buf = [128_u8; 4 * 4 * 4];

    let too_few = HueCurvesGradeConfig {
        hue_vs_hue: vec![CurveKnot::new(0.0, 0.0)],
        ..HueCurvesGradeConfig::default()
    };
    assert!(matches!(
        too_few.validate(),
        Err(ShaderError::InvalidUniform {
            field: "hue_vs_hue",
            ..
        })
    ));

    let dup_x = HueCurvesGradeConfig {
        lum_vs_sat: vec![
            CurveKnot::new(0.0, 1.0),
            CurveKnot::new(0.5, 1.0),
            CurveKnot::new(0.5, 1.2),
        ],
        ..HueCurvesGradeConfig::default()
    };
    assert!(matches!(
        dup_x.validate(),
        Err(ShaderError::InvalidUniform {
            field: "lum_vs_sat",
            ..
        })
    ));

    let wrap_one = HueCurvesGradeConfig {
        hue_vs_sat: vec![CurveKnot::new(0.0, 1.0), CurveKnot::new(1.0, 1.0)],
        ..HueCurvesGradeConfig::default()
    };
    assert!(matches!(
        wrap_one.validate(),
        Err(ShaderError::InvalidUniform {
            field: "hue_vs_sat",
            ..
        })
    ));

    let nan_y = HueCurvesGradeConfig {
        sat_vs_lum: vec![CurveKnot::new(0.0, f32::NAN), CurveKnot::new(1.0, 0.0)],
        ..HueCurvesGradeConfig::default()
    };
    assert!(matches!(
        nan_y.validate(),
        Err(ShaderError::InvalidUniform {
            field: "sat_vs_lum",
            ..
        })
    ));

    let inf_mix = HueCurvesGradeConfig {
        mix: f32::INFINITY,
        ..HueCurvesGradeConfig::default()
    };
    assert!(matches!(
        inf_mix.validate(),
        Err(ShaderError::InvalidUniform { field: "mix", .. })
    ));

    let default_cfg = HueCurvesGradeConfig::default();
    assert!(matches!(
        apply_hue_curves_grade_rgba8(&valid_buf[..12], 4, 4, &default_cfg),
        Err(ShaderError::InvalidBuffer { .. })
    ));
    assert!(matches!(
        apply_hue_curves_grade_rgba8(&[], 0, 4, &default_cfg),
        Err(ShaderError::InvalidBuffer { .. })
    ));
}
