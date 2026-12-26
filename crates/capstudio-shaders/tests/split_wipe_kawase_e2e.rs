// SPDX-License-Identifier: Apache-2.0

use capstudio_shaders::{
    ExposureOverlayMode, SplitWipeKawaseConfig, apply_split_wipe_kawase_rgba8,
    validate_split_wipe_kawase_wgsl,
};

#[test]
fn split_wipe_kawase_wgsl_validates_in_naga() {
    validate_split_wipe_kawase_wgsl().expect("naga validation must pass");
}

#[test]
fn bypass_returns_bit_exact_zero_lsb_identity() {
    let before: Vec<u8> = (0..16 * 16 * 4).map(|i| ((i * 37) % 256) as u8).collect();
    let after = vec![200_u8; before.len()];
    let cfg = SplitWipeKawaseConfig {
        bypass: true,
        kawase_passes: 3,
        overlay_mode: ExposureOverlayMode::FalseColor,
        ..SplitWipeKawaseConfig::default()
    };
    let (out, rep) = apply_split_wipe_kawase_rgba8(&before, &after, 16, 16, &cfg)
        .expect("bypass must succeed");
    assert!(rep.bit_exact_bypass);
    assert_eq!(out, before, "0-LSB bit-exact identity violated");
}

#[test]
fn split_wipe_export_mode_suppresses_overlays_and_dual_kawase_smooths_impulse() {
    let (w, h) = (16_u32, 16_u32);
    let before = vec![20_u8; (w * h * 4) as usize];
    let mut after = vec![40_u8; (w * h * 4) as usize];
    // Bright specular impulse in the right half (After side).
    let idx = (8 * 16 + 12) * 4;
    after[idx] = 255;
    after[idx + 1] = 255;
    after[idx + 2] = 255;

    let preview_cfg = SplitWipeKawaseConfig {
        wipe_pos_x: 0.5,
        kawase_passes: 2,
        kawase_offset_px: 1.0,
        overlay_mode: ExposureOverlayMode::FalseColor,
        export_mode: false,
        ..SplitWipeKawaseConfig::default()
    };
    let (prev_out, prev_rep) =
        apply_split_wipe_kawase_rgba8(&before, &after, w, h, &preview_cfg).expect("preview ok");
    assert!(!prev_rep.export_overlay_suppressed);
    assert!((prev_rep.after_side_ratio - 0.5).abs() < 0.15);

    let export_cfg = SplitWipeKawaseConfig {
        export_mode: true,
        ..preview_cfg
    };
    let (exp_out, exp_rep) =
        apply_split_wipe_kawase_rgba8(&before, &after, w, h, &export_cfg).expect("export ok");
    assert!(exp_rep.export_overlay_suppressed);
    assert_ne!(prev_out, exp_out, "export mode must strip preview false-color overlay");
    // Dual-Kawase blur must diffuse peak below 255 while keeping left side = before (20).
    assert!(exp_out[idx] < 240);
    assert_eq!(exp_out[0], 20);
}

#[test]
fn invalid_configs_fail_closed() {
    let buf = vec![0_u8; 64];
    let bad = SplitWipeKawaseConfig {
        kawase_passes: 9,
        ..SplitWipeKawaseConfig::default()
    };
    assert!(apply_split_wipe_kawase_rgba8(&buf, &buf, 4, 4, &bad).is_err());
    assert!(
        apply_split_wipe_kawase_rgba8(&buf, &buf, 0, 4, &SplitWipeKawaseConfig::default()).is_err()
    );
}
