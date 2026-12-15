// SPDX-License-Identifier: Apache-2.0

//! End-to-end verification for linear-light WGSL GPU transitions and
//! zero-dependency Adobe `.cube` 1.0 3D LUT color grading in `capstudio-shaders`.

use capstudio_shaders::{
    CUBE_LUT_3D_WGSL, CubeLut3D, MOBILE_33_VRAM_BUDGET_BYTES, ShaderError, TransitionKind,
    TransitionUniforms, eval_transition_rgba8, validate_all_transition_wgsl,
    validate_cube_lut_wgsl, vram_bytes_rgba16f,
};

fn solid_frame(width: u32, height: u32, rgba: [u8; 4]) -> Vec<u8> {
    let mut buf = Vec::with_capacity((width * height * 4) as usize);
    for _ in 0..(width * height) {
        buf.extend_from_slice(&rgba);
    }
    buf
}

fn gradient_frame(width: u32, height: u32, offset: u8) -> Vec<u8> {
    let mut buf = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let r = ((x * 255) / width.max(1)) as u8;
            let g = ((y * 255) / height.max(1)) as u8;
            let b = r.wrapping_add(offset);
            buf.extend_from_slice(&[r, g, b, 255]);
        }
    }
    buf
}

fn format_identity_cube(size: u32) -> String {
    let mut out = format!("TITLE \"Identity {size}\"\nDOMAIN_MIN 0.0 0.0 0.0\nDOMAIN_MAX 1.0 1.0 1.0\nLUT_3D_SIZE {size}\n");
    let denom = (size - 1) as f32;
    for b in 0..size {
        for g in 0..size {
            for r in 0..size {
                out.push_str(&format!(
                    "{:.6} {:.6} {:.6}\n",
                    (r as f32) / denom,
                    (g as f32) / denom,
                    (b as f32) / denom
                ));
            }
        }
    }
    out
}

#[test]
fn all_four_transitions_and_3d_lut_wgsl_validate_in_naga() {
    validate_all_transition_wgsl().expect("all 4 transition WGSL shaders must validate in naga");
    for kind in TransitionKind::all() {
        kind.validate_wgsl().expect("individual transition WGSL validation");
        assert!(kind.wgsl_source().contains("tex_a: texture_2d<f32>"));
        assert!(kind.wgsl_source().contains("tex_b: texture_2d<f32>"));
        assert!(kind.wgsl_source().contains("TransitionUniforms"));
    }

    validate_cube_lut_wgsl().expect("3D LUT WGSL shader must validate in naga");
    assert!(CUBE_LUT_3D_WGSL.contains("texture_3d<f32>"));
    assert!(CUBE_LUT_3D_WGSL.contains("lut_intensity"));
}

#[test]
fn transition_uniforms_reject_invalid_values() {
    TransitionUniforms::default()
        .validate()
        .expect("default transition uniforms are valid");

    let cases = [
        TransitionUniforms {
            progress: -0.01,
            ..TransitionUniforms::default()
        },
        TransitionUniforms {
            progress: 1.01,
            ..TransitionUniforms::default()
        },
        TransitionUniforms {
            progress: f32::NAN,
            ..TransitionUniforms::default()
        },
        TransitionUniforms {
            direction: [f32::INFINITY, 0.0],
            ..TransitionUniforms::default()
        },
        TransitionUniforms {
            intensity: -0.5,
            ..TransitionUniforms::default()
        },
        TransitionUniforms {
            feather: -0.1,
            ..TransitionUniforms::default()
        },
        TransitionUniforms {
            aspect: 0.0,
            ..TransitionUniforms::default()
        },
        TransitionUniforms {
            aspect: -1.77,
            ..TransitionUniforms::default()
        },
    ];

    for bad in cases {
        assert!(
            matches!(bad.validate(), Err(ShaderError::InvalidUniform { .. })),
            "expected InvalidUniform for {bad:?}"
        );
    }
}

#[test]
fn transitions_preserve_exact_endpoints_and_blend_in_linear_light() {
    let w = 16;
    let h = 12;
    let frame_a = gradient_frame(w, h, 10);
    let frame_b = gradient_frame(w, h, 140);

    for kind in TransitionKind::all() {
        let u0 = TransitionUniforms {
            progress: 0.0,
            ..TransitionUniforms::default()
        };
        let out0 = eval_transition_rgba8(kind, &frame_a, &frame_b, w, h, &u0)
            .expect("endpoint 0.0");
        assert_eq!(out0, frame_a, "{kind:?} progress=0.0 must exactly equal A");

        let u1 = TransitionUniforms {
            progress: 1.0,
            ..TransitionUniforms::default()
        };
        let out1 = eval_transition_rgba8(kind, &frame_a, &frame_b, w, h, &u1)
            .expect("endpoint 1.0");
        assert_eq!(out1, frame_b, "{kind:?} progress=1.0 must exactly equal B");

        let umid = TransitionUniforms {
            progress: 0.5,
            direction: [1.0, 0.0],
            intensity: 1.0,
            feather: 0.1,
            aspect: (w as f32) / (h as f32),
        };
        let mid = eval_transition_rgba8(kind, &frame_a, &frame_b, w, h, &umid)
            .expect("midpoint 0.5");
        assert_ne!(mid, frame_a, "{kind:?} mid-frame should differ from A");
        assert_ne!(mid, frame_b, "{kind:?} mid-frame should differ from B");
    }

    // Verify linear-light crossfade: 0.5 mix of black (0) and white (255) is linear 0.5 -> sRGB ~188.
    let black = solid_frame(4, 4, [0, 0, 0, 255]);
    let white = solid_frame(4, 4, [255, 255, 255, 255]);
    let mid_xfade = eval_transition_rgba8(
        TransitionKind::Crossfade,
        &black,
        &white,
        4,
        4,
        &TransitionUniforms {
            progress: 0.5,
            ..TransitionUniforms::default()
        },
    )
    .expect("linear crossfade");
    assert!(
        (i16::from(mid_xfade[0]) - 188).abs() <= 1,
        "expected linear-light midpoint ~188, got {}",
        mid_xfade[0]
    );

    // Verify directional wipe spatial split along +X at progress=0.5.
    let black_wide = solid_frame(16, 4, [0, 0, 0, 255]);
    let white_wide = solid_frame(16, 4, [255, 255, 255, 255]);
    let wipe = eval_transition_rgba8(
        TransitionKind::DirectionalWipe,
        &black_wide,
        &white_wide,
        16,
        4,
        &TransitionUniforms {
            progress: 0.5,
            direction: [1.0, 0.0],
            feather: 0.02,
            ..TransitionUniforms::default()
        },
    )
    .expect("directional wipe");
    // Left edge (x=0) is behind wipe front -> white (B); right edge (x=15) is ahead -> black (A).
    assert_eq!(wipe[0], 255);
    assert_eq!(wipe[15 * 4], 0);
}

#[test]
fn identity_cube_lut_has_zero_drift() {
    let cube_text = format_identity_cube(17);
    let lut = CubeLut3D::parse_cube_str(&cube_text).expect("parse identity 17^3 .cube");
    assert_eq!(lut.title(), Some("Identity 17"));
    assert_eq!(lut.size(), 17);

    let mut max_err = 0.0_f32;
    for r in 0..=10 {
        for g in 0..=10 {
            for b in 0..=10 {
                let rgb = [r as f32 / 10.0, g as f32 / 10.0, b as f32 / 10.0];
                let sampled = lut.sample_trilinear(rgb);
                for c in 0..3 {
                    max_err = max_err.max((sampled[c] - rgb[c]).abs());
                }
            }
        }
    }
    assert!(
        max_err < 1e-5,
        "identity .cube LUT drift {max_err} exceeded 1e-5"
    );

    let mut pixels = gradient_frame(8, 8, 42);
    let original = pixels.clone();
    lut.apply_rgba8(&mut pixels, 1.0).expect("apply identity LUT");
    assert_eq!(pixels, original);
}

#[test]
fn custom_color_grade_cube_lut_trilinear_accuracy() {
    // 2x2x2 LUT that swaps R<->B and halves G over a custom domain [0.0, 1.0].
    let cube = "\
# Custom channel-swap + green attenuation LUT
TITLE \"SwapRB_HalfG\"
DOMAIN_MIN 0.0 0.0 0.0
DOMAIN_MAX 1.0 1.0 1.0
LUT_3D_SIZE 2

0.0 0.0 0.0
0.0 0.0 1.0
0.0 0.5 0.0
0.0 0.5 1.0
1.0 0.0 0.0
1.0 0.0 1.0
1.0 0.5 0.0
1.0 0.5 1.0
";
    let lut = CubeLut3D::parse_cube_str(cube).expect("parse custom 2^3 LUT");
    assert_eq!(lut.title(), Some("SwapRB_HalfG"));

    let out = lut.sample_trilinear([0.8, 0.6, 0.2]);
    assert!((out[0] - 0.2).abs() < 1e-5);
    assert!((out[1] - 0.3).abs() < 1e-5);
    assert!((out[2] - 0.8).abs() < 1e-5);

    // Verify apply_rgba8 with intensity=0.5 blends halfway and preserves alpha.
    let mut px = vec![200_u8, 100, 40, 177];
    lut.apply_rgba8(&mut px, 0.5).expect("apply custom LUT at 0.5");
    // Expected: R=(200+40)/2=120, G=(100+50)/2=75, B=(40+200)/2=120, A=177
    assert!((i16::from(px[0]) - 120).abs() <= 1);
    assert!((i16::from(px[1]) - 75).abs() <= 1);
    assert!((i16::from(px[2]) - 120).abs() <= 1);
    assert_eq!(px[3], 177);
}

#[test]
fn vram_budget_enforces_mobile_33_cube_limit() {
    let bytes_33 = vram_bytes_rgba16f(33);
    assert_eq!(bytes_33, 33 * 33 * 33 * 8);
    assert_eq!(bytes_33, 287_496);
    assert!(bytes_33 <= MOBILE_33_VRAM_BUDGET_BYTES);

    let lut33 = CubeLut3D::identity(33).expect("build 33^3 identity LUT");
    assert!(lut33.fits_mobile_vram_budget());
    assert_eq!(
        lut33.check_mobile_vram_budget().expect("33^3 fits budget"),
        287_496
    );

    let lut65 = CubeLut3D::identity(65).expect("build 65^3 identity LUT");
    assert_eq!(lut65.vram_bytes_rgba16f(), 65 * 65 * 65 * 8);
    assert!(!lut65.fits_mobile_vram_budget());
    assert!(matches!(
        lut65.check_mobile_vram_budget(),
        Err(ShaderError::InvalidCubeLut { .. })
    ));
}

#[test]
fn malformed_and_oversized_cube_luts_are_rejected() {
    let invalid_cases = [
        // Oversized (> 65)
        "LUT_3D_SIZE 66\n0.0 0.0 0.0\n",
        // Undersized (< 2)
        "LUT_3D_SIZE 1\n0.0 0.0 0.0\n",
        // Missing LUT_3D_SIZE
        "TITLE \"NoSize\"\n0.0 0.0 0.0\n",
        // Unsupported 1D LUT
        "LUT_1D_SIZE 32\n0.0 0.0 0.0\n",
        // NaN entry
        "LUT_3D_SIZE 2\nNaN 0.0 0.0\n0.0 0.0 0.0\n0.0 0.0 0.0\n0.0 0.0 0.0\n0.0 0.0 0.0\n0.0 0.0 0.0\n0.0 0.0 0.0\n0.0 0.0 0.0\n",
        // Inf entry
        "LUT_3D_SIZE 2\ninf 0.0 0.0\n0.0 0.0 0.0\n0.0 0.0 0.0\n0.0 0.0 0.0\n0.0 0.0 0.0\n0.0 0.0 0.0\n0.0 0.0 0.0\n0.0 0.0 0.0\n",
        // Mismatched entry count (only 7 entries for 2^3=8)
        "LUT_3D_SIZE 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n",
        // Malformed line (only 2 floats)
        "LUT_3D_SIZE 2\n0.0 0.0\n",
        // Inverted domain
        "DOMAIN_MIN 1.0 0.0 0.0\nDOMAIN_MAX 0.5 1.0 1.0\nLUT_3D_SIZE 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n",
    ];

    for (idx, bad) in invalid_cases.iter().enumerate() {
        assert!(
            matches!(
                CubeLut3D::parse_cube_str(bad),
                Err(ShaderError::InvalidCubeLut { .. })
            ),
            "case {idx} should have been rejected"
        );
    }
}
