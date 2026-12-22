// SPDX-License-Identifier: Apache-2.0

//! Feature-gated `dhat` heap-leak CI gate (`cargo test -p capstudio-qa --features dhat-heap --test heap_leak_dhat`).
//!
//! Verifies that repeated timeline, shader, and A/V sync QA cycles drop all heap allocations
//! cleanly with zero retained leak blocks (`curr_blocks == 0`).

#![cfg(feature = "dhat-heap")]

use capstudio_api::{Clip, CommandBus, RationalTime, TimelineCommand, Track, TrackKind};
use capstudio_audio::{
    BinauralPanConfig, MultibandDynamicsConfig, analyze_stereo_field,
    apply_binaural_pan_mono_to_stereo, process_multiband_dynamics_mono,
};
use capstudio_qa::{
    AvSyncTestSpec, analyze_av_sync, generate_flash_beep_signal, generate_gradient_rgba8,
    render_transition_golden_rgba8,
};
use capstudio_render::{
    AssistOverlayMode, CacheSegmentSpec, FocusPeakingConfig, ParallaxCamera25D, ParallaxLayerSpec,
    ZebraConfig, composite_parallax_25d_rgba8, plan_smart_render_cache,
    render_assist_overlay_rgba8,
};
use capstudio_shaders::camera_idt_lut::{CameraLogProfile, apply_camera_idt_lut_rgba8};
use capstudio_shaders::{
    CubeLut3D, FilmEmulationUniforms, TransitionKind, apply_film_emulation_rgba8,
};
use capstudio_timeline::TimelineEngine;
use capstudio_vfx::{SceneCutConfig, detect_scene_cuts_luma_rgba8};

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

    // 4. M19/M20 shader, render, audio, and VFX allocation cycle
    let grad = generate_gradient_rgba8(16, 16, 11).expect("grad");
    let film = apply_film_emulation_rgba8(16, 16, &grad, &FilmEmulationUniforms::default())
        .expect("film emulation");
    assert_eq!(film.len(), grad.len());

    let mut idt_buf = grad.clone();
    let lut = CubeLut3D::identity(5).expect("identity LUT");
    apply_camera_idt_lut_rgba8(&mut idt_buf, CameraLogProfile::SonySLog3, None, Some(&lut), 0.0, 1.0)
        .expect("camera IDT+LUT");

    let (overlay, _) = render_assist_overlay_rgba8(
        16,
        16,
        &grad,
        AssistOverlayMode::Zebra,
        &ZebraConfig::default(),
        &FocusPeakingConfig::default(),
    )
    .expect("assist overlay");
    assert_eq!(overlay.len(), grad.len());

    let seg = CacheSegmentSpec {
        segment_id: "s1".into(),
        start_frame: 0,
        end_frame: 30,
        content_fingerprint: "fp1".into(),
        estimated_bytes: 512,
        priority: 5,
    };
    let plan = plan_smart_render_cache(&[seg.clone()], &[seg], 1024).expect("cache plan");
    assert_eq!(plan.cache_hits.len(), 1);

    let mono = vec![0.25_f32; 1_024];
    let (dyn_out, _) =
        process_multiband_dynamics_mono(&mono, &MultibandDynamicsConfig::default())
            .expect("multiband dynamics");
    assert_eq!(dyn_out.len(), mono.len());

    let stereo = apply_binaural_pan_mono_to_stereo(&mono, &BinauralPanConfig::default())
        .expect("binaural pan");
    let _field = analyze_stereo_field(&stereo, 48_000).expect("stereo field");

    let _cuts = detect_scene_cuts_luma_rgba8(&[&grad, &film], 16, 16, &SceneCutConfig::default())
        .expect("scene cut");

    let layer = ParallaxLayerSpec {
        layer_id: "l1".into(),
        z_depth: 2.0,
        opacity: 1.0,
        width: 16,
        height: 16,
    };
    let (parallax_out, _) =
        composite_parallax_25d_rgba8(&[(&layer, &grad)], 16, 16, &ParallaxCamera25D::default())
            .expect("parallax 2.5D");
    assert_eq!(parallax_out.len(), grad.len());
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
