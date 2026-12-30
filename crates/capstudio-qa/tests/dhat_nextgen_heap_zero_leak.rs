// SPDX-License-Identifier: Apache-2.0
#![cfg(feature = "dhat-heap")]
//! `dhat-heap` Zero-Leak Gate across Next-Gen Studio Engines (3D/4D Gaussian Splatting,
//! Zero-Shot MuseTalk Lip-Sync, 4-Stem Neural Separation, and Cine Focus).

use std::f32::consts::TAU;

use capstudio_audio::neural_stem_separator::{NeuralStemConfig, NeuralStemSeparator};
use capstudio_shaders::{
    CineFocusConfig, CineFocusState, GaussianSplat3D, GaussianSplatCamera, GaussianSplatConfig,
    apply_cine_focus_rgba8, render_gaussian_splats_rgba8, validate_gaussian_splat_wgsl,
};
use capstudio_vfx::musetalk_lipsync::{
    MouthRoiBox, MuseTalkLipSyncConfig, analyze_audio_mouth_states,
    apply_musetalk_lipsync_rgba8,
};

#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

fn run_nextgen_engines_cycle() {
    let _ = validate_gaussian_splat_wgsl();

    let bg = vec![24_u8; 16 * 16 * 4];
    let splats = vec![
        GaussianSplat3D {
            position: [0.0, 0.0, 3.0],
            velocity_4d: [0.15, 0.0, 0.0],
            scale: [0.5, 0.5, 0.5],
            rotation_quat: [0.0, 0.0, 0.0, 1.0],
            opacity: 0.85,
            color_rgb: [0.9, 0.4, 0.25],
        },
        GaussianSplat3D {
            position: [0.4, -0.2, 4.2],
            velocity_4d: [-0.1, 0.05, 0.0],
            scale: [0.4, 0.4, 0.4],
            rotation_quat: [0.0, 0.0, 0.0, 1.0],
            opacity: 0.75,
            color_rgb: [0.25, 0.75, 0.9],
        },
    ];
    let _ = render_gaussian_splats_rgba8(
        &bg,
        &splats,
        &GaussianSplatCamera::default(),
        &GaussianSplatConfig {
            width: 16,
            height: 16,
            time_sec: 0.25,
            ..GaussianSplatConfig::default()
        },
    );

    let depth = vec![0.5_f32; 16 * 16];
    let mut focus_state = CineFocusState::default();
    let _ = apply_cine_focus_rgba8(
        &bg,
        &depth,
        None,
        16,
        16,
        &CineFocusConfig::default(),
        &mut focus_state,
    );

    let pcm: Vec<f32> = (0..1_600)
        .map(|i| 0.30 * (TAU * 260.0 * i as f32 / 16_000.0).sin())
        .collect();
    let lipsync_cfg = MuseTalkLipSyncConfig {
        frame_width: 16,
        frame_height: 16,
        ..MuseTalkLipSyncConfig::default()
    };
    let _ = analyze_audio_mouth_states(&pcm, &lipsync_cfg);
    let _ = apply_musetalk_lipsync_rgba8(
        &bg,
        MouthRoiBox {
            x: 4,
            y: 8,
            width: 8,
            height: 4,
        },
        &pcm[..640],
        &lipsync_cfg,
    );

    let _ = NeuralStemSeparator.separate(&pcm, &NeuralStemConfig::default());
}

#[test]
fn nextgen_engines_have_zero_heap_leaks_under_dhat() {
    // Warm up one-time lazy/global allocations before profiling.
    run_nextgen_engines_cycle();

    let profiler = dhat::Profiler::builder().testing().build();
    for _ in 0..4 {
        run_nextgen_engines_cycle();
    }
    let stats = dhat::HeapStats::get();
    drop(profiler);

    assert_eq!(
        stats.curr_blocks, 0,
        "Next-Gen studio engines leaked {} heap blocks ({} bytes)",
        stats.curr_blocks, stats.curr_bytes
    );
    assert_eq!(stats.curr_bytes, 0, "Next-Gen studio engines leaked bytes");
}
