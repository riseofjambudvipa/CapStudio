// SPDX-License-Identifier: Apache-2.0

//! Milestone 33.4 E2E tests — Temporal Deflicker & Rounded-Rect PiP Drop Shadow.

use capstudio_shaders::{
    DeflickerPipConfig, apply_deflicker_pip_rgba8, approx_erf, compute_deflicker_gains,
    sd_rounded_box, validate_deflicker_pip_wgsl,
};

#[test]
fn deflicker_pip_wgsl_sdf_erf_and_bypass_proof() {
    validate_deflicker_pip_wgsl().expect("naga wgsl validation");

    let d = sd_rounded_box(100.0, 60.0, 100.0, 60.0, 16.0);
    assert!((d - 6.627_417).abs() < 1e-3, "sd={d}");
    let e = approx_erf(1.0);
    assert!((e - 0.842_307).abs() < 1e-3, "erf(1.0)={e}");

    let luma = vec![0.40, 0.55, 0.42, 0.45, 0.90, 0.88];
    let (gains, cut_reset) = compute_deflicker_gains(&luma, 0.75, 0.35).expect("gains");
    assert!(cut_reset);
    assert_eq!(gains.len(), luma.len());
    for g in &gains {
        assert!(*g >= 0.7 && *g <= 1.4, "gain out of clamp: {g}");
    }
    assert!((gains[4] - 1.0).abs() < 1e-4, "scene cut gain={}", gains[4]);

    // 0-LSB identity bypass when enabled == false
    let bg: Vec<u8> = (0..(16 * 16 * 4)).map(|i| (i % 251) as u8).collect();
    let pip: Vec<u8> = vec![200_u8; 16 * 16 * 4];
    let bypass_cfg = DeflickerPipConfig { enabled: false, ..DeflickerPipConfig::default() };
    let bypass_rep =
        apply_deflicker_pip_rgba8(&bg, &pip, 16, 16, &luma, &bypass_cfg).expect("bypass");
    assert_eq!(bypass_rep.rgba8, bg);

    // Active deflicker + PiP drop shadow
    let active_cfg = DeflickerPipConfig {
        enabled: true,
        corner_radius: 4.0,
        shadow_sigma: 2.0,
        shadow_alpha: 0.5,
        ..DeflickerPipConfig::default()
    };
    let active_rep =
        apply_deflicker_pip_rgba8(&bg, &pip, 16, 16, &luma, &active_cfg).expect("active");
    assert!(active_rep.wgsl_valid);
    assert_eq!(active_rep.output_bytes, bg.len());
}
