// SPDX-License-Identifier: Apache-2.0

//! End-to-end verification tests for Camera Log-to-Linear IDT, 1D shaper LUT,
//! and 6-simplex tetrahedral 3D LUT interpolation.

use capstudio_shaders::camera_idt_lut::{
    CameraIdtLutConfig, CameraIdtLutUniforms, CameraLogProfile, CubeLut1D,
    apply_camera_idt_lut_rgba8, decode_camera_log_to_linear, sample_tetrahedral_3d,
    validate_camera_idt_lut_wgsl,
};
use capstudio_shaders::cube_lut::CubeLut3D;
use capstudio_shaders::error::ShaderError;

#[test]
fn wgsl_camera_idt_tetrahedral_lut_validates_in_naga() {
    validate_camera_idt_lut_wgsl().expect("naga validation must succeed");
}

#[test]
fn middle_gray_18pct_decode_matches_primary_specs() {
    // Linear pass-through
    let lin = decode_camera_log_to_linear(CameraLogProfile::Linear, [0.18, 0.18, 0.18]);
    assert!((lin[0] - 0.18).abs() < 1e-6);

    // Sony S-Log3: 18% gray = 420 / 1023
    let slog3_18 = 420.0_f32 / 1023.0;
    let slog3 = decode_camera_log_to_linear(CameraLogProfile::SonySLog3, [slog3_18; 3]);
    for c in slog3 {
        assert!((c - 0.18).abs() < 1e-5, "S-Log3 18% gray decoded to {c}");
    }
    // Below breakpoint linear toe continuity
    let bp = 171.210_3 / 1023.0;
    let hi = decode_camera_log_to_linear(CameraLogProfile::SonySLog3, [bp + 1e-5; 3])[0];
    let lo = decode_camera_log_to_linear(CameraLogProfile::SonySLog3, [bp - 1e-5; 3])[0];
    assert!((hi - lo).abs() < 1e-4, "S-Log3 breakpoint discontinuity: {hi} vs {lo}");

    // ARRI LogC4: exact inverse of 0.18 linear
    let a = (262_144.0_f32 - 16.0) / 117.45;
    let b = (1023.0_f32 - 95.0) / 1023.0;
    let c_off = 95.0_f32 / 1023.0;
    let logc4_18 = ((0.18 * a + 64.0).log2() - 6.0) / 14.0 * b + c_off;
    let logc4 = decode_camera_log_to_linear(CameraLogProfile::ArriLogC4, [logc4_18; 3]);
    for ch in logc4 {
        assert!((ch - 0.18).abs() < 1e-4, "LogC4 18% gray decoded to {ch}");
    }
    // Negative toe continuity at x = 0.0
    let c4_hi = decode_camera_log_to_linear(CameraLogProfile::ArriLogC4, [1e-5; 3])[0];
    let c4_lo = decode_camera_log_to_linear(CameraLogProfile::ArriLogC4, [-1e-5; 3])[0];
    assert!((c4_hi - c4_lo).abs() < 1e-4, "LogC4 x=0 discontinuity: {c4_hi} vs {c4_lo}");

    // Panasonic V-Log: 18% gray = 0.42331145
    let vlog_18 = 0.423_311_45_f32;
    let vlog = decode_camera_log_to_linear(CameraLogProfile::PanasonicVLog, [vlog_18; 3]);
    for ch in vlog {
        assert!((ch - 0.18).abs() < 1e-4, "V-Log 18% gray decoded to {ch}");
    }
    let vl_hi = decode_camera_log_to_linear(CameraLogProfile::PanasonicVLog, [0.181 + 1e-5; 3])[0];
    let vl_lo = decode_camera_log_to_linear(CameraLogProfile::PanasonicVLog, [0.181 - 1e-5; 3])[0];
    assert!((vl_hi - vl_lo).abs() < 1e-3, "V-Log cut2 discontinuity: {vl_hi} vs {vl_lo}");
}

#[test]
fn tetrahedral_identity_passthrough_and_six_simplex_continuity() {
    let lut = CubeLut3D::identity(5).expect("identity 5^3 LUT");
    let probes = [
        [0.0, 0.0, 0.0],
        [1.0, 1.0, 1.0],
        [0.12, 0.45, 0.87],
        [0.73, 0.21, 0.64],
        [0.5, 0.5, 0.5],
        [0.91, 0.82, 0.13],
    ];
    for rgb in probes {
        let out = sample_tetrahedral_3d(&lut, rgb);
        for c in 0..3 {
            assert!((out[c] - rgb[c]).abs() < 1e-5, "identity mismatch at {rgb:?}");
        }
    }

    // Verify continuity across all 6 simplex boundary planes (r==g, g==b, r==b).
    let eps = 1e-4_f32;
    let seams = [
        ([0.35 + eps, 0.35 - eps, 0.20], [0.35 - eps, 0.35 + eps, 0.20]),
        ([0.60, 0.40 + eps, 0.40 - eps], [0.60, 0.40 - eps, 0.40 + eps]),
        ([0.50 + eps, 0.20, 0.50 - eps], [0.50 - eps, 0.20, 0.50 + eps]),
        ([0.20 + eps, 0.60, 0.20 - eps], [0.20 - eps, 0.60, 0.20 + eps]),
        ([0.15, 0.70 + eps, 0.70 - eps], [0.15, 0.70 - eps, 0.70 + eps]),
        ([0.80 + eps, 0.80 - eps, 0.90], [0.80 - eps, 0.80 + eps, 0.90]),
    ];
    for (a, b) in seams {
        let oa = sample_tetrahedral_3d(&lut, a);
        let ob = sample_tetrahedral_3d(&lut, b);
        for c in 0..3 {
            assert!((oa[c] - ob[c]).abs() < 5e-4, "seam discontinuity: {oa:?} vs {ob:?}");
        }
    }
}

#[test]
fn shaper_1d_and_rgba8_pipeline_and_fail_closed_validation() {
    let shaper_text = "\
TITLE \"Simple 1D\"
LUT_1D_SIZE 3
DOMAIN_MIN 0.0 0.0 0.0
DOMAIN_MAX 1.0 1.0 1.0
0.0 0.0 0.0
0.5 0.5 0.5
1.0 1.0 1.0
";
    let shaper = CubeLut1D::parse_cube_str(shaper_text).expect("parse valid 1D LUT");
    assert_eq!(shaper.size(), 3);
    let s_mid = shaper.sample([0.25, 0.75, 0.5]);
    assert!((s_mid[0] - 0.25).abs() < 1e-5);
    assert!((s_mid[1] - 0.75).abs() < 1e-5);
    assert!((s_mid[2] - 0.5).abs() < 1e-5);

    let lut = CubeLut3D::identity(3).expect("identity 3^3");
    let uniforms = CameraIdtLutUniforms::from_config(&CameraIdtLutConfig::default(), Some(&lut))
        .expect("build uniforms");
    assert_eq!(uniforms.has_lut, 1);

    let mut pixels = vec![128_u8, 64, 192, 255];
    apply_camera_idt_lut_rgba8(
        &mut pixels,
        CameraLogProfile::Linear,
        Some(&shaper),
        Some(&lut),
        0.0,
        1.0,
    )
    .expect("apply pipeline");
    assert_eq!(pixels, vec![128, 64, 192, 255]);

    // Fail-closed: NaN exposure, Inf intensity, bad buffer length, oversized 1D LUT.
    assert!(matches!(
        apply_camera_idt_lut_rgba8(&mut pixels, CameraLogProfile::Linear, None, None, f32::NAN, 1.0),
        Err(ShaderError::InvalidUniform { field: "exposure_ev", .. })
    ));
    assert!(matches!(
        apply_camera_idt_lut_rgba8(&mut pixels, CameraLogProfile::Linear, None, None, 0.0, f32::INFINITY),
        Err(ShaderError::InvalidUniform { field: "intensity", .. })
    ));
    let mut bad_buf = vec![0_u8; 3];
    assert!(matches!(
        apply_camera_idt_lut_rgba8(&mut bad_buf, CameraLogProfile::Linear, None, None, 0.0, 1.0),
        Err(ShaderError::InvalidBuffer { .. })
    ));
    assert!(matches!(
        CubeLut1D::new([0.0; 3], [1.0; 3], vec![[0.0; 3]; 1]),
        Err(ShaderError::InvalidCubeLut { .. })
    ));
}
