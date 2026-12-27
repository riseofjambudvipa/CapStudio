// SPDX-License-Identifier: Apache-2.0

//! Milestone 38.5 — CLI `m38-probe` Subcommand for CRDT Review Loop, dotLottie v2.0 +
//! Audio-Reactive WGSL Graph, Beat-Synchronous Music Retargeting + Adaptive Ambience,
//! and ITU-R BS.2127 ADM EAR + BT.2446-1 / BT.2124 `ΔE_ITP` HDR-to-SDR QC.

use std::collections::BTreeMap;
use std::f64::consts::PI;

use capstudio_api::{Clip, CommandBus, RationalTime, TimelineCommand, Track, TrackKind};
use capstudio_audio::{
    AdaptiveAmbienceConfig, AdmDirectBed714, AdmEarScene, AdmObjectInput, MusicRetargetConfig,
    audit_adm_ear_downmix_qc, process_dialogue_adaptive_ambience, render_retargeted_music,
};
use capstudio_collab::{NormalizedPoint, RationalFrameTime, ReviewSyncDoc};
use capstudio_graph::{AudioDriverSnapshot, AudioShaderGraph};
use capstudio_interchange::{
    ReviewMarkerRecord, export_frameio_v4_json, export_otio_markers_json, import_frameio_v4_json,
    import_otio_markers_json,
};
use capstudio_mcp::{JsonPatch, ReviewEditLoop, ReviewLoopItem};
use capstudio_qa::{SKIN_TONE_DELTA_E_ITP_MAX, audit_delta_e_itp_rgba8};
use capstudio_shaders::{
    HdrBt2446Uniforms, ReactiveGraphUniforms, apply_hdr_bt2446_sdr_rgba8,
    apply_reactive_graph_rgba8, validate_hdr_bt2446_wgsl, validate_reactive_graph_wgsl,
};
use capstudio_text::{
    DotLottieFsm, LottieFsmEvent, LottieFsmTransition, inspect_dotlottie_v2_rig,
};
use capstudio_timeline::{
    MusicRemixPlanCommand, MusicRemixSegmentSpec, TimelineEngine, apply_music_remix_transaction,
};
use serde_json::json;

fn build_stored_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    for (name, data) in entries {
        let nb = name.as_bytes();
        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(nb.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(nb);
        out.extend_from_slice(data);
    }
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out
}

/// Runs a deterministic end-to-end probe of all M38.1–M38.4 engines and returns JSON.
pub fn run_m38_probe() -> Result<String, String> {
    // M38.1: CRDT Review Sync + OTIO/Frame.io V4 + MCP Review Loop
    let peer_a = ReviewSyncDoc::with_peer_id(101, "m38_probe").map_err(|e| e.to_string())?;
    let t1 = peer_a
        .add_thread("director", "Trim hook", RationalFrameTime { value: 48, rate: 24.0 })
        .map_err(|e| e.to_string())?;
    let ann = peer_a
        .add_annotation(
            &t1,
            "#FF6B00",
            0.015,
            &[NormalizedPoint { x: 0.1, y: 0.2 }, NormalizedPoint { x: 0.9, y: 0.8 }],
            0.01,
        )
        .map_err(|e| e.to_string())?;
    let markers = vec![ReviewMarkerRecord {
        id: t1.clone(),
        name: "Hook".into(),
        comment: "Trim hook".into(),
        color: "RED".into(),
        start_frame: 48,
        duration_frames: 6,
        rate: 24.0,
        author: "director".into(),
        resolved: false,
        annotation_points: ann.points.iter().map(|p| [p.x, p.y]).collect(),
    }];
    let otio = export_otio_markers_json(&markers).map_err(|e| e.to_string())?;
    let fio = export_frameio_v4_json(&import_otio_markers_json(&otio).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let fio_count = import_frameio_v4_json(&fio).map_err(|e| e.to_string())?.len();
    let mut rloop = ReviewEditLoop::new(
        json!({ "clips": [{ "id": "c1", "gain_db": 0.0 }] }),
        vec![ReviewLoopItem {
            id: t1.clone(),
            author: "director".into(),
            comment: "Trim".into(),
            frame_index: 48,
            fps: 24.0,
            resolved: false,
            patch_receipt: None,
        }],
    )
    .map_err(|e| e.to_string())?;
    let patch: JsonPatch = serde_json::from_value(json!([
        { "op": "replace", "path": "/clips/0/gain_db", "value": -2.0 }
    ]))
    .map_err(|e| format!("patch: {e}"))?;
    let receipt = rloop.resolve_with_receipt(&t1, &patch, "ok").map_err(|e| e.to_string())?;

    // M38.2: dotLottie v2.0 + Reactive Shader Graph
    let zip = build_stored_zip(&[
        ("manifest.json", br#"{"version":"2.0","animations":["a"],"themes":[],"states":[]}"#),
        ("animations/a.json", br#"{"v":"5.12.0","fr":60,"ip":0,"op":60,"layers":[]}"#),
    ]);
    let rig = inspect_dotlottie_v2_rig(&zip, &BTreeMap::new(), 0.05).map_err(|e| e.to_string())?;
    let mut fsm = DotLottieFsm {
        current_state: "idle".into(),
        state_animations: BTreeMap::from([("idle".into(), "a".into()), ("hit".into(), "b".into())]),
        transitions: vec![LottieFsmTransition {
            from_state: "idle".into(),
            event: LottieFsmEvent::AudioBeat,
            to_state: "hit".into(),
        }],
    };
    let fsm_anim = fsm.trigger(&LottieFsmEvent::AudioBeat).map_err(|e| e.to_string())?;
    let mut graph = AudioShaderGraph::new();
    graph.add_expression_node("p", "1.0 + 0.2 * bass").map_err(|e| e.to_string())?;
    graph.bind_uniform("pulse_scale", "p").map_err(|e| e.to_string())?;
    let eval = graph
        .evaluate(&AudioDriverSnapshot {
            time_sec: 1.0,
            bass: 0.7,
            mid: 0.3,
            high: 0.2,
            rms: 0.5,
            onset: 0.4,
            beat_phase: 0.5,
        })
        .map_err(|e| e.to_string())?;
    validate_reactive_graph_wgsl().map_err(|e| e.to_string())?;
    let mut px = vec![60u8, 90, 120, 255];
    let reactive = apply_reactive_graph_rgba8(
        &mut px,
        1,
        1,
        &ReactiveGraphUniforms {
            pulse_scale: eval.pulse_scale,
            glow_intensity: 0.4,
            chroma_shift: 0.02,
            hue_rotate_rad: 0.1,
            bypass: eval.bypass,
        },
    )
    .map_err(|e| e.to_string())?;

    // M38.3: Music Retarget + Ambience + Atomic Remix Tx
    let sr = 16_000u32;
    let beat_len = 8_000usize;
    let mut mono = Vec::with_capacity(12 * beat_len);
    let mut beats = Vec::with_capacity(13);
    for b in 0..12 {
        beats.push(mono.len());
        let f = [220.0, 277.18, 329.63, 440.0][b % 4];
        for i in 0..beat_len {
            mono.push((2.0 * PI * f * i as f64 / f64::from(sr)).sin() as f32 * 0.3);
        }
    }
    beats.push(mono.len());
    let remix = render_retargeted_music(
        &mono,
        &beats,
        &MusicRetargetConfig {
            sample_rate: sr,
            beats_per_bar: 4,
            target_duration_secs: 4.04,
            preserve_intro_beats: 2,
            preserve_outro_beats: 2,
            ..MusicRetargetConfig::default()
        },
    )
    .map_err(|e| e.to_string())?;
    let amb = process_dialogue_adaptive_ambience(
        &vec![0.15f32; 4_800 * 2],
        &vec![0.3f32; 4_800],
        &AdaptiveAmbienceConfig::default(),
    )
    .map_err(|e| e.to_string())?;
    let mut engine = TimelineEngine::new();
    engine
        .execute(TimelineCommand::AddTrack(Track {
            id: "a1".into(),
            name: "Music".into(),
            kind: TrackKind::Audio,
        }))
        .map_err(|e| e.to_string())?;
    engine
        .execute(TimelineCommand::AddClip(Clip {
            id: "bgm".into(),
            track_id: "a1".into(),
            asset_ref: "m.wav".into(),
            start: RationalTime::ZERO,
            duration: RationalTime::new(288_000, 48_000).map_err(|e| e.to_string())?,
            source_in: RationalTime::ZERO,
        }))
        .map_err(|e| e.to_string())?;
    let tx = apply_music_remix_transaction(
        &mut engine,
        &MusicRemixPlanCommand {
            track_id: "a1".into(),
            original_clip_id: "bgm".into(),
            asset_ref: "m.wav".into(),
            timeline_start: RationalTime::ZERO,
            target_duration: RationalTime::new(192_000, 48_000).map_err(|e| e.to_string())?,
            residual_stretch_ratio: remix.plan.residual_stretch_ratio,
            segments: vec![MusicRemixSegmentSpec {
                source_in: RationalTime::ZERO,
                duration: RationalTime::new(192_000, 48_000).map_err(|e| e.to_string())?,
                crossfade_ms: 0,
            }],
        },
    )
    .map_err(|e| e.to_string())?;

    // M38.4: ADM EAR Downmix QC + BT.2446 HDR-to-SDR + BT.2124 DeltaE_ITP
    let sig: Vec<f32> = (0..4_800)
        .map(|i| (2.0 * PI * 440.0 * i as f64 / 48_000.0).sin() as f32 * 0.12)
        .collect();
    let mut bed_ch: [Vec<f32>; 12] = std::array::from_fn(|_| vec![0.0_f32; 4_800]);
    bed_ch[0] = sig.clone();
    bed_ch[1] = sig.clone();
    let adm = audit_adm_ear_downmix_qc(&AdmEarScene {
        sample_rate: 48_000,
        bed_714: Some(AdmDirectBed714 { channels: bed_ch }),
        objects: vec![AdmObjectInput {
            id: "o1".into(),
            azimuth_deg: 0.0,
            elevation_deg: 0.0,
            gain: 0.4,
            samples: sig,
        }],
        hoa: None,
    })
    .map_err(|e| e.to_string())?;
    validate_hdr_bt2446_wgsl().map_err(|e| e.to_string())?;
    let mut hdr_px = vec![148u8, 148, 148, 255];
    let hdr = apply_hdr_bt2446_sdr_rgba8(&mut hdr_px, 1, 1, &HdrBt2446Uniforms::default())
        .map_err(|e| e.to_string())?;
    let skin = [210u8, 158, 128, 255];
    let itp = audit_delta_e_itp_rgba8(&skin, &skin, 1, 1, 100.0, SKIN_TONE_DELTA_E_ITP_MAX)
        .map_err(|e| e.to_string())?;

    Ok(json!({
        "ok": true,
        "command": "m38-probe",
        "review_receipt_id": receipt.receipt_id,
        "frameio_v4_markers": fio_count,
        "dotlottie_version": rig.manifest.version,
        "fsm_anim": fsm_anim,
        "reactive_wgsl_valid": reactive.wgsl_valid,
        "music_intro_outro_locked": remix.plan.intro_preserved && remix.plan.outro_preserved,
        "ambience_peak_carve_db": amb.report.peak_carve_db,
        "remix_clips_created": tx.created_clip_ids.len(),
        "adm_ear_passed": adm.all_passed,
        "bt2446_wgsl_valid": hdr.wgsl_valid,
        "delta_e_itp_passed": itp.passed,
    })
    .to_string())
}

/// Dispatches M38 CLI subcommands.
pub fn try_run_m38_command(subcommand: &str, _args: &[String]) -> Option<Result<(), String>> {
    if subcommand != "m38-probe" {
        return None;
    }
    Some(run_m38_probe().map(|out| println!("{out}")))
}
