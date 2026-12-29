// SPDX-License-Identifier: Apache-2.0
#![cfg(feature = "dhat-heap")]
//! Milestone 31–32 — `dhat-heap` Zero-Leak Gate across M31.1–M31.2 & M32.1–M32.4 Engines.

use capstudio_audio::{DialoguePolishConfig, polish_dialogue_mono};
use capstudio_autopilot::{HighlightSpanInput, ViralHighlightRequest, select_viral_highlights};
use capstudio_shaders::{
    BgDepthFxUniforms, ExposureOverlayMode, SplitWipeKawaseConfig,
    apply_background_depth_fx_rgba8, apply_split_wipe_kawase_rgba8,
};
use capstudio_vfx::{
    EyeLandmarkRoi, FaceRetouchConfig, FaceRoiBox, GazeMlsConfig, GazePoint2D,
    apply_face_retouch_rgba8, apply_gaze_mls_warp_rgba8, rasterize_face_roi_mask,
};

#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

fn run_m31_m32_cycle() {
    // M31.1 + M31.2
    let fg = vec![180_u8; 8 * 8 * 4];
    let bg = vec![40_u8; 8 * 8 * 4];
    let alpha = vec![200_u8; 8 * 8];
    let depth = vec![128_u8; 8 * 8];
    let _ = apply_background_depth_fx_rgba8(
        &fg,
        &bg,
        &alpha,
        &depth,
        8,
        8,
        &BgDepthFxUniforms::default(),
    );
    let mask = rasterize_face_roi_mask(8, 8, &FaceRoiBox { x: 0.1, y: 0.1, width: 0.8, height: 0.8 }, true)
        .expect("face ROI mask");
    let _ = apply_face_retouch_rgba8(&fg, &mask, 8, 8, &FaceRetouchConfig::default());

    // M32.1
    let before = vec![40_u8; 16 * 16 * 4];
    let after = vec![190_u8; 16 * 16 * 4];
    let _ = apply_split_wipe_kawase_rgba8(
        &before,
        &after,
        16,
        16,
        &SplitWipeKawaseConfig {
            kawase_passes: 2,
            overlay_mode: ExposureOverlayMode::FalseColor,
            export_mode: true,
            ..SplitWipeKawaseConfig::default()
        },
    );

    // M32.2
    let eye = vec![180_u8; 64 * 48 * 4];
    let roi = EyeLandmarkRoi {
        inner_corner: GazePoint2D { x: 16.0, y: 24.0 },
        outer_corner: GazePoint2D { x: 48.0, y: 24.0 },
        iris_center: GazePoint2D { x: 32.0, y: 24.0 },
        iris_radius_px: 5.0,
        openness: 0.8,
    };
    let _ = apply_gaze_mls_warp_rgba8(
        &eye,
        64,
        48,
        &roi,
        &GazeMlsConfig {
            target_shift_x_px: 3.0,
            strength: 0.75,
            ..GazeMlsConfig::default()
        },
    );

    // M32.3
    let pcm = vec![0.05_f32; 2_400];
    let _ = polish_dialogue_mono(&pcm, 48_000, &DialoguePolishConfig::default());

    // M32.4
    let _ = select_viral_highlights(&ViralHighlightRequest {
        candidates: vec![HighlightSpanInput {
            span_id: "h1".to_owned(),
            start_ms: 0,
            end_ms: 30_000,
            transcript_text: "Why do 3 fast cuts double retention?".to_owned(),
            acoustic_excitement: 0.88,
            shot_boundary_score: 0.82,
            pause_filler_ratio: 0.05,
        }],
        max_clips: 1,
        min_cooldown_ms: 5_000,
        target_clip_duration_ms: 30_000,
        min_clip_duration_ms: 10_000,
        max_clip_duration_ms: 90_000,
    });
}

#[test]
fn m31_and_m32_engines_have_zero_retained_heap_leaks() {
    run_m31_m32_cycle();
    std::thread::sleep(std::time::Duration::from_millis(20));

    let report_path = std::env::temp_dir().join("capstudio-dhat-m31-m32-heap.json");
    let _profiler = dhat::Profiler::builder()
        .testing()
        .file_name(report_path)
        .build();

    {
        run_m31_m32_cycle();
    }

    let stats = dhat::HeapStats::get();
    dhat::assert!(stats.total_blocks > 0);
    dhat::assert_eq!(stats.curr_blocks, 0);
    dhat::assert_eq!(stats.curr_bytes, 0);
}
