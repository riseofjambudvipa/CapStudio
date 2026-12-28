// SPDX-License-Identifier: Apache-2.0

//! Milestone 39.5 — CLI `m39-probe` Subcommand for Rolling-Shutter + Film Halation/Optics,
//! Podcast Multicam + Cohen-Massaro Lip-Sync, STFT Spectral Voice Mastering, and
//! C2PA Edit-Lineage + Wasm WIT ABI + 2026 Platform/ABR Delivery Validation.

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
use serde_json::json;

/// Runs a deterministic end-to-end probe of all M39.1–M39.4 engines and returns JSON.
pub fn run_m39_probe() -> Result<String, String> {
    // M39.1: Rolling-shutter rectification + adaptive crop + film halation/optics WGSL
    let width = 16u32;
    let height = 16u32;
    let skews: Vec<f64> = (0..12).map(|i| (i as f64 - 5.5) * 0.35).collect();
    let rs = rectify_rolling_shutter_scanlines(
        width,
        height,
        &skews,
        &[AffineTransform2D {
            dx: 1.5,
            dy: -0.5,
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
        }],
        &RollingShutterConfig::default(),
    )
    .map_err(|e| e.to_string())?;
    let frame: Vec<u8> = (0..(width * height) as usize)
        .flat_map(|i| [(i % 255) as u8, 120u8, 60u8, 255u8])
        .collect();
    let warped = warp_rgba8_with_bypass(&frame, width, height, 1.5, false)
        .map_err(|e| e.to_string())?;
    validate_film_halation_optics_wgsl().map_err(|e| e.to_string())?;
    let optics = apply_film_halation_optics_rgba8(
        &warped,
        width,
        height,
        &FilmHalationOpticsConfig {
            k1: -0.04,
            halation_strength: 0.3,
            grain_amp: 0.02,
            frame_seed: 39,
            ..FilmHalationOpticsConfig::default()
        },
    )
    .map_err(|e| e.to_string())?;

    // M39.2: Podcast multicam + Cohen-Massaro lip-sync viseme timeline
    let frames: Vec<SpeakerEnergyFrame> = (0..40u64)
        .map(|i| SpeakerEnergyFrame {
            time_ms: i * 50,
            speaker_db: if i < 20 { vec![-18.0, -60.0] } else { vec![-60.0, -17.0] },
        })
        .collect();
    let plan = plan_podcast_multicam(
        &frames,
        &PodcastCamConfig {
            frame_step_ms: 50,
            attack_ms: 100,
            hangover_ms: 150,
            min_shot_duration_ms: 500,
            ..PodcastCamConfig::default()
        },
    )
    .map_err(|e| e.to_string())?;
    let cues = text_to_grapheme_cues("hello capstudio", 1_000);
    let timeline = build_lipsync_timeline(&cues, 30).map_err(|e| e.to_string())?;
    let sample = sample_lipsync_at(&timeline, 350);

    // M39.3: STFT spectral voice mastering
    let sr = 48_000u32;
    let pcm: Vec<f32> = (0..2_048)
        .map(|i| {
            let t = i as f32 / sr as f32;
            (TAU * 440.0 * t).sin() * 0.15 + (TAU * 7_200.0 * t).sin() * 0.2
        })
        .collect();
    let voice = process_spectral_voice_master(&pcm, &SpectralVoiceMasterConfig::default())
        .map_err(|e| e.to_string())?;

    // M39.4: C2PA edit-lineage + Wasm WIT ABI + 2026 ABR delivery audit
    let lineage = verify_c2pa_edit_lineage(&[C2paManifestNode {
        instance_id: "urn:uuid:m39-cli-root".to_owned(),
        label: "c2pa".to_owned(),
        jumbf_uuid: C2PA_JUMBF_SUPERBOX_UUID,
        first_action: "c2pa.created".to_owned(),
        ingredient_ids: Vec::new(),
        assertions: vec!["c2pa.hash.bmff.v3".to_owned()],
        payload_sha256_hex: "a".repeat(64),
        expected_sha256_hex: "a".repeat(64),
        parent_instance_id: None,
        trust_anchor_verified: true,
    }])
    .map_err(|e| e.to_string())?;
    let wit_ok = negotiate_wit_abi(
        WitAbiVersion { major: 1, minor: 3, patch: 0 },
        WitAbiVersion { major: 1, minor: 2, patch: 0 },
    )
    .map_err(|e| e.to_string())?;
    let wit_audit = audit_zero_ambient_authority(&["capstudio:host/metrics"]);
    let rgba_len = validate_checked_rgba_buffer(16, 16, 4, 1_024, 4_096)
        .map_err(|e| e.to_string())?;
    let pcm_len = validate_checked_pcm_buffer(2, 128, 256, 4_096)
        .map_err(|e| e.to_string())?;
    let delivery = audit_delivery_2026(&DeliveryAuditInput {
        platform: DeliveryPlatform2026::YouTube4kHdr,
        codec: "hevc".to_owned(),
        container_moov_first: true,
        has_edit_lists: false,
        file_size_bytes: 80 * 1024 * 1024,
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
            measured_avg_bps: 20_200_000,
            measured_peak_bps: 30_000_000,
            keyframe_interval_sec: 2.0,
            segment_duration_sec: 2.0,
        }],
    })
    .map_err(|e| e.to_string())?;

    Ok(json!({
        "ok": true,
        "command": "m39-probe",
        "rolling_shutter_blocks": rs.block_skews_px.len(),
        "crop_applied_zoom": rs.crop_solution.applied_zoom,
        "film_optics_bytes": optics.len(),
        "multicam_segments": plan.segments.len(),
        "lipsync_dominant_viseme": format!("{:?}", sample.dominant_viseme),
        "voice_latency_samples": voice.latency_samples,
        "voice_deesser_peak_db": voice.deesser_peak_reduction_db,
        "c2pa_lineage_valid": lineage.valid,
        "c2pa_lineage_trusted": lineage.trusted,
        "wit_abi_compatible": wit_ok,
        "wit_zero_ambient": wit_audit.allowed,
        "checked_rgba_bytes": rgba_len,
        "checked_pcm_bytes": pcm_len,
        "delivery_2026_passed": delivery.passed,
    })
    .to_string())
}

/// Dispatches M39 CLI subcommands.
pub fn try_run_m39_command(subcommand: &str, _args: &[String]) -> Option<Result<(), String>> {
    if subcommand != "m39-probe" {
        return None;
    }
    Some(run_m39_probe().map(|out| println!("{out}")))
}
