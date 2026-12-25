// SPDX-License-Identifier: Apache-2.0

use capstudio_shaders::{
    apply_viral_fx_pack_rgba8, validate_viral_fx_pack_wgsl, ViralFxPackConfig, ViralFxPreset,
};

fn checkerboard_frame(w: u32, h: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let hi = ((x / 4) + (y / 4)) % 2 == 0;
            if hi {
                out.extend_from_slice(&[220, 180, 90, 255]);
            } else {
                out.extend_from_slice(&[35, 55, 110, 255]);
            }
        }
    }
    out
}

#[test]
fn viral_fx_pack_wgsl_passes_strict_naga_validation() {
    validate_viral_fx_pack_wgsl().expect("naga validation must pass");
}

#[test]
fn identity_config_is_zero_lsb_byte_exact() {
    let src = checkerboard_frame(32, 32);
    let cfg = ViralFxPackConfig::default();
    let (out, rep) = apply_viral_fx_pack_rgba8(32, 32, &src, &cfg).expect("identity pass");
    assert!(rep.identity_bypass);
    assert_eq!(rep.active_effect_count, 0);
    assert_eq!(rep.mean_abs_delta_rgb, 0.0);
    assert_eq!(out, src);
}

#[test]
fn all_named_viral_presets_execute_deterministically_and_modify_pixels() {
    let src = checkerboard_frame(32, 32);
    let presets = [
        ViralFxPreset::VhsRetro,
        ViralFxPreset::CyberGlitch,
        ViralFxPreset::HandheldTrauma,
        ViralFxPreset::NeonSynthwave,
        ViralFxPreset::DreamyOrton,
        ViralFxPreset::PrismKaleida,
        ViralFxPreset::MosaicCensor,
        ViralFxPreset::DuotoneComic,
    ];
    for preset in presets {
        let cfg = ViralFxPackConfig::from_preset(preset, 1.25);
        let (out1, rep1) = apply_viral_fx_pack_rgba8(32, 32, &src, &cfg).expect("preset run 1");
        let (out2, _) = apply_viral_fx_pack_rgba8(32, 32, &src, &cfg).expect("preset run 2");
        assert!(!rep1.identity_bypass, "preset {preset:?} must not bypass");
        assert!(rep1.active_effect_count >= 1);
        assert!(rep1.mean_abs_delta_rgb > 0.5, "preset {preset:?} must visibly affect pixels");
        assert_eq!(out1, out2, "preset {preset:?} must be bit-deterministic");
    }
}

#[test]
fn rejects_invalid_kaleidoscope_and_nan_params() {
    let src = checkerboard_frame(16, 16);
    let bad = ViralFxPackConfig {
        kaleidoscope_sectors: 1,
        ..ViralFxPackConfig::default()
    };
    assert!(apply_viral_fx_pack_rgba8(16, 16, &src, &bad).is_err());

    let bad_nan = ViralFxPackConfig {
        vhs_amount: f32::NAN,
        ..ViralFxPackConfig::default()
    };
    assert!(apply_viral_fx_pack_rgba8(16, 16, &src, &bad_nan).is_err());
}
