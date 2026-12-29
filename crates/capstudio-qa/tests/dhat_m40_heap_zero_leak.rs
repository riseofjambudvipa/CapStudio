// SPDX-License-Identifier: Apache-2.0
#![cfg(feature = "dhat-heap")]
//! Milestone 40 — `dhat-heap` Zero-Leak Gate across M40.1–M40.4 Engines.

use std::f32::consts::TAU;

use capstudio_api::RationalTime;
use capstudio_audio::dubbing_isochrony::{
    DubbingIsochronyConfig, DubbingShotType, align_dubbing_isochrony,
};
use capstudio_audio::dugan_automixer::{DuganAutomixerConfig, process_dugan_automix};
use capstudio_autopilot::{
    RetentionFeatureBin, RetentionPacingConfig, analyze_retention_and_plan_repairs,
};
use capstudio_container::{
    AbrRungTarget, RateControlCodec, SceneProbePoint, SceneRateControlInput,
    plan_perceptual_abr_ladder,
};
use capstudio_qa::{ColorRange, MatrixCoefficients, evaluate_perceptual_quality_rgba8};
use capstudio_shaders::{
    TemporalDenoiseConfig, TetrahedralLut3D, TetrahedralLutConfig, apply_temporal_denoise_rgba8,
    apply_tetrahedral_lut_rgba8, validate_temporal_denoise_wgsl, validate_tetrahedral_lut_wgsl,
};
use capstudio_timeline::TimelineEngine;
use capstudio_timeline::pacing_repair_cmd::{
    PacingRepairClipSpec, PacingRepairTransaction, apply_pacing_repair_transaction,
};

#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

fn run_m40_cycle() {
    let _ = validate_temporal_denoise_wgsl();
    let _ = validate_tetrahedral_lut_wgsl();
    let frame = vec![128_u8; 8 * 8 * 4];
    let mut hist = vec![0_u8; 64];
    let _ = apply_temporal_denoise_rgba8(
        &frame,
        None,
        None,
        &mut hist,
        8,
        8,
        TemporalDenoiseConfig::default(),
    );
    let lut = TetrahedralLut3D::identity(5).expect("identity tetrahedral LUT");
    let _ = apply_tetrahedral_lut_rgba8(&frame, &lut, TetrahedralLutConfig::default());

    let pcm: Vec<f32> = (0..1_200)
        .map(|i| 0.25 * (TAU * 220.0 * i as f32 / 48_000.0).sin())
        .collect();
    let _ = process_dugan_automix(
        &[vec![0.0_f32; 1_200], pcm.clone()],
        &DuganAutomixerConfig {
            num_channels: 2,
            weights: vec![1.0, 1.0],
            ..DuganAutomixerConfig::default()
        },
    );
    let _ = align_dubbing_isochrony(
        &pcm,
        DubbingIsochronyConfig {
            target_duration_ms: 24.0,
            shot_type: DubbingShotType::CloseUp,
            ..DubbingIsochronyConfig::default()
        },
    );

    let bins = vec![
        RetentionFeatureBin {
            time_sec: 0.0,
            audio_rms_db: -18.0,
            speech_wpm: 0.0,
            secs_since_last_cut: 12.0,
            motion_entropy_01: 0.05,
            caption_cps: 0.0,
        };
        10
    ];
    let _ = analyze_retention_and_plan_repairs(&bins, &RetentionPacingConfig::default());
    let mut engine = TimelineEngine::new();
    if let (Ok(start), Ok(duration)) = (RationalTime::new(30, 30), RationalTime::new(60, 30)) {
        let _ = apply_pacing_repair_transaction(
            &mut engine,
            &PacingRepairTransaction {
                label: "dhat-m40".to_owned(),
                track_id: "v1".to_owned(),
                repair_clips: vec![PacingRepairClipSpec {
                    clip_id: "c1".to_owned(),
                    asset_ref: "a1".to_owned(),
                    start,
                    source_in: RationalTime::ZERO,
                    duration,
                }],
            },
        );
    }

    let _ = evaluate_perceptual_quality_rgba8(
        &frame,
        &frame,
        None,
        8,
        8,
        ColorRange::Full,
        MatrixCoefficients::Bt709,
    );
    let _ = plan_perceptual_abr_ladder(
        &SceneRateControlInput {
            scene_id: "dhat-s1".to_owned(),
            frame_sad_scores: vec![0.1, 0.2],
            probes: vec![
                SceneProbePoint {
                    crf: 20.0,
                    quality_score: 85.0,
                    bitrate_bps: 10_000_000.0,
                },
                SceneProbePoint {
                    crf: 32.0,
                    quality_score: 70.0,
                    bitrate_bps: 4_000_000.0,
                },
            ],
        },
        RateControlCodec::Av1,
        &[AbrRungTarget {
            label: "1080p".to_owned(),
            target_quality: 78.0,
            vbv_max_bps: 8_000_000.0,
        }],
    );
}

#[test]
fn dhat_m40_heap_zero_leak() {
    let _profiler = dhat::Profiler::builder().testing().build();
    run_m40_cycle();
    let stats = dhat::HeapStats::get();
    assert!(stats.total_blocks > 0, "expected real heap allocations");
    assert_eq!(stats.curr_blocks, 0, "heap leak detected: {} retained blocks", stats.curr_blocks);
    assert_eq!(stats.curr_bytes, 0, "heap leak detected: {} retained bytes", stats.curr_bytes);
}
