// SPDX-License-Identifier: Apache-2.0

//! E2E tests for M38.3 (beat-synchronous music retargeting + dialogue-adaptive
//! spatial ambience) and M38.4 (ITU-R BS.2127 ADM EAR downmix QC).

use std::f64::consts::PI;

use capstudio_audio::{
    AdaptiveAmbienceConfig, AdmDirectBed714, AdmEarScene, AdmHoaInput, AdmObjectInput,
    MusicRetargetConfig, audit_adm_ear_downmix_qc, compute_beat_similarity_matrix,
    extract_beat_features, process_dialogue_adaptive_ambience, render_retargeted_music,
};

fn synth_music_beats(sr: u32, num_beats: usize, beat_secs: f64) -> (Vec<f32>, Vec<usize>) {
    let beat_len = (sr as f64 * beat_secs).round() as usize;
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

#[test]
fn m38_3_music_retarget_shortens_and_extends_with_intro_outro_lock() {
    let sr = 16_000;
    let (mono, beats) = synth_music_beats(sr, 16, 0.5); // 8.0s source

    let features = extract_beat_features(&mono, &beats, sr, 4).expect("extract features");
    assert_eq!(features.len(), 16);
    let ssm = compute_beat_similarity_matrix(&features);
    assert!((ssm[0][4] - 1.0).abs() < 0.05);

    // Shorten 8.0s -> 5.05s (within ±3% residual of 10 beats = 5.0s)
    let cfg_short = MusicRetargetConfig {
        sample_rate: sr,
        beats_per_bar: 4,
        target_duration_secs: 5.05,
        preserve_intro_beats: 2,
        preserve_outro_beats: 2,
        ..MusicRetargetConfig::default()
    };
    let short_res = render_retargeted_music(&mono, &beats, &cfg_short).expect("shorten remix");
    assert!(short_res.plan.intro_preserved);
    assert!(short_res.plan.outro_preserved);
    assert!((0.97..=1.03).contains(&short_res.plan.residual_stretch_ratio));
    assert!(!short_res.plan.splices.is_empty());
    let actual_secs = short_res.pcm.len() as f64 / f64::from(sr);
    assert!((actual_secs - 5.05).abs() < 0.05);

    // Extend 8.0s -> 10.0s (20 beats)
    let cfg_ext = MusicRetargetConfig {
        sample_rate: sr,
        beats_per_bar: 4,
        target_duration_secs: 10.0,
        preserve_intro_beats: 2,
        preserve_outro_beats: 2,
        ..MusicRetargetConfig::default()
    };
    let ext_res = render_retargeted_music(&mono, &beats, &cfg_ext).expect("extend remix");
    assert!(ext_res.plan.intro_preserved);
    assert!(ext_res.plan.outro_preserved);
    assert_eq!(ext_res.plan.selected_beats.len(), 20);
}

#[test]
fn m38_3_dialogue_adaptive_ambience_carves_vocal_band() {
    let sr = 48_000;
    let frames = 9_600; // 200ms
    let mut amb = Vec::with_capacity(frames * 2);
    let mut dlg = Vec::with_capacity(frames);
    for i in 0..frames {
        let t = i as f64 / f64::from(sr);
        let tone = (2.0 * PI * 2200.0 * t).sin() as f32 * 0.25;
        amb.push(tone);
        amb.push(tone * 0.9);
        dlg.push(if i > frames / 4 {
            (2.0 * PI * 300.0 * t).sin() as f32 * 0.4
        } else {
            0.0
        });
    }

    let cfg = AdaptiveAmbienceConfig::default();
    let out = process_dialogue_adaptive_ambience(&amb, &dlg, &cfg).expect("adaptive ambience");
    assert_eq!(out.stereo_interleaved.len(), frames * 2);
    assert!(out.report.dialogue_active_ratio > 0.5);
    assert!(out.report.peak_carve_db > 4.0);
    assert!(out.report.output_rms_dbfs < -12.0);
}

#[test]
fn m38_4_adm_ear_downmix_qc_passes_in_phase_and_flags_inverted_phase() {
    let sr = 48_000;
    let frames = 24_000; // 0.5s
    let sig: Vec<f32> = (0..frames)
        .map(|i| (2.0 * PI * 440.0 * i as f64 / f64::from(sr)).sin() as f32 * 0.12)
        .collect();

    let obj_sig: Vec<f32> = (0..frames)
        .map(|i| (2.0 * PI * 880.0 * i as f64 / f64::from(sr)).sin() as f32 * 0.08)
        .collect();
    let mut bed_ch: [Vec<f32>; 12] = std::array::from_fn(|_| vec![0.0_f32; frames]);
    bed_ch[0] = sig.clone();
    bed_ch[1] = sig.clone();
    bed_ch[2] = obj_sig.clone();

    let scene = AdmEarScene {
        sample_rate: sr,
        bed_714: Some(AdmDirectBed714 { channels: bed_ch }),
        objects: vec![AdmObjectInput {
            id: "narration_obj".into(),
            azimuth_deg: 0.0,
            elevation_deg: 10.0,
            gain: 0.5,
            samples: obj_sig,
        }],
        hoa: Some(AdmHoaInput {
            w: sig.iter().map(|s| s * 0.1).collect(),
            y: vec![0.0; frames],
            z: vec![0.0; frames],
            x: vec![0.0; frames],
        }),
    };

    let rep = audit_adm_ear_downmix_qc(&scene).expect("adm qc pass");
    assert!(rep.layout_714.phase_pass);
    assert!(rep.layout_51.phase_pass);
    assert!(rep.layout_20.phase_pass);
    assert!(rep.layout_20.mono_phase_correlation > 0.9);
    assert!(rep.all_passed);

    // Inverted L/R bed must fail mono-phase correlation gate (< +0.2)
    let mut bad_ch: [Vec<f32>; 12] = std::array::from_fn(|_| vec![0.0_f32; frames]);
    bad_ch[0] = sig.clone();
    bad_ch[1] = sig.iter().map(|s| -*s).collect();
    let bad_scene = AdmEarScene {
        sample_rate: sr,
        bed_714: Some(AdmDirectBed714 { channels: bad_ch }),
        objects: Vec::new(),
        hoa: None,
    };
    let bad_rep = audit_adm_ear_downmix_qc(&bad_scene).expect("adm qc inverted");
    assert!(!bad_rep.layout_20.phase_pass);
    assert!(bad_rep.layout_20.mono_phase_correlation < -0.9);
    assert!(!bad_rep.all_passed);
}
