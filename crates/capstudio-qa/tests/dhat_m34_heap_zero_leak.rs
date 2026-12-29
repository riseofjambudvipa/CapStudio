// SPDX-License-Identifier: Apache-2.0
#![cfg(feature = "dhat-heap")]
//! Milestone 34 — `dhat-heap` Zero-Leak Gate across M34.1–M34.4 Broadcast QC Engines.

use capstudio_audio::{BroadcastR128GuardConfig, enforce_broadcast_r128_s1_guard};
use capstudio_interchange::{
    MasterMediaRecord, ProxyClipRecord, audit_proxy_to_master_conform,
};
use capstudio_qa::{
    PseFrameSample, analyze_broadcast_pse, audit_ebu_r103_gamut, mitigate_pse_luminance_ema,
};
use capstudio_shaders::{
    Aces2OutputConfig, DolbyVisionTrimMetadata, apply_aces2_output_rgba8,
    validate_aces2_output_wgsl, validate_dolby_vision_trim,
};

#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

fn run_m34_cycle() {
    let frames = vec![
        PseFrameSample {
            timestamp_ms: 0,
            luminance_nits: 25.0,
            red_linear: 0.2,
            green_linear: 0.2,
            blue_linear: 0.2,
            affected_area_fraction: 0.5,
        },
        PseFrameSample {
            timestamp_ms: 40,
            luminance_nits: 55.0,
            red_linear: 0.5,
            green_linear: 0.5,
            blue_linear: 0.5,
            affected_area_fraction: 0.5,
        },
    ];
    let _ = analyze_broadcast_pse(&frames);
    let _ = mitigate_pse_luminance_ema(&frames, 0.25);
    let _ = audit_ebu_r103_gamut(&[[0.5_f32, 0.5, 0.5]; 8]);
    let _ = validate_aces2_output_wgsl();
    let _ = apply_aces2_output_rgba8(
        &[180, 120, 90, 255, 220, 200, 180, 255],
        &Aces2OutputConfig {
            exposure_scale: 1.0,
            peak_nits: 1000.0,
            chroma_preserve: 0.65,
            bypass: false,
        },
    );
    let _ = validate_dolby_vision_trim(
        &DolbyVisionTrimMetadata {
            l0_target_display_id: 48,
            l1_min_pq: 0.01,
            l1_mid_pq: 0.42,
            l1_max_pq: 0.78,
            shot_duration_ms: 2_500,
            l2_l8_lift: 0.0,
            l5_margins_px: [0, 0, 0, 0],
            l6_max_cll_nits: 1000,
            l6_max_fall_nits: 400,
        },
        None,
    );
    let stereo = vec![0.1_f32; 9_600];
    let _ = enforce_broadcast_r128_s1_guard(
        &stereo,
        &BroadcastR128GuardConfig {
            sample_rate_hz: 48_000,
            max_short_term_lufs: -18.0,
            max_true_peak_dbtp: -1.0,
            auto_fix_low_band_phase: true,
        },
    );
    let _ = audit_proxy_to_master_conform(
        &[ProxyClipRecord {
            clip_id: "c1".to_owned(),
            reel_name: "A001".to_owned(),
            source_in_tc: "01:00:05:00".to_owned(),
            duration_frames: 120,
            fps_num: 24,
            fps_den: 1,
            drop_frame: false,
        }],
        &[MasterMediaRecord {
            master_uri: "raw/A001.mov".to_owned(),
            reel_name: "A001".to_owned(),
            start_tc: "01:00:00:00".to_owned(),
            total_frames: 1_000,
            fps_num: 24,
            fps_den: 1,
            drop_frame: false,
        }],
    );
}

#[test]
fn m34_engines_have_zero_retained_heap_leaks() {
    run_m34_cycle();
    std::thread::sleep(std::time::Duration::from_millis(20));

    let report_path = std::env::temp_dir().join("capstudio-dhat-m34-heap.json");
    let _profiler = dhat::Profiler::builder().testing().file_name(report_path).build();
    {
        run_m34_cycle();
    }
    let stats = dhat::HeapStats::get();
    dhat::assert!(stats.total_blocks > 0);
    dhat::assert_eq!(stats.curr_blocks, 0);
    dhat::assert_eq!(stats.curr_bytes, 0);
}
