// SPDX-License-Identifier: Apache-2.0
#![cfg(feature = "dhat-heap")]
//! Milestone 33 — `dhat-heap` Zero-Leak Gate across M33.1–M33.4 Engines.

use capstudio_autopilot::{
    BatchRepurposeRequest, HighlightSpanInput, RepurposeAspect, SubjectTrackSample,
    plan_batch_repurpose,
};
use capstudio_interchange::{
    Mp4Chapter, TtmlCue, TtmlDocument, decode_mp4_chpl_box, emit_ttml_imsc11, encode_mp4_chpl_box,
    encode_tx3g_sample_entry, validate_ttml_imsc11,
};
use capstudio_shaders::{
    DeflickerPipConfig, apply_deflicker_pip_rgba8, validate_deflicker_pip_wgsl,
};
use capstudio_templates::{
    KineticGraphicKind, KineticMotionRequest, SpringConfig, evaluate_kinetic_motion,
};

#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

fn run_m33_cycle() {
    let _ = evaluate_kinetic_motion(&KineticMotionRequest {
        kind: KineticGraphicKind::SafeLowerThird,
        spring: SpringConfig {
            mass: 1.0,
            stiffness: 100.0,
            damping: 4.0,
            initial_pos: 0.0,
            initial_vel: 0.0,
            target: 1.0,
            ..SpringConfig::default()
        },
        time_sec: 0.25,
        fps: 60.0,
        shutter_angle_deg: 180.0,
        shutter_phase_deg: -90.0,
        blur_samples: 8,
        counter_target: 100.0,
    });

    let xml = emit_ttml_imsc11(&TtmlDocument {
        language: "en".to_owned(),
        cues: vec![TtmlCue {
            begin_ms: 0,
            end_ms: 2_500,
            text: "Broadcast TTML".to_owned(),
            region: "bottom".to_owned(),
        }],
    })
    .expect("emit TTML IMSC 1.1");
    let _ = validate_ttml_imsc11(&xml);
    let chpl = encode_mp4_chpl_box(&[
        Mp4Chapter { start_ms: 0, title: "Intro".to_owned() },
        Mp4Chapter { start_ms: 12_500, title: "Main".to_owned() },
    ])
    .expect("encode MP4 chpl box");
    let _ = decode_mp4_chpl_box(&chpl);
    let _ = encode_tx3g_sample_entry("Inter", 24, 1080, 120);

    let _ = plan_batch_repurpose(&BatchRepurposeRequest {
        source_width: 1920,
        source_height: 1080,
        target_aspects: vec![RepurposeAspect::Vertical9x16, RepurposeAspect::Square1x1],
        highlight_spans: vec![HighlightSpanInput {
            span_id: "h1".to_owned(),
            start_ms: 0,
            end_ms: 25_000,
            transcript_text: "Why creators love automated batch repurpose!".to_owned(),
            acoustic_excitement: 0.90,
            shot_boundary_score: 0.80,
            pause_filler_ratio: 0.04,
        }],
        subject_track: vec![
            SubjectTrackSample { time_ms: 0, subject_x: 0.3, subject_y: 0.45, is_shot_cut: false },
            SubjectTrackSample { time_ms: 10_000, subject_x: 0.7, subject_y: 0.5, is_shot_cut: true },
        ],
        max_clips: 1,
        cooldown_ms: 4_000,
        smoothing_alpha: 0.35,
    });

    let _ = validate_deflicker_pip_wgsl();
    let bg = vec![90_u8; 16 * 16 * 4];
    let pip = vec![200_u8; 16 * 16 * 4];
    let _ = apply_deflicker_pip_rgba8(
        &bg,
        &pip,
        16,
        16,
        &[0.40, 0.52, 0.44, 0.90],
        &DeflickerPipConfig::default(),
    );
}

#[test]
fn m33_engines_have_zero_retained_heap_leaks() {
    run_m33_cycle();
    std::thread::sleep(std::time::Duration::from_millis(20));

    let report_path = std::env::temp_dir().join("capstudio-dhat-m33-heap.json");
    let _profiler = dhat::Profiler::builder()
        .testing()
        .file_name(report_path)
        .build();

    {
        run_m33_cycle();
    }

    let stats = dhat::HeapStats::get();
    dhat::assert!(stats.total_blocks > 0);
    dhat::assert_eq!(stats.curr_blocks, 0);
    dhat::assert_eq!(stats.curr_bytes, 0);
}
