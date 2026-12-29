// SPDX-License-Identifier: Apache-2.0
//! End-to-end positive and negative tests for CineFocus (temporal depth stabilization,
//! physical CoC rack-focus bokeh, 3x3 Sobel depth-normal relighting, and Naga WGSL).

use capstudio_shaders::{
    CineFocusConfig, CineFocusSpecularModel, CineFocusState, CineFocusUniforms,
    MOBILE_CINE_FOCUS_VRAM_CAP_BYTES, apply_cine_focus_rgba8, cine_focus_vram_bytes,
    validate_cine_focus_wgsl,
};

#[test]
fn cine_focus_wgsl_validates_in_naga_and_uniform_is_96_bytes() {
    validate_cine_focus_wgsl().expect("cine_focus.wgsl must pass Naga WebGPU baseline");
    assert_eq!(std::mem::size_of::<CineFocusUniforms>(), 96);
    assert!(cine_focus_vram_bytes(1920, 1080) <= MOBILE_CINE_FOCUS_VRAM_CAP_BYTES);
}

#[test]
fn cine_focus_zero_lsb_bypass_preserves_exact_bytes() {
    let w = 16u32;
    let h = 16u32;
    let frame: Vec<u8> = (0..(w * h * 4) as usize)
        .map(|i| ((i * 37 + 13) % 256) as u8)
        .collect();
    let depth = vec![0.45_f32; (w * h) as usize];
    let mut state = CineFocusState::new();

    // Case 1: explicit bypass flag
    let cfg_flag = CineFocusConfig {
        bypass: true,
        ..CineFocusConfig::default()
    };
    let (out1, rep1) =
        apply_cine_focus_rgba8(&frame, &depth, None, w, h, &cfg_flag, &mut state)
            .expect("explicit bypass");
    assert!(rep1.bypassed_zero_lsb);
    assert_eq!(out1, frame);

    // Case 2: infinite DoF (f/32) + relight_intensity == 0.0
    let cfg_inf = CineFocusConfig {
        aperture_fstop: 32.0,
        relight_intensity: 0.0,
        ..CineFocusConfig::default()
    };
    let (out2, rep2) =
        apply_cine_focus_rgba8(&frame, &depth, None, w, h, &cfg_inf, &mut state)
            .expect("infinite dof + zero relight bypass");
    assert!(rep2.bypassed_zero_lsb);
    assert_eq!(out2, frame);
}

#[test]
fn cine_focus_bokeh_blurs_background_and_keeps_foreground_sharp() {
    let w = 32u32;
    let h = 16u32;
    let mut frame = vec![0u8; (w * h * 4) as usize];
    let mut depth = vec![0.0_f32; (w * h) as usize];
    // High-frequency checkerboard across entire image; left half is foreground (z=0.2),
    // right half is far background (z=0.95).
    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) as usize;
            let checker = if (x + y) % 2 == 0 { 240u8 } else { 20u8 };
            frame[idx * 4] = checker;
            frame[idx * 4 + 1] = checker;
            frame[idx * 4 + 2] = checker;
            frame[idx * 4 + 3] = 255;
            depth[idx] = if x < w / 2 { 0.20 } else { 0.95 };
        }
    }

    let cfg = CineFocusConfig {
        focus_depth: 0.20,
        aperture_fstop: 1.4,
        focal_length_mm: 85.0,
        max_coc_px: 6.0,
        relight_intensity: 0.0,
        ..CineFocusConfig::default()
    };
    let mut state = CineFocusState::new();
    let (out, rep) =
        apply_cine_focus_rgba8(&frame, &depth, None, w, h, &cfg, &mut state).expect("bokeh run");
    assert!(!rep.bypassed_zero_lsb);
    assert!(rep.mean_coc_px > 0.5);

    // Measure contrast (abs diff between adjacent pixels) on interior foreground vs background.
    let fg_contrast: u32 = (4..12)
        .map(|x| {
            let a = out[(8 * w + x) as usize * 4];
            let b = out[(8 * w + x + 1) as usize * 4];
            a.abs_diff(b) as u32
        })
        .sum();
    let bg_contrast: u32 = (20..28)
        .map(|x| {
            let a = out[(8 * w + x) as usize * 4];
            let b = out[(8 * w + x + 1) as usize * 4];
            a.abs_diff(b) as u32
        })
        .sum();
    assert!(
        fg_contrast > bg_contrast * 2,
        "foreground contrast ({fg_contrast}) should stay much sharper than blurred background ({bg_contrast})"
    );
}

#[test]
fn cine_focus_temporal_ema_smooths_jitter_and_resets_on_scene_cut() {
    let w = 16u32;
    let h = 16u32;
    let frame = vec![128u8; (w * h * 4) as usize];
    let depth_f0 = vec![0.50_f32; (w * h) as usize];
    let depth_f1 = vec![0.55_f32; (w * h) as usize]; // small jitter within occlusion_thresh=0.12
    let mut state = CineFocusState::new();
    let cfg = CineFocusConfig {
        depth_ema_alpha: 0.25,
        occlusion_thresh: 0.12,
        ..CineFocusConfig::default()
    };

    let (_, rep0) =
        apply_cine_focus_rgba8(&frame, &depth_f0, None, w, h, &cfg, &mut state).expect("f0");
    assert_eq!(rep0.occluded_pixels, 0);

    let (_, rep1) =
        apply_cine_focus_rgba8(&frame, &depth_f1, None, w, h, &cfg, &mut state).expect("f1");
    assert_eq!(rep1.occluded_pixels, 0);
    assert!(rep1.mean_depth_delta > 0.02, "EMA should damp depth jitter");

    // Hard scene cut reset
    let cfg_cut = CineFocusConfig {
        scene_cut_reset: true,
        ..cfg
    };
    let (_, rep_cut) =
        apply_cine_focus_rgba8(&frame, &depth_f1, None, w, h, &cfg_cut, &mut state).expect("cut");
    assert_eq!(rep_cut.occluded_pixels, (w * h) as usize);
    assert_eq!(rep_cut.mean_depth_delta, 0.0);
}

#[test]
fn cine_focus_relighting_supports_ggx_and_blinn_phong() {
    let w = 16u32;
    let h = 16u32;
    let frame = vec![140u8; (w * h * 4) as usize];
    // Sloped depth ramp across X so Sobel normals tilt horizontally.
    let mut depth = vec![0.0_f32; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            depth[(y * w + x) as usize] = x as f32 / (w - 1) as f32;
        }
    }

    for model in [
        CineFocusSpecularModel::Ggx,
        CineFocusSpecularModel::BlinnPhong,
    ] {
        let cfg = CineFocusConfig {
            aperture_fstop: 32.0,
            max_coc_px: 0.0,
            relight_intensity: 1.0,
            specular_model: model,
            light_dir: [0.8, 0.0, 0.6],
            ..CineFocusConfig::default()
        };
        let mut state = CineFocusState::new();
        let (out, rep) =
            apply_cine_focus_rgba8(&frame, &depth, None, w, h, &cfg, &mut state).expect("relight");
        assert!(!rep.bypassed_zero_lsb);
        assert_ne!(out, frame, "relighting must modulate linear luminance");
    }
}

#[test]
fn cine_focus_rejects_invalid_inputs_fail_closed() {
    let w = 8u32;
    let h = 8u32;
    let frame = vec![128u8; (w * h * 4) as usize];
    let depth = vec![0.5_f32; (w * h) as usize];
    let mut state = CineFocusState::new();

    // NaN focus_depth
    let bad_nan = CineFocusConfig {
        focus_depth: f32::NAN,
        ..CineFocusConfig::default()
    };
    assert!(apply_cine_focus_rgba8(&frame, &depth, None, w, h, &bad_nan, &mut state).is_err());

    // Zero light_dir
    let bad_dir = CineFocusConfig {
        light_dir: [0.0, 0.0, 0.0],
        ..CineFocusConfig::default()
    };
    assert!(apply_cine_focus_rgba8(&frame, &depth, None, w, h, &bad_dir, &mut state).is_err());

    // Non-finite depth buffer
    let mut bad_depth = depth.clone();
    bad_depth[3] = f32::INFINITY;
    assert!(
        apply_cine_focus_rgba8(&frame, &bad_depth, None, w, h, &CineFocusConfig::default(), &mut state)
            .is_err()
    );

    // Oversized dimensions
    assert!(
        apply_cine_focus_rgba8(&frame, &depth, None, 8192, 8, &CineFocusConfig::default(), &mut state)
            .is_err()
    );
}
