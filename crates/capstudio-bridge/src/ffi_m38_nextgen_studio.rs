// SPDX-License-Identifier: Apache-2.0

//! Milestone 38.5 — Panic-safe C-ABI FFI exports (`#147–#150`) for Frame-Accurate
//! CRDT Review Sync + OTIO/Frame.io V4 + MCP Loop, dotLottie v2.0 + Audio-Reactive
//! WGSL Shader Graph, Beat-Synchronous Music Retargeting + Dialogue-Adaptive
//! Ambience, and ITU-R BS.2127 ADM EAR + BT.2446-1 / BT.2124 `ΔE_ITP` HDR-to-SDR QC.

use std::collections::BTreeMap;
use std::f64::consts::PI;
use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_api::{Clip, CommandBus, RationalTime, TimelineCommand, Track, TrackKind};
use capstudio_audio::{
    AdaptiveAmbienceConfig, AdmDirectBed714, AdmEarScene, AdmHoaInput, AdmObjectInput,
    MusicRetargetConfig, audit_adm_ear_downmix_qc, process_dialogue_adaptive_ambience,
    render_retargeted_music,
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
    DotLottieFsm, LottieFsmEvent, LottieFsmTransition, hex_to_oklab, inspect_dotlottie_v2_rig,
    oklab_to_hex,
};
use capstudio_timeline::{
    MusicRemixPlanCommand, MusicRemixSegmentSpec, TimelineEngine, apply_music_remix_transaction,
};
use serde_json::{Value, json};

use crate::ffi_abi::{error_json, into_c_string};
use crate::ffi_contract::MAX_FFI_PAYLOAD_BYTES;

fn read_input(raw: *const c_char) -> Result<Value, String> {
    if raw.is_null() {
        return Err("null request_json pointer".to_owned());
    }
    // SAFETY: Caller passes a valid non-null NUL-terminated C string pointer (checked before deref).
    let bytes = unsafe { CStr::from_ptr(raw) }.to_bytes();
    if bytes.is_empty() {
        return Err("empty request_json payload".to_owned());
    }
    if bytes.len() > MAX_FFI_PAYLOAD_BYTES {
        return Err("request_json exceeds 4 MiB limit".to_owned());
    }
    let text = std::str::from_utf8(bytes).map_err(|_| "invalid UTF-8 request_json".to_owned())?;
    serde_json::from_str::<Value>(text).map_err(|e| format!("malformed JSON: {e}"))
}

fn run_guarded<F>(request_json: *const c_char, f: F) -> *mut c_char
where
    F: FnOnce(Value) -> Result<Value, String>,
{
    let result = catch_unwind(AssertUnwindSafe(|| {
        let req = read_input(request_json)?;
        let data = f(req)?;
        Ok::<String, String>(json!({ "ok": true, "data": data }).to_string())
    }));
    match result {
        Ok(Ok(payload)) => into_c_string(&payload),
        Ok(Err(err)) => error_json(&err),
        Err(_) => error_json("panic intercepted at C-ABI boundary"),
    }
}

fn build_stored_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    for (name, data) in entries {
        let name_bytes = name.as_bytes();
        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(data);
    }
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out
}

fn synth_music_beats(sr: u32, num_beats: usize, beat_secs: f64) -> (Vec<f32>, Vec<usize>) {
    let beat_len = (f64::from(sr) * beat_secs).round() as usize;
    let mut pcm = Vec::with_capacity(num_beats * beat_len);
    let mut bounds = Vec::with_capacity(num_beats + 1);
    let freqs = [220.0, 277.18, 329.63, 440.0];
    for b in 0..num_beats {
        bounds.push(pcm.len());
        let f = freqs[b % freqs.len()];
        for i in 0..beat_len {
            let t = i as f64 / f64::from(sr);
            let env = (1.0 - (i as f64 / beat_len as f64) * 0.5) as f32;
            pcm.push((2.0 * PI * f * t).sin() as f32 * 0.35 * env);
        }
    }
    bounds.push(pcm.len());
    (pcm, bounds)
}

/// `#147` — Frame-Accurate Loro 1.0 CRDT Review Sync, OTIO 0.18.1 / Frame.io V4 Markers & MCP Loop.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_review_loop_sync_json(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        let branch = req.get("branch").and_then(Value::as_str).unwrap_or("cut_v3");
        let peer_a = ReviewSyncDoc::with_peer_id(101, branch).map_err(|e| e.to_string())?;
        let peer_b = ReviewSyncDoc::with_peer_id(202, branch).map_err(|e| e.to_string())?;
        let t1 = peer_a
            .add_thread(
                "director",
                "Trim 6 frames off intro hook",
                RationalFrameTime { value: 72, rate: 24.0 },
            )
            .map_err(|e| e.to_string())?;
        let stroke = [
            NormalizedPoint { x: 0.10, y: 0.20 },
            NormalizedPoint { x: 0.20, y: 0.201 },
            NormalizedPoint { x: 0.50, y: 0.60 },
            NormalizedPoint { x: 0.90, y: 0.60 },
        ];
        let ann = peer_a
            .add_annotation(&t1, "#FF6B00", 0.015, &stroke, 0.01)
            .map_err(|e| e.to_string())?;
        let snap_a = peer_a.export_snapshot().map_err(|e| e.to_string())?;
        peer_b.import_bytes(&snap_a).map_err(|e| e.to_string())?;

        let markers = vec![ReviewMarkerRecord {
            id: t1.clone(),
            name: "Hook Trim".into(),
            comment: "Trim 6 frames off intro hook".into(),
            color: "RED".into(),
            start_frame: 72,
            duration_frames: 6,
            rate: 24.0,
            author: "director".into(),
            resolved: false,
            annotation_points: ann.points.iter().map(|p| [p.x, p.y]).collect(),
        }];
        let otio = export_otio_markers_json(&markers).map_err(|e| e.to_string())?;
        let from_otio = import_otio_markers_json(&otio).map_err(|e| e.to_string())?;
        let fio = export_frameio_v4_json(&from_otio).map_err(|e| e.to_string())?;
        let from_fio = import_frameio_v4_json(&fio).map_err(|e| e.to_string())?;

        let timeline = json!({ "clips": [{ "id": "clip_1", "gain_db": 0.0 }] });
        let mut loop_state = ReviewEditLoop::new(
            timeline,
            vec![ReviewLoopItem {
                id: t1.clone(),
                author: "director".into(),
                comment: "Lower gain -2 dB".into(),
                frame_index: 72,
                fps: 24.0,
                resolved: false,
                patch_receipt: None,
            }],
        )
        .map_err(|e| e.to_string())?;
        let patch: JsonPatch = serde_json::from_value(json!([
            { "op": "replace", "path": "/clips/0/gain_db", "value": -2.0 }
        ]))
        .map_err(|e| format!("patch parse: {e}"))?;
        let proposal = loop_state.propose_patch(&t1, &patch).map_err(|e| e.to_string())?;
        let receipt = loop_state
            .resolve_with_receipt(&t1, &patch, "verified -2 dB")
            .map_err(|e| e.to_string())?;
        peer_b
            .resolve_thread_with_receipt(&t1, &receipt.receipt_id)
            .map_err(|e| e.to_string())?;
        let vv_a = peer_a.version_vector();
        let delta = peer_b.export_updates_from(&vv_a).map_err(|e| e.to_string())?;
        peer_a.import_bytes(&delta).map_err(|e| e.to_string())?;

        Ok(json!({
            "peers_converged": peer_a.materialize() == peer_b.materialize(),
            "rdp_points": ann.points.len(),
            "otio_marker_count": from_otio.len(),
            "frameio_v4_count": from_fio.len(),
            "proposal_ops": proposal.operation_count,
            "receipt_id": receipt.receipt_id,
            "remaining_unresolved": loop_state.list_unresolved().len(),
        }))
    })
}

/// `#148` — Clean-Room dotLottie v2.0 Vector Rig & `petgraph`/`rhai` Audio-Reactive WGSL Shader Graph.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_dotlottie_reactive_graph_json(
    request_json: *const c_char,
) -> *mut c_char {
    run_guarded(request_json, |req| {
        let bass = req.get("bass").and_then(Value::as_f64).unwrap_or(0.8);
        let onset = req.get("onset").and_then(Value::as_f64).unwrap_or(0.5);
        let manifest =
            br#"{"version":"2.0","animations":["intro_badge"],"themes":["brand"],"states":["main_fsm"]}"#;
        let anim = br#"{"v":"5.12.0","fr":60,"ip":0,"op":120,"layers":[]}"#;
        let zip = build_stored_zip(&[
            ("manifest.json", manifest),
            ("animations/intro_badge.json", anim),
        ]);
        let mut brand = BTreeMap::new();
        brand.insert("primary".to_owned(), "#1E88E5".to_owned());
        let summary = inspect_dotlottie_v2_rig(&zip, &brand, 0.08).map_err(|e| e.to_string())?;
        let oklab_roundtrip = oklab_to_hex(hex_to_oklab("#FF6B00").map_err(|e| e.to_string())?);
        let mut fsm = DotLottieFsm {
            current_state: "idle".to_owned(),
            state_animations: BTreeMap::from([
                ("idle".to_owned(), "intro_badge".to_owned()),
                ("pulse".to_owned(), "beat_pulse".to_owned()),
            ]),
            transitions: vec![LottieFsmTransition {
                from_state: "idle".to_owned(),
                event: LottieFsmEvent::AudioBeat,
                to_state: "pulse".to_owned(),
            }],
        };
        let next_anim = fsm.trigger(&LottieFsmEvent::AudioBeat).map_err(|e| e.to_string())?;

        let mut graph = AudioShaderGraph::new();
        graph.add_expression_node("energy", "0.6 * bass + 0.4 * onset").map_err(|e| e.to_string())?;
        graph.add_expression_node("pulse", "1.0 + 0.25 * energy").map_err(|e| e.to_string())?;
        graph.add_expression_node("glow", "clamp(energy * 1.2, 0.0, 2.0)").map_err(|e| e.to_string())?;
        graph.connect("energy", "pulse").map_err(|e| e.to_string())?;
        graph.connect("energy", "glow").map_err(|e| e.to_string())?;
        graph.bind_uniform("pulse_scale", "pulse").map_err(|e| e.to_string())?;
        graph.bind_uniform("glow_intensity", "glow").map_err(|e| e.to_string())?;
        let eval = graph
            .evaluate(&AudioDriverSnapshot {
                time_sec: 1.5,
                bass,
                mid: 0.4,
                high: 0.2,
                rms: 0.6,
                onset,
                beat_phase: 0.25,
            })
            .map_err(|e| e.to_string())?;

        validate_reactive_graph_wgsl().map_err(|e| e.to_string())?;
        let mut buf = vec![40u8, 90, 180, 255, 200, 120, 60, 255, 10, 20, 30, 255, 90, 90, 90, 255];
        let shader_rep = apply_reactive_graph_rgba8(
            &mut buf,
            2,
            2,
            &ReactiveGraphUniforms {
                pulse_scale: eval.pulse_scale,
                glow_intensity: eval.glow_intensity,
                chroma_shift: 0.04,
                hue_rotate_rad: 0.3,
                bypass: eval.bypass,
            },
        )
        .map_err(|e| e.to_string())?;

        Ok(json!({
            "manifest_version": summary.manifest.version,
            "oklab_roundtrip": oklab_roundtrip,
            "fsm_next_animation": next_anim,
            "pulse_scale": eval.pulse_scale,
            "glow_intensity": eval.glow_intensity,
            "wgsl_valid": shader_rep.wgsl_valid,
            "modified_pixels": shader_rep.modified_pixels,
        }))
    })
}

/// `#149` — Beat-Synchronous Exact-Duration Music Retargeting, Dialogue-Adaptive Ambience & Atomic Undo/Redo.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_music_retarget_ambience_json(
    request_json: *const c_char,
) -> *mut c_char {
    run_guarded(request_json, |req| {
        let target_secs = req.get("target_duration_secs").and_then(Value::as_f64).unwrap_or(5.05);
        let sr = 16_000u32;
        let (mono, beats) = synth_music_beats(sr, 16, 0.5);
        let cfg = MusicRetargetConfig {
            sample_rate: sr,
            beats_per_bar: 4,
            target_duration_secs: target_secs,
            preserve_intro_beats: 2,
            preserve_outro_beats: 2,
            ..MusicRetargetConfig::default()
        };
        let remix = render_retargeted_music(&mono, &beats, &cfg).map_err(|e| e.to_string())?;

        let frames = 4_800usize;
        let mut amb = Vec::with_capacity(frames * 2);
        let mut dlg = Vec::with_capacity(frames);
        for i in 0..frames {
            let t = i as f64 / 48_000.0;
            let tone = (2.0 * PI * 2200.0 * t).sin() as f32 * 0.25;
            amb.push(tone);
            amb.push(tone * 0.9);
            dlg.push(if i > frames / 4 { (2.0 * PI * 300.0 * t).sin() as f32 * 0.4 } else { 0.0 });
        }
        let amb_out = process_dialogue_adaptive_ambience(&amb, &dlg, &AdaptiveAmbienceConfig::default())
            .map_err(|e| e.to_string())?;

        let mut engine = TimelineEngine::new();
        engine
            .execute(TimelineCommand::AddTrack(Track {
                id: "a1".into(),
                name: "Music Bed".into(),
                kind: TrackKind::Audio,
            }))
            .map_err(|e| e.to_string())?;
        engine
            .execute(TimelineCommand::AddClip(Clip {
                id: "bgm_orig".into(),
                track_id: "a1".into(),
                asset_ref: "theme.wav".into(),
                start: RationalTime::ZERO,
                duration: RationalTime::new(480_000, 48_000).map_err(|e| e.to_string())?,
                source_in: RationalTime::ZERO,
            }))
            .map_err(|e| e.to_string())?;
        let tx = apply_music_remix_transaction(
            &mut engine,
            &MusicRemixPlanCommand {
                track_id: "a1".into(),
                original_clip_id: "bgm_orig".into(),
                asset_ref: "theme.wav".into(),
                timeline_start: RationalTime::ZERO,
                target_duration: RationalTime::new(240_000, 48_000).map_err(|e| e.to_string())?,
                residual_stretch_ratio: remix.plan.residual_stretch_ratio,
                segments: vec![
                    MusicRemixSegmentSpec {
                        source_in: RationalTime::ZERO,
                        duration: RationalTime::new(120_000, 48_000).map_err(|e| e.to_string())?,
                        crossfade_ms: 0,
                    },
                    MusicRemixSegmentSpec {
                        source_in: RationalTime::new(360_000, 48_000).map_err(|e| e.to_string())?,
                        duration: RationalTime::new(120_000, 48_000).map_err(|e| e.to_string())?,
                        crossfade_ms: 24,
                    },
                ],
            },
        )
        .map_err(|e| e.to_string())?;
        engine.execute(TimelineCommand::Undo).map_err(|e| e.to_string())?;

        Ok(json!({
            "intro_preserved": remix.plan.intro_preserved,
            "outro_preserved": remix.plan.outro_preserved,
            "residual_stretch_ratio": remix.plan.residual_stretch_ratio,
            "splice_count": remix.plan.splices.len(),
            "peak_carve_db": amb_out.report.peak_carve_db,
            "created_clips": tx.created_clip_ids.len(),
            "undo_restored_original": engine.snapshot().clips.contains_key("bgm_orig"),
        }))
    })
}

/// `#150` — ITU-R BS.2127 ADM EAR Downmix QC, BT.2446-1 HDR-to-SDR WGSL & BT.2124 `ΔE_ITP` Skin-Tone QC.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_adm_ear_bt2446_qc_json(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        let invert_phase = req.get("invert_phase").and_then(Value::as_bool).unwrap_or(false);
        let sr = 48_000u32;
        let frames = 9_600usize;
        let sig: Vec<f32> = (0..frames)
            .map(|i| (2.0 * PI * 440.0 * i as f64 / f64::from(sr)).sin() as f32 * 0.12)
            .collect();
        let mut bed_ch: [Vec<f32>; 12] = std::array::from_fn(|_| vec![0.0_f32; frames]);
        bed_ch[0] = sig.clone();
        bed_ch[1] = if invert_phase { sig.iter().map(|s| -*s).collect() } else { sig.clone() };
        let scene = AdmEarScene {
            sample_rate: sr,
            bed_714: Some(AdmDirectBed714 { channels: bed_ch }),
            objects: vec![AdmObjectInput {
                id: "narration".into(),
                azimuth_deg: 0.0,
                elevation_deg: 10.0,
                gain: 0.5,
                samples: sig.clone(),
            }],
            hoa: Some(AdmHoaInput {
                w: sig.iter().map(|s| s * 0.1).collect(),
                y: vec![0.0; frames],
                z: vec![0.0; frames],
                x: vec![0.0; frames],
            }),
        };
        let adm_rep = audit_adm_ear_downmix_qc(&scene).map_err(|e| e.to_string())?;

        validate_hdr_bt2446_wgsl().map_err(|e| e.to_string())?;
        let mut hdr_buf = vec![148u8, 148, 148, 255, 192, 160, 120, 255, 64, 96, 128, 255, 20, 20, 20, 255];
        let hdr_rep = apply_hdr_bt2446_sdr_rgba8(&mut hdr_buf, 2, 2, &HdrBt2446Uniforms::default())
            .map_err(|e| e.to_string())?;

        let skin = [210u8, 158, 128, 255];
        let ref_img: Vec<u8> = skin.into_iter().cycle().take(16).collect();
        let itp_rep = audit_delta_e_itp_rgba8(&ref_img, &ref_img, 2, 2, 100.0, SKIN_TONE_DELTA_E_ITP_MAX)
            .map_err(|e| e.to_string())?;

        Ok(json!({
            "adm_all_passed": adm_rep.all_passed,
            "mono_phase_correlation": adm_rep.layout_20.mono_phase_correlation,
            "bt2446_wgsl_valid": hdr_rep.wgsl_valid,
            "ref_white_sdr_luma": hdr_rep.ref_white_sdr_luma,
            "delta_e_itp_passed": itp_rep.passed,
            "max_skin_delta_e_itp": itp_rep.max_skin_delta_e_itp,
        }))
    })
}
