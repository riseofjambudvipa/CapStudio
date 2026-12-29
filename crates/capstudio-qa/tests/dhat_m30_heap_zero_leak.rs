// SPDX-License-Identifier: Apache-2.0
#![cfg(feature = "dhat-heap")]
//! Milestone 30.5 — `dhat-heap` Zero-Leak Gate across M30.1–M30.4 Engines.

use capstudio_api::RationalTime;
use capstudio_audio::{
    SRollFoleyConfig, SRollFoleyEvent, SRollFoleyEventKind, VoiceFxConfig, VoiceFxPreset,
    apply_voice_fx_mono, render_sroll_foley_mono,
};
use capstudio_shaders::{
    ProTransitionKind, ProTransitionUniforms, eval_pro_transition_rgba8,
};
use capstudio_templates::{NormalizedRect, clamp_rect_to_vroll_safe_zone};
use capstudio_timeline::{ShutterBlurConfig, SpeedRampEngine, SpeedRampPreset};

#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

fn run_m30_cycle() {
    let a = vec![200u8; 8 * 8 * 4];
    let b = vec![40u8; 8 * 8 * 4];
    let u = ProTransitionUniforms::default();
    let _ = eval_pro_transition_rgba8(ProTransitionKind::InkBleed, &a, &b, 8, 8, &u);

    let dur = RationalTime::new(2000, 1000).expect("valid rational duration");
    let eng = SpeedRampEngine::from_preset(
        SpeedRampPreset::Boomerang,
        dur,
        ShutterBlurConfig::default(),
    )
    .expect("boomerang speed ramp preset");
    let _ = eng.sample_curve(17);

    let _ = clamp_rect_to_vroll_safe_zone(NormalizedRect { x: 0.08, y: 0.72, w: 0.84, h: 0.16 });

    let pcm = vec![0.25_f32; 1024];
    let _ = apply_voice_fx_mono(&pcm, VoiceFxConfig { preset: VoiceFxPreset::DeepPitch, ..Default::default() });
    let _ = render_sroll_foley_mono(
        &[SRollFoleyEvent { timestamp_ms: 50, kind: SRollFoleyEventKind::Click, duration_ms: 8, gain_offset_db: 0.0 }],
        &SRollFoleyConfig { duration_ms: 250, ..Default::default() },
    );
}

#[test]
fn m30_engines_have_zero_retained_heap_leaks() {
    run_m30_cycle();
    std::thread::sleep(std::time::Duration::from_millis(20));

    let report_path = std::env::temp_dir().join("capstudio-dhat-m30-heap.json");
    let _profiler = dhat::Profiler::builder()
        .testing()
        .file_name(report_path)
        .build();

    {
        run_m30_cycle();
    }

    let stats = dhat::HeapStats::get();
    dhat::assert!(stats.total_blocks > 0);
    dhat::assert_eq!(stats.curr_blocks, 0);
    dhat::assert_eq!(stats.curr_bytes, 0);
}
