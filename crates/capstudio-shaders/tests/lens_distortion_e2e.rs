// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for M24.1: Brown-Conrady radial (`k1, k2, k3`) + tangential
//! (`p1, p2`) lens distortion/undistortion, Gauss-Newton inverse solver,
//! binary-search `auto_crop_black_borders` FOV zoom solver, CPU↔WGSL `<= 1` LSB
//! parity, and `naga` WGSL validation.

use capstudio_shaders::{
    LensBorderMode, LensDistortionMode, LensDistortionParams, ShaderError,
    apply_lens_distortion_rgba8, apply_lens_distortion_wgsl_parity_rgba8,
    brown_conrady_distort_norm, brown_conrady_undistort_norm, solve_auto_crop_zoom,
    validate_lens_distortion_wgsl,
};

fn build_gradient_rgba8(width: u32, height: u32) -> Vec<u8> {
    let mut buf = Vec::with_capacity((width as usize) * (height as usize) * 4);
    for y in 0..height {
        for x in 0..width {
            let r = ((x * 255) / width.saturating_sub(1).max(1)) as u8;
            let g = ((y * 255) / height.saturating_sub(1).max(1)) as u8;
            let b = (((x + y) * 127) / (width + height).max(1)) as u8;
            buf.extend_from_slice(&[r, g, b, 255]);
        }
    }
    buf
}

#[test]
fn wgsl_lens_distortion_validates_in_naga() {
    validate_lens_distortion_wgsl().expect("lens_distortion.wgsl must pass naga validation");
}

#[test]
fn brown_conrady_distort_undistort_roundtrip_within_1e4() {
    let presets = [
        // Wide-angle action cam barrel distortion + tangential decentering
        LensDistortionParams {
            k1: -0.28,
            k2: 0.08,
            k3: -0.015,
            p1: 0.004,
            p2: -0.006,
            ..LensDistortionParams::default()
        },
        // Telephoto pincushion distortion
        LensDistortionParams {
            k1: 0.22,
            k2: 0.04,
            k3: 0.01,
            p1: -0.003,
            p2: 0.005,
            ..LensDistortionParams::default()
        },
    ];

    let probes = [
        [0.0, 0.0],
        [0.25, -0.30],
        [-0.50, 0.45],
        [0.65, 0.55],
        [-0.60, -0.60],
    ];

    for params in presets {
        for pt in probes {
            let distorted = brown_conrady_distort_norm(pt, &params).expect("forward distort");
            let recovered =
                brown_conrady_undistort_norm(distorted, &params).expect("inverse undistort");
            let err = ((recovered[0] - pt[0]).powi(2) + (recovered[1] - pt[1]).powi(2)).sqrt();
            assert!(
                err <= 1e-4,
                "roundtrip error {err:.3e} exceeded 1e-4 for point {pt:?} and {params:?}"
            );
        }
    }
}

#[test]
fn identity_lens_pass_preserves_rgba8_pixels_exactly() {
    let width = 32;
    let height = 24;
    let src = build_gradient_rgba8(width, height);
    let params = LensDistortionParams::default();

    let (out, report) =
        apply_lens_distortion_rgba8(&src, width, height, &params).expect("identity pass");
    assert_eq!(out, src);
    assert_eq!(report.out_of_bounds_pixels, 0);
    assert!((report.valid_pixel_ratio - 1.0).abs() < 1e-9);
    assert!((report.effective_zoom - 1.0).abs() < 1e-9);
    assert!(report.max_roundtrip_error <= 1e-7);
}

#[test]
fn auto_crop_black_borders_eliminates_out_of_bounds_pixels() {
    let width = 64;
    let height = 48;
    let src = build_gradient_rgba8(width, height);

    // Positive k1 in Undistort mode maps corners beyond [0, 1], creating black borders without auto-crop.
    let no_crop = LensDistortionParams {
        k1: 0.25,
        k2: 0.05,
        p1: 0.005,
        p2: -0.004,
        mode: LensDistortionMode::Undistort,
        border_mode: LensBorderMode::Black,
        auto_crop_black_borders: false,
        ..LensDistortionParams::default()
    };
    let (_out_raw, report_raw) =
        apply_lens_distortion_rgba8(&src, width, height, &no_crop).expect("raw undistort");
    assert!(
        report_raw.out_of_bounds_pixels > 0,
        "expected black borders before auto-crop"
    );

    let with_crop = LensDistortionParams {
        auto_crop_black_borders: true,
        ..no_crop
    };
    let solved_zoom = solve_auto_crop_zoom(&with_crop).expect("solve auto-crop zoom");
    assert!(solved_zoom > 1.0, "auto-crop must zoom in beyond 1.0");

    let (_out_crop, report_crop) =
        apply_lens_distortion_rgba8(&src, width, height, &with_crop).expect("auto-crop undistort");
    assert_eq!(report_crop.out_of_bounds_pixels, 0);
    assert!((report_crop.valid_pixel_ratio - 1.0).abs() < 1e-9);
    assert!(report_crop.auto_crop_applied);
    assert!((report_crop.effective_zoom - solved_zoom).abs() < 1e-9);
}

#[test]
fn cpu_oracle_and_wgsl_parity_agree_within_one_lsb() {
    let width = 48;
    let height = 36;
    let src = build_gradient_rgba8(width, height);

    for mode in [LensDistortionMode::Undistort, LensDistortionMode::Distort] {
        let params = LensDistortionParams {
            k1: -0.18,
            k2: 0.03,
            k3: -0.005,
            p1: 0.002,
            p2: -0.003,
            mode,
            auto_crop_black_borders: true,
            ..LensDistortionParams::default()
        };
        let (cpu_out, report) =
            apply_lens_distortion_rgba8(&src, width, height, &params).expect("cpu oracle");
        let wgsl_parity_out = apply_lens_distortion_wgsl_parity_rgba8(&src, width, height, &params)
            .expect("wgsl parity");

        assert_eq!(cpu_out.len(), wgsl_parity_out.len());
        assert!(report.max_roundtrip_error <= 1e-4);

        let max_diff = cpu_out
            .iter()
            .zip(wgsl_parity_out.iter())
            .map(|(&a, &b)| a.abs_diff(b))
            .max()
            .unwrap_or(0);
        assert!(
            max_diff <= 1,
            "CPU vs WGSL parity exceeded 1 LSB for mode {mode:?}: max_diff={max_diff}"
        );
    }
}

#[test]
fn fail_closed_on_nan_inf_divergent_coeffs_and_bad_buffers() {
    let nan_params = LensDistortionParams {
        k1: f64::NAN,
        ..LensDistortionParams::default()
    };
    assert!(matches!(
        nan_params.validate(),
        Err(ShaderError::InvalidUniform { field: "k1", .. })
    ));

    let inf_params = LensDistortionParams {
        p2: f64::INFINITY,
        ..LensDistortionParams::default()
    };
    assert!(matches!(
        inf_params.validate(),
        Err(ShaderError::InvalidUniform { field: "p2", .. })
    ));

    let out_of_range = LensDistortionParams {
        k1: 2.5,
        ..LensDistortionParams::default()
    };
    assert!(matches!(
        out_of_range.validate(),
        Err(ShaderError::InvalidUniform { field: "k1", .. })
    ));

    // Divergent extreme barrel fold-over at large radius must fail closed during undistort.
    let foldover = LensDistortionParams {
        k1: -1.4,
        k2: 0.0,
        k3: 0.0,
        ..LensDistortionParams::default()
    };
    assert!(brown_conrady_undistort_norm([2.5, 2.5], &foldover).is_err());

    // Malformed pixel buffer rejected.
    let bad_buf = vec![0u8; 10];
    assert!(matches!(
        apply_lens_distortion_rgba8(&bad_buf, 8, 8, &LensDistortionParams::default()),
        Err(ShaderError::InvalidBuffer { .. })
    ));
}
