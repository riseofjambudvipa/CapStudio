// SPDX-License-Identifier: Apache-2.0
#![cfg(feature = "dhat-heap")]
//! Milestone 38 — `dhat-heap` Zero-Leak Gate across M38.1–M38.4 Engines.

use std::collections::BTreeMap;
use std::f64::consts::PI;

use capstudio_audio::{
    AdaptiveAmbienceConfig, AdmDirectBed714, AdmEarScene, MusicRetargetConfig,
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
use capstudio_text::{DotLottieFsm, LottieFsmEvent, LottieFsmTransition, hex_to_oklab, oklab_to_hex};
use serde_json::json;

#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

fn run_m38_cycle() {
    let doc = ReviewSyncDoc::with_peer_id(7, "dhat").expect("review sync doc");
    let tid = doc
        .add_thread("qa", "Check cut", RationalFrameTime { value: 24, rate: 24.0 })
        .expect("add review thread");
    let _ = doc.add_annotation(
        &tid,
        "#FF6B00",
        0.01,
        &[NormalizedPoint { x: 0.1, y: 0.1 }, NormalizedPoint { x: 0.9, y: 0.9 }],
        0.01,
    );
    let _ = doc.export_snapshot();
    let _ = doc.materialize();
    let rec = vec![ReviewMarkerRecord {
        id: "r1".into(),
        name: "M".into(),
        comment: "C".into(),
        color: "RED".into(),
        start_frame: 24,
        duration_frames: 6,
        rate: 24.0,
        author: "qa".into(),
        resolved: false,
        annotation_points: vec![[0.1, 0.2], [0.8, 0.7]],
    }];
    let otio = export_otio_markers_json(&rec).expect("export OTIO markers");
    let _ = import_otio_markers_json(&otio);
    let fio = export_frameio_v4_json(&rec).expect("export Frame.io V4 markers");
    let _ = import_frameio_v4_json(&fio);
    let mut lp = ReviewEditLoop::new(
        json!({"clips":[{"id":"c1","gain_db":0.0}]}),
        vec![ReviewLoopItem {
            id: "r1".into(),
            author: "qa".into(),
            comment: "C".into(),
            frame_index: 24,
            fps: 24.0,
            resolved: false,
            patch_receipt: None,
        }],
    )
    .expect("create review edit loop");
    let patch = serde_json::from_value::<JsonPatch>(json!([
        {"op":"replace","path":"/clips/0/gain_db","value":-1.5}
    ]))
    .expect("parse RFC 6902 patch");
    {
        let _ = lp.propose_patch("r1", &patch);
        let _ = lp.resolve_with_receipt("r1", &patch, "ok");
    }

    let lab = hex_to_oklab("#FF6B00").expect("hex to Oklab");
    let _ = oklab_to_hex(lab);
    let mut fsm = DotLottieFsm {
        current_state: "idle".into(),
        state_animations: BTreeMap::from([("idle".into(), "a".into()), ("go".into(), "b".into())]),
        transitions: vec![LottieFsmTransition {
            from_state: "idle".into(),
            event: LottieFsmEvent::AudioBeat,
            to_state: "go".into(),
        }],
    };
    let _ = fsm.trigger(&LottieFsmEvent::AudioBeat);

    let mut graph = AudioShaderGraph::new();
    let _ = graph.add_expression_node("p", "1.0 + 0.2 * bass");
    let _ = graph.bind_uniform("pulse_scale", "p");
    let _ = graph.evaluate(&AudioDriverSnapshot {
        time_sec: 1.0,
        bass: 0.5,
        mid: 0.3,
        high: 0.2,
        rms: 0.4,
        onset: 0.3,
        beat_phase: 0.25,
    });
    let _ = validate_reactive_graph_wgsl();
    let mut px = vec![80u8, 120, 160, 255];
    let _ = apply_reactive_graph_rgba8(&mut px, 1, 1, &ReactiveGraphUniforms::default());

    let sr = 16_000u32;
    let beat_len = 4_000usize;
    let mut mono = Vec::with_capacity(8 * beat_len);
    let mut beats = Vec::with_capacity(9);
    for b in 0..8 {
        beats.push(mono.len());
        let f = [220.0, 330.0][b % 2];
        for i in 0..beat_len {
            mono.push((2.0 * PI * f * i as f64 / f64::from(sr)).sin() as f32 * 0.25);
        }
    }
    beats.push(mono.len());
    let _ = render_retargeted_music(
        &mono,
        &beats,
        &MusicRetargetConfig {
            sample_rate: sr,
            beats_per_bar: 4,
            target_duration_secs: 1.5,
            preserve_intro_beats: 1,
            preserve_outro_beats: 1,
            ..MusicRetargetConfig::default()
        },
    );
    let _ = process_dialogue_adaptive_ambience(
        &vec![0.1f32; 2_400],
        &vec![0.2f32; 1_200],
        &AdaptiveAmbienceConfig::default(),
    );

    let mut bed_ch: [Vec<f32>; 12] = std::array::from_fn(|_| vec![0.0_f32; 2_400]);
    bed_ch[0] = vec![0.1f32; 2_400];
    bed_ch[1] = vec![0.1f32; 2_400];
    let _ = audit_adm_ear_downmix_qc(&AdmEarScene {
        sample_rate: 48_000,
        bed_714: Some(AdmDirectBed714 { channels: bed_ch }),
        objects: Vec::new(),
        hoa: None,
    });
    let _ = validate_hdr_bt2446_wgsl();
    let mut hdr_px = vec![148u8, 148, 148, 255];
    let _ = apply_hdr_bt2446_sdr_rgba8(&mut hdr_px, 1, 1, &HdrBt2446Uniforms::default());
    let skin = [210u8, 158, 128, 255];
    let _ = audit_delta_e_itp_rgba8(&skin, &skin, 1, 1, 100.0, SKIN_TONE_DELTA_E_ITP_MAX);
}

#[test]
fn m38_engines_have_zero_retained_heap_leaks() {
    run_m38_cycle();
    std::thread::sleep(std::time::Duration::from_millis(20));

    let report_path = std::env::temp_dir().join("capstudio-dhat-m38-heap.json");
    let _profiler = dhat::Profiler::builder().testing().file_name(report_path).build();
    {
        run_m38_cycle();
    }
    let stats = dhat::HeapStats::get();
    dhat::assert!(stats.total_blocks > 0);
    dhat::assert_eq!(stats.curr_blocks, 0);
    dhat::assert_eq!(stats.curr_bytes, 0);
}
