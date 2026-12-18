// SPDX-License-Identifier: Apache-2.0

use capstudio_shaders::color_match::{
    ContinuityColorMatchConfig, apply_continuity_color_match_rgba8, validate_color_match_oklab_wgsl,
};
use capstudio_shaders::ShaderError;

fn make_solid_frame(width: u32, height: u32, rgba: [u8; 4]) -> Vec<u8> {
    let mut buf = Vec::with_capacity((width * height * 4) as usize);
    for _ in 0..(width * height) {
        buf.extend_from_slice(&rgba);
    }
    buf
}

fn make_portrait_frame(width: u32, height: u32, bg: [u8; 4], skin: [u8; 4]) -> Vec<u8> {
    let mut buf = vec![0_u8; (width * height * 4) as usize];
    for y in 0..height {
        for x in 0..width {
            let base = ((y * width + x) * 4) as usize;
            let in_center =
                x >= width / 4 && x < (width * 3) / 4 && y >= height / 4 && y < (height * 3) / 4;
            buf[base..base + 4].copy_from_slice(if in_center { &skin } else { &bg });
        }
    }
    buf
}

#[test]
fn color_match_oklab_wgsl_parses_and_validates_cleanly_in_naga() {
    validate_color_match_oklab_wgsl().expect("color_match_oklab.wgsl must validate in naga");
}

#[test]
fn reinhard_oklab_transfer_reduces_shot_to_shot_delta_e_on_warm_vs_cool_shots() {
    let src = make_solid_frame(16, 16, [220, 145, 92, 255]); // warm amber shot
    let reference = make_solid_frame(16, 16, [72, 138, 198, 255]); // cool teal shot
    let cfg = ContinuityColorMatchConfig {
        strength: 1.0,
        luma_weight: 1.0,
        skin_protection: 0.0,
        skin_hue_tolerance: 0.28,
    };

    let (matched, report) =
        apply_continuity_color_match_rgba8(&src, &reference, 16, 16, &cfg).expect("match ok");

    assert_eq!(matched.len(), src.len());
    assert!(
        report.mean_delta_e_before > 0.10,
        "expected significant initial shot delta E, got {}",
        report.mean_delta_e_before
    );
    assert!(
        report.mean_delta_e_after < report.mean_delta_e_before * 0.2,
        "expected matched delta E ({}) to be much smaller than before ({})",
        report.mean_delta_e_after,
        report.mean_delta_e_before
    );
}

#[test]
fn skin_tone_i_line_protection_preserves_skin_pixels_under_heavy_cool_grade() {
    let skin = [214, 158, 128, 255];
    let src = make_portrait_frame(16, 16, [188, 136, 98, 255], skin);
    let reference = make_solid_frame(16, 16, [52, 118, 184, 255]);

    let unprotected_cfg = ContinuityColorMatchConfig {
        strength: 1.0,
        luma_weight: 0.8,
        skin_protection: 0.0,
        skin_hue_tolerance: 0.30,
    };
    let protected_cfg = ContinuityColorMatchConfig {
        skin_protection: 1.0,
        ..unprotected_cfg
    };

    let (_, unprot_report) =
        apply_continuity_color_match_rgba8(&src, &reference, 16, 16, &unprotected_cfg)
            .expect("unprotected ok");
    let (_, prot_report) =
        apply_continuity_color_match_rgba8(&src, &reference, 16, 16, &protected_cfg)
            .expect("protected ok");

    assert!(prot_report.skin_pixel_ratio >= 0.20);
    assert!(
        prot_report.skin_delta_e_after < unprot_report.skin_delta_e_after * 0.25,
        "expected protected skin ΔE ({}) << unprotected ({})",
        prot_report.skin_delta_e_after,
        unprot_report.skin_delta_e_after
    );
}

#[test]
fn zero_strength_is_exact_identity_and_luma_weight_zero_preserves_lightness() {
    let src = make_portrait_frame(8, 8, [180, 120, 90, 255], [210, 155, 124, 255]);
    let reference = make_solid_frame(8, 8, [60, 110, 175, 255]);

    let zero_cfg = ContinuityColorMatchConfig {
        strength: 0.0,
        luma_weight: 1.0,
        skin_protection: 0.5,
        skin_hue_tolerance: 0.25,
    };
    let (identity, _) =
        apply_continuity_color_match_rgba8(&src, &reference, 8, 8, &zero_cfg).expect("identity");
    for (a, b) in src.iter().zip(identity.iter()) {
        assert!(
            (i16::from(*a) - i16::from(*b)).abs() <= 1,
            "zero strength should preserve pixel within 1 LSB: {a} vs {b}"
        );
    }

    let chroma_only = ContinuityColorMatchConfig {
        strength: 1.0,
        luma_weight: 0.0,
        skin_protection: 0.0,
        skin_hue_tolerance: 0.25,
    };
    let (_, report) = apply_continuity_color_match_rgba8(&src, &reference, 8, 8, &chroma_only)
        .expect("chroma only");
    assert!(
        (report.matched_stats.mean[0] - report.src_stats.mean[0]).abs() < 0.03,
        "luma_weight=0 should keep mean lightness close to source"
    );
}

#[test]
fn negative_validation_rejects_bad_dims_buffers_and_out_of_bounds_config() {
    let valid = make_solid_frame(4, 4, [128, 128, 128, 255]);
    let cfg = ContinuityColorMatchConfig::default();

    assert!(matches!(
        apply_continuity_color_match_rgba8(&valid, &valid, 0, 4, &cfg),
        Err(ShaderError::InvalidBuffer { .. })
    ));
    assert!(matches!(
        apply_continuity_color_match_rgba8(&valid[..8], &valid, 4, 4, &cfg),
        Err(ShaderError::InvalidBuffer { .. })
    ));
    assert!(matches!(
        apply_continuity_color_match_rgba8(
            &valid,
            &valid,
            4,
            4,
            &ContinuityColorMatchConfig {
                strength: 1.5,
                ..cfg
            }
        ),
        Err(ShaderError::InvalidUniform {
            field: "strength",
            ..
        })
    ));
    assert!(matches!(
        apply_continuity_color_match_rgba8(
            &valid,
            &valid,
            4,
            4,
            &ContinuityColorMatchConfig {
                skin_protection: -0.1,
                ..cfg
            }
        ),
        Err(ShaderError::InvalidUniform {
            field: "skin_protection",
            ..
        })
    ));
    assert!(matches!(
        apply_continuity_color_match_rgba8(
            &valid,
            &valid,
            4,
            4,
            &ContinuityColorMatchConfig {
                skin_hue_tolerance: 0.01,
                ..cfg
            }
        ),
        Err(ShaderError::InvalidUniform {
            field: "skin_hue_tolerance",
            ..
        })
    ));
}
