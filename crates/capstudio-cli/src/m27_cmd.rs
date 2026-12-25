// SPDX-License-Identifier: Apache-2.0

//! M27.7 — Headless CLI Parity Subcommands (`bloom-blur-demo`, `kalman-track-demo`,
//! `true-peak-limit-demo`, `markers-chapters-demo`, `adm-bwf-demo`).

use std::f64::consts::FRAC_PI_4;

use capstudio_api::RationalTime;
use capstudio_audio::{TruePeakLimiterConfig, apply_bs1770_true_peak_limiter};
use capstudio_interchange::{
    embed_adm_in_wav_bytes, encode_axml, encode_chna, extract_adm_from_wav_bytes,
    preset_atmos_7_1_4_with_object, validate_adm,
};
use capstudio_shaders::{
    BloomMotionBlurConfig, apply_bloom_motion_blur_rgba8, validate_bloom_motion_blur_wgsl,
};
use capstudio_timeline::{
    MarkerCategory, MarkerColor, MarkerCommand, MarkerStatus, TimelineEngine, TimelineMarker,
    execute_marker_command, export_chapters_csv, export_markers_edl_notes, generate_chapters,
};
use capstudio_vfx::{
    BBox2D, Detection, MultiObjectTracker, MultiObjectTrackerConfig, PrivacyBlurConfig,
    PrivacyBlurMode, TrackLifecycle, apply_privacy_blur_to_rgba8, export_callout_anchors,
};
use serde_json::{Value, json};

const SCHEMA_VERSION: u32 = 1;

/// Dispatches M27 subcommands, returning `None` when `cmd` does not match an M27 command.
pub fn try_run_m27_command(cmd: &str, args: &[String]) -> Option<Result<(), String>> {
    match cmd {
        "bloom-blur-demo" => Some(run_bloom_blur_demo(args)),
        "kalman-track-demo" => Some(run_kalman_track_demo(args)),
        "true-peak-limit-demo" => Some(run_true_peak_limit_demo(args)),
        "markers-chapters-demo" => Some(run_markers_chapters_demo(args)),
        "adm-bwf-demo" => Some(run_adm_bwf_demo(args)),
        _ => None,
    }
}

fn check_optional_json_flag(cmd: &str, args: &[String]) -> Result<(), String> {
    for arg in args {
        if arg != "--json" {
            return Err(format!("unknown {cmd} flag '{arg}'"));
        }
    }
    Ok(())
}

fn emit_json(payload: &Value) {
    println!("{payload}");
}

fn run_bloom_blur_demo(args: &[String]) -> Result<(), String> {
    check_optional_json_flag("bloom-blur-demo", args)?;
    validate_bloom_motion_blur_wgsl().map_err(|e| format!("WGSL validation failed: {e}"))?;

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

    let cfg = BloomMotionBlurConfig {
        threshold: 0.4, knee: 0.2, bloom_radius_px: 6, anamorphic_ratio: 4.0,
        bloom_intensity: 1.5, tint_rgb: [1.0, 0.9, 0.8],
        shutter_length_px: 4.0, shutter_angle_rad: 0.0, shutter_samples: 5,
    };
    let (out, report) =
        apply_bloom_motion_blur_rgba8(&frame, w, h, &cfg).map_err(|e| e.to_string())?;
    let h_energy: u64 = (0..w).filter(|&x| x.abs_diff(cx) > 2)
        .map(|x| u64::from(out[((cy * w + x) * 4) as usize])).sum();
    let v_energy: u64 = (0..h).filter(|&y| y.abs_diff(cy) > 2)
        .map(|y| u64::from(out[((y * w + cx) * 4) as usize])).sum();

    emit_json(&json!({
        "schema_version": SCHEMA_VERSION, "ok": true, "wgsl_validated": true,
        "width": report.width, "height": report.height,
        "identity_bypass": report.identity_bypass, "bloom_applied": report.bloom_applied,
        "motion_blur_applied": report.motion_blur_applied,
        "bright_pixel_count": report.bright_pixel_count,
        "peak_bloom_luma": report.peak_bloom_luma,
        "horizontal_energy": h_energy, "vertical_energy": v_energy,
    }));
    Ok(())
}

fn run_kalman_track_demo(args: &[String]) -> Result<(), String> {
    check_optional_json_flag("kalman-track-demo", args)?;
    let (w, h) = (160_u32, 120_u32);
    let mut tracker = MultiObjectTracker::new(MultiObjectTrackerConfig {
        min_confirm_hits: 2, max_missed_frames: 5, ..MultiObjectTrackerConfig::default()
    }).map_err(|e| e.to_string())?;

    let mut confirmed_id: Option<u64> = None;
    let mut coasted_same_id = false;
    let mut last_tracks = Vec::new();
    for frame_idx in 0_u64..8 {
        let dets = if frame_idx == 4 || frame_idx == 5 {
            Vec::new()
        } else {
            vec![Detection {
                bbox: BBox2D { x: 20.0 + frame_idx as f64 * 4.0, y: 30.0, width: 28.0, height: 28.0 },
                confidence: 0.95, class_id: 1,
            }]
        };
        let tracks = tracker.step(frame_idx, &dets, None).map_err(|e| e.to_string())?;
        if let Some(tr) = tracks.first() {
            if tr.lifecycle == TrackLifecycle::Confirmed && confirmed_id.is_none() {
                confirmed_id = Some(tr.track_id);
            }
            if (frame_idx == 4 || frame_idx == 5)
                && tr.lifecycle == TrackLifecycle::Lost
                && confirmed_id == Some(tr.track_id)
            {
                coasted_same_id = true;
            }
        }
        last_tracks = tracks;
    }

    let anchors = export_callout_anchors(&last_tracks, w, h).map_err(|e| e.to_string())?;
    let mut rgba = vec![0_u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let idx = ((y * w + x) * 4) as usize;
            let checker = if ((x / 2) + (y / 2)) % 2 == 0 { 220 } else { 30 };
            rgba[idx..idx + 4].copy_from_slice(&[checker, checker, checker, 255]);
        }
    }
    let boxes: Vec<BBox2D> = last_tracks.iter().map(|t| t.bbox).collect();
    let blur_cfg = PrivacyBlurConfig {
        mode: PrivacyBlurMode::Pixelate { block_size_px: 12 }, feather_px: 0, strength: 1.0,
    };
    let pixels_blurred = apply_privacy_blur_to_rgba8(&mut rgba, w, h, &boxes, &blur_cfg)
        .map_err(|e| e.to_string())?;

    emit_json(&json!({
        "schema_version": SCHEMA_VERSION, "ok": true, "frames_processed": 8,
        "track_count": last_tracks.len(), "coasted_same_id": coasted_same_id,
        "callout_anchor_count": anchors.len(), "privacy_blur_pixels_touched": pixels_blurred,
    }));
    Ok(())
}

fn run_true_peak_limit_demo(args: &[String]) -> Result<(), String> {
    check_optional_json_flag("true-peak-limit-demo", args)?;
    let (sr, frames) = (48_000_u32, 4_800_usize);
    let isp_sine: Vec<f32> = (0..frames)
        .map(|n| {
            (std::f64::consts::SQRT_2 * ((n as f64) * std::f64::consts::FRAC_PI_2 + FRAC_PI_4).sin())
                as f32
        })
        .collect();
    let cfg = TruePeakLimiterConfig { ceiling_dbtp: -1.0, ..TruePeakLimiterConfig::default() };
    let (_out, report) =
        apply_bs1770_true_peak_limiter(&isp_sine, sr, 1, &cfg).map_err(|e| e.to_string())?;

    emit_json(&json!({
        "schema_version": SCHEMA_VERSION, "ok": true, "sample_rate_hz": sr,
        "ceiling_dbtp": cfg.ceiling_dbtp,
        "input_true_peak_dbtp": report.input_true_peak_dbtp,
        "output_true_peak_dbtp": report.output_true_peak_dbtp,
        "max_gain_reduction_db": report.max_gain_reduction_db,
        "samples_attenuated": report.samples_attenuated, "total_frames": report.total_frames,
    }));
    Ok(())
}

fn run_markers_chapters_demo(args: &[String]) -> Result<(), String> {
    check_optional_json_flag("markers-chapters-demo", args)?;
    let mut engine = TimelineEngine::new();
    let mk = |id: &str, pos: RationalTime, label: &str| TimelineMarker {
        id: id.into(), position: pos, duration: None, label: label.into(),
        note: "demo note".into(), color: MarkerColor::Blue, category: MarkerCategory::Chapter,
        status: MarkerStatus::Open, linked_track_id: None, linked_clip_id: None,
    };
    let t15 = RationalTime::new(15, 1).map_err(|e| e.to_string())?;
    let t30 = RationalTime::new(30, 1).map_err(|e| e.to_string())?;
    for (id, pos, label) in [("ch0", RationalTime::ZERO, "Intro"), ("ch1", t15, "Setup"), ("ch2", t30, "Wrap Up")] {
        execute_marker_command(&mut engine, MarkerCommand::Add(mk(id, pos, label)))
            .map_err(|e| e.to_string())?;
    }
    let ntsc_frame = RationalTime::from_frames(1, 30_000, 1_001).map_err(|e| e.to_string())?;
    let edit_start = RationalTime::new(10, 1).map_err(|e| e.to_string())?;
    execute_marker_command(&mut engine, MarkerCommand::RippleEdit { edit_start, delta: ntsc_frame })
        .map_err(|e| e.to_string())?;

    let snap = engine.snapshot();
    let chapters = generate_chapters(&snap.markers);
    let csv = export_chapters_csv(&chapters);
    let edl = export_markers_edl_notes(&snap.markers, 30_000, 1_001);

    emit_json(&json!({
        "schema_version": SCHEMA_VERSION, "ok": true,
        "marker_count": snap.markers.len(), "chapter_count": chapters.entries.len(),
        "valid_youtube": chapters.valid_youtube, "issue_count": chapters.issues.len(),
        "csv_lines": csv.lines().count(), "edl_note_lines": edl.lines().count(),
    }));
    Ok(())
}

fn minimal_wav_bytes(data_len: usize) -> Vec<u8> {
    let mut wav = Vec::with_capacity(44 + data_len + 1);
    let riff_size = (36 + data_len + (data_len & 1)) as u32;
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&riff_size.to_le_bytes());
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
    wav.resize(44 + data_len, 0_u8);
    if !data_len.is_multiple_of(2) {
        wav.push(0_u8);
    }
    wav
}

fn run_adm_bwf_demo(args: &[String]) -> Result<(), String> {
    check_optional_json_flag("adm-bwf-demo", args)?;
    let doc = preset_atmos_7_1_4_with_object();
    let val_report = validate_adm(&doc);
    let axml = encode_axml(&doc).map_err(|e| e.to_string())?;
    let chna = encode_chna(&doc.chna).map_err(|e| e.to_string())?;
    let wav = minimal_wav_bytes(32);
    let embedded = embed_adm_in_wav_bytes(&wav, &doc).map_err(|e| e.to_string())?;
    let extracted = extract_adm_from_wav_bytes(&embedded).map_err(|e| e.to_string())?;
    let rt_report = validate_adm(&extracted);

    emit_json(&json!({
        "schema_version": SCHEMA_VERSION, "ok": val_report.valid && rt_report.valid,
        "valid": val_report.valid, "roundtrip_valid": rt_report.valid,
        "programme_count": val_report.programme_count, "object_count": val_report.object_count,
        "track_uid_count": val_report.track_uid_count, "chna_uid_count": val_report.chna_uid_count,
        "axml_bytes": axml.len(), "chna_bytes": chna.len(), "embedded_wav_bytes": embedded.len(),
    }));
    Ok(())
}
