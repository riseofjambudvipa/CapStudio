// SPDX-License-Identifier: Apache-2.0

use capstudio_shaders::{
    HslPowerWindowGrade, HslQualifierUniforms, MAX_HSL_WINDOW_DIM, PowerWindowShape,
    PowerWindowUniforms, ShaderError, apply_hsl_power_window_rgba8, validate_hsl_power_window_wgsl,
};

fn solid_rgba8(width: u32, height: u32, rgba: [u8; 4]) -> Vec<u8> {
    let mut buf = Vec::with_capacity((width * height * 4) as usize);
    for _ in 0..(width * height) {
        buf.extend_from_slice(&rgba);
    }
    buf
}

#[test]
fn wgsl_shader_validates_cleanly_in_naga() {
    validate_hsl_power_window_wgsl().expect("hsl_power_window.wgsl must validate in naga");
}

#[test]
fn circular_hue_wrap_around_qualifies_red_and_excludes_cyan_blue() {
    // 2x2: top-left pure red (0 deg), top-right red-magenta (350 deg),
    // bottom-left cyan (180 deg), bottom-right pure blue (240 deg).
    let src = vec![
        255, 0, 0, 255, // 0 deg
        255, 0, 42, 255, // ~350 deg
        0, 255, 255, 255, // 180 deg
        0, 0, 255, 255, // 240 deg
    ];
    let grade = HslPowerWindowGrade {
        qualifier: HslQualifierUniforms {
            enabled: true,
            hue_center_deg: 358.0,
            hue_width_deg: 15.0,
            hue_softness_deg: 5.0,
            sat_min: 0.5,
            sat_max: 1.0,
            sat_softness: 0.05,
            luma_min: 0.0,
            luma_max: 1.0,
            luma_softness: 0.05,
        },
        window: PowerWindowUniforms::default(),
        gain_rgb: [0.0, 1.0, 0.0],
        saturation: 1.0,
        contrast: 1.0,
        mix: 1.0,
        invert_matte: false,
        matte_view: true,
    };

    let report = apply_hsl_power_window_rgba8(&src, 2, 2, &grade).expect("apply red qualifier");
    assert!(report.wgsl_validated);
    assert!((report.qualified_pixel_ratio - 0.5).abs() < 1e-6);

    let out = &report.output_rgba8;
    // Red and red-magenta pixels should be white in matte view
    assert!(out[0] > 240);
    assert!(out[4] > 240);
    // Cyan and blue pixels should be black in matte view
    assert_eq!(out[8], 0);
    assert_eq!(out[12], 0);
}

#[test]
fn elliptical_and_linear_gradient_windows_restrict_and_invert() {
    let w = 16;
    let h = 16;
    let src = solid_rgba8(w, h, [120, 120, 120, 255]);

    let base_ellipse = HslPowerWindowGrade {
        qualifier: HslQualifierUniforms {
            enabled: false,
            ..HslQualifierUniforms::default()
        },
        window: PowerWindowUniforms {
            shape: PowerWindowShape::Ellipse,
            center_uv: [0.5, 0.5],
            radii_uv: [0.25, 0.25],
            rotation_rad: 0.0,
            feather: 0.0,
            corner_radius: 0.0,
        },
        gain_rgb: [2.0, 2.0, 2.0],
        mix: 1.0,
        ..HslPowerWindowGrade::default()
    };

    let normal = apply_hsl_power_window_rgba8(&src, w, h, &base_ellipse).expect("ellipse");
    let center_idx = ((8 * w + 8) * 4) as usize;
    let corner_idx = 0;
    assert_eq!(normal.output_rgba8[center_idx], 240);
    assert_eq!(normal.output_rgba8[corner_idx], 120);

    let inverted_grade = HslPowerWindowGrade {
        invert_matte: true,
        ..base_ellipse
    };
    let inverted = apply_hsl_power_window_rgba8(&src, w, h, &inverted_grade).expect("inverted");
    assert_eq!(inverted.output_rgba8[center_idx], 120);
    assert_eq!(inverted.output_rgba8[corner_idx], 240);
    assert!((normal.mean_matte + inverted.mean_matte - 1.0).abs() < 1e-5);

    let linear_grade = HslPowerWindowGrade {
        window: PowerWindowUniforms {
            shape: PowerWindowShape::LinearGradient,
            center_uv: [0.5, 0.5],
            radii_uv: [0.25, 0.25],
            rotation_rad: 0.0,
            feather: 0.0,
            corner_radius: 0.0,
        },
        ..base_ellipse
    };
    let linear = apply_hsl_power_window_rgba8(&src, w, h, &linear_grade).expect("linear gradient");
    let left_idx = ((8 * w + 2) * 4) as usize;
    let right_idx = ((8 * w + 13) * 4) as usize;
    assert_eq!(linear.output_rgba8[left_idx], 240);
    assert_eq!(linear.output_rgba8[right_idx], 120);
    assert!((linear.qualified_pixel_ratio - 0.5).abs() < 1e-6);
}

#[test]
fn matte_view_is_grayscale_and_zero_mix_is_exact_identity() {
    let src = vec![
        200, 100, 50, 180, // pixel 0
        40, 160, 220, 255, // pixel 1
    ];
    let matte_grade = HslPowerWindowGrade {
        qualifier: HslQualifierUniforms {
            enabled: false,
            ..HslQualifierUniforms::default()
        },
        window: PowerWindowUniforms {
            shape: PowerWindowShape::RoundedRect,
            center_uv: [0.5, 0.5],
            radii_uv: [0.4, 0.4],
            rotation_rad: 0.0,
            feather: 0.1,
            corner_radius: 0.2,
        },
        matte_view: true,
        ..HslPowerWindowGrade::default()
    };

    let matte_report = apply_hsl_power_window_rgba8(&src, 2, 1, &matte_grade).expect("matte view");
    for px in matte_report.output_rgba8.as_chunks::<4>().0 {
        assert_eq!(px[0], px[1]);
        assert_eq!(px[1], px[2]);
    }
    assert_eq!(matte_report.output_rgba8[3], 180);
    assert_eq!(matte_report.output_rgba8[7], 255);

    let zero_mix_grade = HslPowerWindowGrade {
        gain_rgb: [3.0, 0.2, 1.8],
        saturation: 0.0,
        contrast: 2.0,
        mix: 0.0,
        matte_view: false,
        ..matte_grade
    };
    let identity = apply_hsl_power_window_rgba8(&src, 2, 1, &zero_mix_grade).expect("zero mix");
    assert_eq!(identity.output_rgba8, src);
}

#[test]
fn invalid_uniforms_and_buffers_fail_closed() {
    let src = solid_rgba8(2, 2, [100, 100, 100, 255]);

    let inverted_sat = HslPowerWindowGrade {
        qualifier: HslQualifierUniforms {
            sat_min: 0.8,
            sat_max: 0.2,
            ..HslQualifierUniforms::default()
        },
        ..HslPowerWindowGrade::default()
    };
    assert!(matches!(
        apply_hsl_power_window_rgba8(&src, 2, 2, &inverted_sat),
        Err(ShaderError::InvalidUniform { field: "sat_min", .. })
    ));

    let inverted_luma = HslPowerWindowGrade {
        qualifier: HslQualifierUniforms {
            luma_min: 0.9,
            luma_max: 0.1,
            ..HslQualifierUniforms::default()
        },
        ..HslPowerWindowGrade::default()
    };
    assert!(matches!(
        apply_hsl_power_window_rgba8(&src, 2, 2, &inverted_luma),
        Err(ShaderError::InvalidUniform { field: "luma_min", .. })
    ));

    let zero_radii = HslPowerWindowGrade {
        window: PowerWindowUniforms {
            radii_uv: [0.0, 0.3],
            ..PowerWindowUniforms::default()
        },
        ..HslPowerWindowGrade::default()
    };
    assert!(matches!(
        apply_hsl_power_window_rgba8(&src, 2, 2, &zero_radii),
        Err(ShaderError::InvalidUniform { field: "radii_uv", .. })
    ));

    let neg_feather = HslPowerWindowGrade {
        window: PowerWindowUniforms {
            feather: -0.05,
            ..PowerWindowUniforms::default()
        },
        ..HslPowerWindowGrade::default()
    };
    assert!(matches!(
        apply_hsl_power_window_rgba8(&src, 2, 2, &neg_feather),
        Err(ShaderError::InvalidUniform { field: "feather", .. })
    ));

    let nan_hue = HslPowerWindowGrade {
        qualifier: HslQualifierUniforms {
            hue_width_deg: f32::NAN,
            ..HslQualifierUniforms::default()
        },
        ..HslPowerWindowGrade::default()
    };
    assert!(matches!(
        apply_hsl_power_window_rgba8(&src, 2, 2, &nan_hue),
        Err(ShaderError::InvalidUniform { field: "hue_width_deg", .. })
    ));

    let inf_mix = HslPowerWindowGrade {
        mix: f32::INFINITY,
        ..HslPowerWindowGrade::default()
    };
    assert!(matches!(
        apply_hsl_power_window_rgba8(&src, 2, 2, &inf_mix),
        Err(ShaderError::InvalidUniform { field: "mix", .. })
    ));

    assert!(matches!(
        apply_hsl_power_window_rgba8(&src[..8], 2, 2, &HslPowerWindowGrade::default()),
        Err(ShaderError::InvalidBuffer { .. })
    ));
    assert!(matches!(
        apply_hsl_power_window_rgba8(&[], MAX_HSL_WINDOW_DIM + 1, 1, &HslPowerWindowGrade::default()),
        Err(ShaderError::InvalidBuffer { .. })
    ));
}
