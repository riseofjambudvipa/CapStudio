// SPDX-License-Identifier: Apache-2.0
#![cfg(feature = "dhat-heap")]
//! Milestone 39 — `dhat-heap` Zero-Leak Gate across M39.1–M39.4 Engines.

use std::f32::consts::TAU;

use capstudio_audio::{SpectralVoiceMasterConfig, process_spectral_voice_master};
use capstudio_autopilot::{PodcastCamConfig, SpeakerEnergyFrame, plan_podcast_multicam};
use capstudio_c2pa::{C2PA_JUMBF_SUPERBOX_UUID, C2paManifestNode, verify_c2pa_edit_lineage};
use capstudio_code2video::{
    build_lipsync_timeline, sample_lipsync_at, text_to_grapheme_cues,
};
use capstudio_plugin_wasm::{
    WitAbiVersion, audit_zero_ambient_authority, negotiate_wit_abi,
    validate_checked_pcm_buffer, validate_checked_rgba_buffer,
};
use capstudio_publish::{
    AbrLadderRung, CicpColorTag, DeliveryAuditInput, DeliveryPlatform2026, audit_delivery_2026,
};
use capstudio_shaders::{
    FilmHalationOpticsConfig, apply_film_halation_optics_rgba8, validate_film_halation_optics_wgsl,
};
use capstudio_vfx::{
    AffineTransform2D, RollingShutterConfig, rectify_rolling_shutter_scanlines,
    warp_rgba8_with_bypass,
};

#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

fn run_m39_cycle() {
    let skews: Vec<f64> = (0..10).map(|i| (i as f64 - 4.5) * 0.3).collect();
    let _ = rectify_rolling_shutter_scanlines(
        16,
        16,
        &skews,
        &[AffineTransform2D::identity()],
        &RollingShutterConfig::default(),
    );
    let src = vec![128u8; 16 * 16 * 4];
    let _ = warp_rgba8_with_bypass(&src, 16, 16, 1.0, false);
    let _ = validate_film_halation_optics_wgsl();
    let _ = apply_film_halation_optics_rgba8(
        &src,
        16,
        16,
        &FilmHalationOpticsConfig {
            halation_strength: 0.25,
            grain_amp: 0.01,
            frame_seed: 7,
            ..FilmHalationOpticsConfig::default()
        },
    );

    let frames: Vec<SpeakerEnergyFrame> = (0..20u64)
        .map(|i| SpeakerEnergyFrame {
            time_ms: i * 50,
            speaker_db: if i < 10 { vec![-20.0, -60.0] } else { vec![-60.0, -18.0] },
        })
        .collect();
    let _ = plan_podcast_multicam(
        &frames,
        &PodcastCamConfig {
            frame_step_ms: 50,
            attack_ms: 100,
            hangover_ms: 100,
            min_shot_duration_ms: 300,
            ..PodcastCamConfig::default()
        },
    );
    let cues = text_to_grapheme_cues("hello world", 800);
    let tl = build_lipsync_timeline(&cues, 20).expect("build lipsync timeline");
    let _ = sample_lipsync_at(&tl, 250);

    let pcm: Vec<f32> = (0..1_024)
        .map(|i| (TAU * 440.0 * i as f32 / 48_000.0).sin() * 0.1)
        .collect();
    let _ = process_spectral_voice_master(&pcm, &SpectralVoiceMasterConfig::default());

    let _ = verify_c2pa_edit_lineage(&[C2paManifestNode {
        instance_id: "urn:uuid:dhat-m39".to_owned(),
        label: "c2pa".to_owned(),
        jumbf_uuid: C2PA_JUMBF_SUPERBOX_UUID,
        first_action: "c2pa.created".to_owned(),
        ingredient_ids: Vec::new(),
        assertions: vec!["c2pa.hash.bmff.v3".to_owned()],
        payload_sha256_hex: "a".repeat(64),
        expected_sha256_hex: "a".repeat(64),
        parent_instance_id: None,
        trust_anchor_verified: true,
    }]);
    let _ = negotiate_wit_abi(
        WitAbiVersion { major: 1, minor: 3, patch: 0 },
        WitAbiVersion { major: 1, minor: 2, patch: 0 },
    );
    let _ = audit_zero_ambient_authority(&["capstudio:host/metrics"]);
    let _ = validate_checked_rgba_buffer(8, 8, 4, 256, 1_024);
    let _ = validate_checked_pcm_buffer(2, 64, 128, 1_024);
    let _ = audit_delivery_2026(&DeliveryAuditInput {
        platform: DeliveryPlatform2026::YouTube4kHdr,
        codec: "hevc".to_owned(),
        container_moov_first: true,
        has_edit_lists: false,
        file_size_bytes: 1024 * 1024,
        cicp: CicpColorTag {
            primaries: 9,
            transfer: 16,
            matrix: 9,
            bit_depth: 10,
            full_range: false,
        },
        integrated_lufs: -14.0,
        true_peak_dbtp: -1.5,
        ladder: vec![AbrLadderRung {
            width: 3840,
            height: 2160,
            fps: 60.0,
            declared_avg_bps: 20_000_000,
            measured_avg_bps: 20_000_000,
            measured_peak_bps: 30_000_000,
            keyframe_interval_sec: 2.0,
            segment_duration_sec: 2.0,
        }],
    });
}

#[test]
fn m39_engines_have_zero_retained_heap_leaks() {
    run_m39_cycle();
    std::thread::sleep(std::time::Duration::from_millis(20));

    let report_path = std::env::temp_dir().join("capstudio-dhat-m39-heap.json");
    let _profiler = dhat::Profiler::builder().testing().file_name(report_path).build();
    {
        run_m39_cycle();
    }
    let stats = dhat::HeapStats::get();
    dhat::assert!(stats.total_blocks > 0);
    dhat::assert_eq!(stats.curr_blocks, 0);
    dhat::assert_eq!(stats.curr_bytes, 0);
}
