// SPDX-License-Identifier: Apache-2.0

//! Feature-gated `dhat` heap-leak CI gate (`cargo test -p capstudio-qa --features dhat-heap --test heap_leak_dhat`).
//!
//! Verifies that repeated timeline, shader, and A/V sync QA cycles drop all heap allocations
//! cleanly with zero retained leak blocks (`curr_blocks == 0`).

#![cfg(feature = "dhat-heap")]

use capstudio_api::{Clip, CommandBus, RationalTime, TimelineCommand, Track, TrackKind};
use capstudio_qa::{
    AvSyncTestSpec, analyze_av_sync, generate_flash_beep_signal, render_transition_golden_rgba8,
};
use capstudio_shaders::TransitionKind;
use capstudio_timeline::TimelineEngine;

#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

fn run_engine_cycle() {
    // 1. Timeline add/undo/redo cycle
    let mut engine = TimelineEngine::new();
    engine
        .execute(TimelineCommand::AddTrack(Track {
            id: "v1".into(),
            name: "Video 1".into(),
            kind: TrackKind::Video,
        }))
        .expect("add track");
    let zero = RationalTime::new(0, 1).expect("zero");
    for i in 0..8_i64 {
        let start = RationalTime::new(i * 1001, 30_000).expect("start");
        let dur = RationalTime::new(1001, 30_000).expect("dur");
        engine
            .execute(TimelineCommand::AddClip(Clip {
                id: format!("c{i}"),
                track_id: "v1".into(),
                asset_ref: "asset://clip.mp4".into(),
                start,
                duration: dur,
                source_in: zero,
            }))
            .expect("add clip");
    }
    for _ in 0..8 {
        engine.execute(TimelineCommand::Undo).expect("undo");
    }
    for _ in 0..8 {
        engine.execute(TimelineCommand::Redo).expect("redo");
    }

    // 2. WGSL transition render pass
    let frame = render_transition_golden_rgba8(TransitionKind::Crossfade, 0.5, 32, 32)
        .expect("render transition");
    assert_eq!(frame.len(), 32 * 32 * 4);

    // 3. Synthetic flash + 1 kHz beep A/V sync pass
    let spec = AvSyncTestSpec {
        duration_secs: 4.0,
        pulse_count: 3,
        ..AvSyncTestSpec::default()
    };
    let sig = generate_flash_beep_signal(spec, 0.0, 0.0).expect("gen signal");
    let report = analyze_av_sync(spec, &sig.video_luma_frames, &sig.audio_mono_pcm)
        .expect("analyze sync");
    assert!(report.passed);
}

#[test]
fn core_engine_cycles_have_zero_heap_leaks() {
    // Warm up one-time runtime/thread-local caches before profiling begins.
    run_engine_cycle();

    let report_path = std::env::temp_dir().join("capstudio-dhat-heap.json");
    let _profiler = dhat::Profiler::builder()
        .testing()
        .file_name(report_path)
        .build();

    run_engine_cycle();

    let stats = dhat::HeapStats::get();
    dhat::assert_eq!(stats.curr_blocks, 0);
    dhat::assert_eq!(stats.curr_bytes, 0);
}
