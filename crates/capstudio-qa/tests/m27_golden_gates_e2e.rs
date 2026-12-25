// SPDX-License-Identifier: Apache-2.0

//! End-to-end deterministic golden regression gates for Milestone 27 (`M27.1`–`M27.5`).

use std::f64::consts::{FRAC_PI_4, TAU};

use capstudio_api::{CommandBus, RationalTime, TimelineCommand};
use capstudio_audio::{TruePeakLimiterConfig, apply_bs1770_true_peak_limiter};
use capstudio_interchange::{
    decode_axml, embed_adm_in_wav_bytes, extract_adm_from_wav_bytes,
    preset_atmos_7_1_4_with_object, preset_direct_speakers_5_1, preset_hoa_ambix, validate_adm,
};
use capstudio_shaders::{
    BloomMotionBlurConfig, apply_bloom_motion_blur_rgba8, validate_bloom_motion_blur_wgsl,
};
use capstudio_timeline::{
    MarkerCategory, MarkerColor, MarkerCommand, MarkerStatus, MarkerTrack, TimelineEngine,
    TimelineMarker, apply_ripple_edit, execute_marker_command, generate_chapters,
};
use capstudio_vfx::{
    BBox2D, Detection, MultiObjectTracker, MultiObjectTrackerConfig, PrivacyBlurConfig,
    PrivacyBlurMode, TrackLifecycle, apply_privacy_blur_to_rgba8, export_callout_anchors,
};

fn luma_variance(rgba: &[u8], w: u32, x0: u32, y0: u32, x1: u32, y1: u32) -> f64 {
    let mut vals = Vec::new();
    for y in y0..y1 {
        for x in x0..x1 {
            vals.push(f64::from(rgba[((y * w + x) * 4) as usize]));
        }
    }
    let mean = vals.iter().sum::<f64>() / vals.len() as f64;
    vals.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / vals.len() as f64
}

fn minimal_wav_with_data_len(data_len: usize) -> Vec<u8> {
    let padded = data_len + (data_len & 1);
    let mut wav = Vec::with_capacity(44 + padded);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&((36 + padded) as u32).to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16_u32.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes());
    wav.extend_from_slice(&48_000_u32.to_le_bytes());
    wav.extend_from_slice(&96_000_u32.to_le_bytes());
    wav.extend_from_slice(&2_u16.to_le_bytes());
    wav.extend_from_slice(&16_u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&(data_len as u32).to_le_bytes());
    wav.extend(std::iter::repeat_n(0x55_u8, data_len));
    if !data_len.is_multiple_of(2) {
        wav.push(0);
    }
    wav
}

#[test]
fn m27_1_bloom_wgsl_identity_and_anamorphic_energy_gate() {
    validate_bloom_motion_blur_wgsl().expect("bloom_motion_blur.wgsl validates via naga");
    let (w, h, cx, cy) = (33_u32, 33_u32, 16_u32, 16_u32);
    let mut frame = vec![0_u8; (w * h * 4) as usize];
    for px in frame.as_chunks_mut::<4>().0 {
        px[3] = 255;
    }
    for dy in 0..=2_u32 {
        for dx in 0..=2_u32 {
            let idx = (((cy + dy - 1) * w + (cx + dx - 1)) * 4) as usize;
            frame[idx..idx + 3].copy_from_slice(&[255, 255, 255]);
        }
    }

    let (id_out, id_rep) =
        apply_bloom_motion_blur_rgba8(&frame, w, h, &BloomMotionBlurConfig::default())
            .expect("identity");
    assert_eq!(id_out, frame, "0-LSB identity bypass required");
    assert!(id_rep.identity_bypass);

    let cfg = BloomMotionBlurConfig {
        threshold: 0.2, knee: 0.1, bloom_radius_px: 8, anamorphic_ratio: 4.0,
        bloom_intensity: 2.0, ..BloomMotionBlurConfig::default()
    };
    let (out, rep) = apply_bloom_motion_blur_rgba8(&frame, w, h, &cfg).expect("anamorphic bloom");
    assert!(rep.bloom_applied);
    let h_energy: u64 = (0..w).filter(|&x| x.abs_diff(cx) > 2)
        .map(|x| u64::from(out[((cy * w + x) * 4) as usize])).sum();
    let v_energy: u64 = (0..h).filter(|&y| y.abs_diff(cy) > 2)
        .map(|y| u64::from(out[((y * w + cx) * 4) as usize])).sum();
    assert!(h_energy > v_energy, "horizontal {h_energy} must exceed vertical {v_energy}");
}

#[test]
fn m27_2_kalman_tracking_occlusion_and_privacy_blur_gate() {
    let mut tracker = MultiObjectTracker::new(MultiObjectTrackerConfig {
        min_confirm_hits: 2, max_missed_frames: 5, ..MultiObjectTrackerConfig::default()
    }).expect("tracker");
    let (vx, vy) = (4.0_f64, 2.0_f64);
    let (mut confirmed_id, mut saw_coast_with_same_id) = (None, false);
    for f in 0_u64..12 {
        let (true_x, true_y) = (10.0 + vx * f as f64, 20.0 + vy * f as f64);
        let dets = if f == 7 || f == 8 {
            Vec::new()
        } else {
            vec![Detection {
                bbox: BBox2D { x: true_x, y: true_y, width: 30.0, height: 30.0 },
                confidence: 0.95, class_id: 2,
            }]
        };
        let states = tracker.step(f, &dets, None).expect("step");
        assert_eq!(states.len(), 1);
        let tr = &states[0];
        if tr.lifecycle == TrackLifecycle::Confirmed && confirmed_id.is_none() {
            confirmed_id = Some(tr.track_id);
        }
        if f >= 9 {
            let err = ((tr.bbox.x - true_x).powi(2) + (tr.bbox.y - true_y).powi(2)).sqrt();
            assert!(err < 2.0, "frame {f} Kalman error {err:.3} px >= 2.0 px");
        }
        if (f == 7 || f == 8) && tr.lifecycle == TrackLifecycle::Lost {
            assert_eq!(confirmed_id, Some(tr.track_id));
            saw_coast_with_same_id = true;
        }
        assert_eq!(export_callout_anchors(&states, 200, 150).expect("anchors").len(), 1);
    }
    assert!(saw_coast_with_same_id);

    let (w, h) = (64_u32, 64_u32);
    let mut rgba = vec![0_u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let idx = ((y * w + x) * 4) as usize;
            let v = if (x + y) % 2 == 0 { 240 } else { 16 };
            rgba[idx..idx + 4].copy_from_slice(&[v, v, v, 255]);
        }
    }
    let before = rgba.clone();
    let var_before = luma_variance(&rgba, w, 16, 16, 48, 48);
    let bbox = BBox2D { x: 16.0, y: 16.0, width: 32.0, height: 32.0 };
    apply_privacy_blur_to_rgba8(
        &mut rgba, w, h, &[bbox],
        &PrivacyBlurConfig { mode: PrivacyBlurMode::Pixelate { block_size_px: 8 }, feather_px: 0, strength: 1.0 },
    ).expect("privacy blur");
    let var_after = luma_variance(&rgba, w, 16, 16, 48, 48);
    assert!(var_after < var_before * 0.2, "variance drop must exceed 80% ({var_before} -> {var_after})");
    for y in 0..h {
        for x in 0..w {
            if !(16..48).contains(&x) || !(16..48).contains(&y) {
                let idx = ((y * w + x) * 4) as usize;
                assert_eq!(&rgba[idx..idx + 4], &before[idx..idx + 4], "outside box mutated");
            }
        }
    }
}

#[test]
fn m27_3_true_peak_limiter_isp_and_passthrough_gate() {
    let sr = 48_000_u32;
    let isp: Vec<f32> = (0..4_800_usize)
        .map(|n| {
            (std::f64::consts::SQRT_2 * ((n as f64) * std::f64::consts::FRAC_PI_2 + FRAC_PI_4).sin())
                as f32
        })
        .collect();
    let cfg = TruePeakLimiterConfig { ceiling_dbtp: -1.0, ..TruePeakLimiterConfig::default() };
    let (_out, rep) = apply_bs1770_true_peak_limiter(&isp, sr, 1, &cfg).expect("limit isp");
    assert!(rep.input_true_peak_dbtp > 2.5);
    assert!(rep.output_true_peak_dbtp <= -0.95, "got {}", rep.output_true_peak_dbtp);
    assert!(rep.samples_attenuated > 0);

    let amp = 10.0_f64.powf(-12.0 / 20.0);
    let quiet: Vec<f32> = (0..4_800_usize)
        .map(|n| (amp * (TAU * 1_000.0 * n as f64 / sr as f64).sin()) as f32)
        .collect();
    let (q_out, q_rep) = apply_bs1770_true_peak_limiter(&quiet, sr, 1, &cfg).expect("quiet");
    assert_eq!(q_rep.samples_attenuated, 0);
    assert_eq!(q_out, quiet);
}

#[test]
fn m27_4_markers_ntsc_ripple_six_cases_youtube_and_undo_redo_gate() {
    let mk = |id: &str, pos: RationalTime, dur: Option<RationalTime>, cat: MarkerCategory| TimelineMarker {
        id: id.into(), position: pos, duration: dur, label: id.into(), note: String::new(),
        color: MarkerColor::Blue, category: cat, status: MarkerStatus::Open,
        linked_track_id: None, linked_clip_id: None,
    };
    let s = |v: i64| RationalTime::new(v, 1).expect("sec");

    let mut ntsc_track = MarkerTrack::new();
    let init_pos = RationalTime::from_frames(100, 30_000, 1_001).expect("init");
    ntsc_track.add(mk("m", init_pos, None, MarkerCategory::Review)).expect("add");
    let frame = RationalTime::from_frames(1, 30_000, 1_001).expect("frame");
    for _ in 0..100 {
        apply_ripple_edit(&mut ntsc_track, RationalTime::ZERO, frame).expect("ripple");
    }
    assert_eq!(
        ntsc_track.get("m").expect("m").position,
        RationalTime::from_frames(200, 30_000, 1_001).expect("expected")
    );

    let mut track = MarkerTrack::new();
    for (id, start, dur) in [
        ("r1_before", 2, 5), ("r2_left", 6, 8), ("r3_inside", 12, 4),
        ("r4_span", 5, 25), ("r5_right", 15, 10), ("r6_after", 25, 5),
    ] {
        track.add(mk(id, s(start), Some(s(dur)), MarkerCategory::Review)).expect(id);
    }
    let rep = apply_ripple_edit(&mut track, s(10), s(-10)).expect("delete");
    assert_eq!(rep.removed_ids, vec!["r3_inside".to_string()]);
    assert_eq!(track.get("r1_before").expect("r1").duration, Some(s(5)));
    assert_eq!(track.get("r2_left").expect("r2").duration, Some(s(4)));
    assert!(track.get("r3_inside").is_none());
    assert_eq!(track.get("r4_span").expect("r4").duration, Some(s(15)));
    assert_eq!(track.get("r5_right").expect("r5").position, s(10));
    assert_eq!(track.get("r5_right").expect("r5").duration, Some(s(5)));
    assert_eq!(track.get("r6_after").expect("r6").position, s(15));

    let mut engine = TimelineEngine::new();
    for (id, sec) in [("c0", 0), ("c1", 15), ("c2", 30)] {
        execute_marker_command(&mut engine, MarkerCommand::Add(mk(id, s(sec), None, MarkerCategory::Chapter)))
            .expect(id);
    }
    assert!(generate_chapters(&engine.snapshot().markers).valid_youtube);
    engine.execute(TimelineCommand::Undo).expect("undo");
    assert!(!generate_chapters(&engine.snapshot().markers).valid_youtube);
    engine.execute(TimelineCommand::Redo).expect("redo");
    assert!(generate_chapters(&engine.snapshot().markers).valid_youtube);
}

#[test]
fn m27_5_adm_presets_wav_odd_length_roundtrip_and_security_gate() {
    for doc in [preset_direct_speakers_5_1(), preset_atmos_7_1_4_with_object(), preset_hoa_ambix()] {
        assert!(validate_adm(&doc).valid, "preset must validate");
        let wav = minimal_wav_with_data_len(33);
        let embedded = embed_adm_in_wav_bytes(&wav, &doc).expect("embed");
        let extracted = extract_adm_from_wav_bytes(&embedded).expect("extract");
        assert!(validate_adm(&extracted).valid, "roundtrip must validate");
        assert_eq!(extracted.chna.num_uids, doc.chna.num_uids);
    }
    assert!(decode_axml("<!DOCTYPE a [<!ENTITY x SYSTEM \"file:///etc/passwd\">]><a/>").is_err());
    assert!(decode_axml("<ebuCoreMain>\0</ebuCoreMain>").is_err());
    let mut deep = String::new();
    for i in 0..34 { deep.push_str(&format!("<n{i}>")); }
    for i in (0..34).rev() { deep.push_str(&format!("</n{i}>")); }
    assert!(decode_axml(&deep).is_err(), "XML depth > 32 must fail closed");
}
