// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_shaders::{
    CineFocusRackConfig, CineFocusRackKeyframe, MOBILE_CINE_FOCUS_VRAM_CAP_BYTES,
    evaluate_cine_focus_rack, validate_cine_focus_depth_license,
};

#[test]
fn cine_focus_rack_pull_interpolates_smoothly_and_validates_wgsl() {
    let mut cfg = CineFocusRackConfig::default();
    cfg.keyframes[1].scene_cut_reset = true;
    let report = evaluate_cine_focus_rack(&cfg).expect("valid Apache-2.0 rack pull");
    assert_eq!(report.samples.len(), 12);
    assert!(report.wgsl_validated);
    assert!(report.vram_within_mobile_cap);
    assert!(report.vram_bytes <= MOBILE_CINE_FOCUS_VRAM_CAP_BYTES);
    assert!(!report.all_frames_zero_lsb_bypass);
    assert_eq!(report.scene_cut_resets, 1);
    assert!((report.samples[0].focus_depth - 0.25).abs() < 1e-4);
    assert!((report.samples[11].focus_depth - 0.78).abs() < 1e-4);
    assert!(report.samples[0].background_coc_px > report.samples[11].background_coc_px);
    for s in &report.samples {
        let norm = (s.light_dir[0].powi(2) + s.light_dir[1].powi(2) + s.light_dir[2].powi(2)).sqrt();
        assert!((norm - 1.0).abs() < 1e-4);
    }
}

#[test]
fn cine_focus_rack_enforces_zero_lsb_bypass_when_requested() {
    let cfg = CineFocusRackConfig {
        bypass: true,
        frame_count: 6,
        ..Default::default()
    };
    let report = evaluate_cine_focus_rack(&cfg).expect("bypass rack pull");
    assert!(report.all_frames_zero_lsb_bypass);
    assert!(report.samples.iter().all(|s| s.zero_lsb_bypass && s.background_coc_px == 0.0));
}

#[test]
fn cine_focus_rack_firewall_blocks_noncommercial_variants_and_homoglyphs() {
    assert!(validate_cine_focus_depth_license("video-depth-anything-small-int8", "Apache-2.0").is_ok());
    assert!(validate_cine_focus_depth_license("depth-anything-v2-large-int8", "Apache-2.0").is_err());
    assert!(validate_cine_focus_depth_license("depth_anything_v2_base", "Apache-2.0").is_err());
    assert!(validate_cine_focus_depth_license("video-depth-anything-small-int8", "CC-BY-NC-4.0").is_err());
    assert!(validate_cine_focus_depth_license("video-depth-anything-small-int8", "GPL-3.0").is_err());
    assert!(validate_cine_focus_depth_license("vid\u{0435}o-depth-anything-small", "Apache-2.0").is_err());

    let bad_vram = CineFocusRackConfig {
        width: 4096,
        height: 4096,
        ..Default::default()
    };
    assert!(evaluate_cine_focus_rack(&bad_vram).is_err());

    let non_monotonic = CineFocusRackConfig {
        keyframes: vec![
        CineFocusRackKeyframe {
            time_ms: 200,
            focus_depth: 0.2,
            aperture_fstop: 2.0,
            light_azimuth_deg: 20.0,
            relight_intensity: 0.5,
            scene_cut_reset: false,
        },
        CineFocusRackKeyframe {
            time_ms: 200,
            focus_depth: 0.8,
            aperture_fstop: 2.8,
            light_azimuth_deg: 90.0,
            relight_intensity: 0.5,
            scene_cut_reset: false,
        },
        ],
        ..Default::default()
    };
    assert!(evaluate_cine_focus_rack(&non_monotonic).is_err());
}
