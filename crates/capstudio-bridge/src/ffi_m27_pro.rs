// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI FFI exports for Milestone 27.6 — M27 Pro Engines (`#102–#106`).

use std::f64::consts::{FRAC_PI_4, TAU};
use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_api::RationalTime;
use capstudio_audio::{TruePeakLimiterConfig, apply_bs1770_true_peak_limiter};
use capstudio_interchange::{
    decode_axml, embed_adm_in_wav_bytes, encode_axml, encode_chna, extract_adm_from_wav_bytes,
    preset_atmos_7_1_4_with_object, preset_direct_speakers_5_1, preset_hoa_ambix, validate_adm,
};
use capstudio_shaders::{
    BloomMotionBlurConfig, apply_bloom_motion_blur_rgba8, validate_bloom_motion_blur_wgsl,
};
use capstudio_timeline::{
    MarkerCategory, MarkerColor, MarkerCommand, MarkerStatus, TimelineEngine, TimelineMarker,
    apply_ripple_edit, execute_marker_command, export_chapters_csv, export_markers_edl_notes,
    generate_chapters,
};
use capstudio_vfx::{
    BBox2D, Detection, MultiObjectTracker, MultiObjectTrackerConfig, PrivacyBlurConfig,
    PrivacyBlurMode, TrackLifecycle, apply_privacy_blur_to_rgba8, export_callout_anchors,
};
use serde::Deserialize;
use serde_json::json;

use crate::ffi_abi::{error_json, into_c_string};
use crate::ffi_contract::MAX_FFI_PAYLOAD_BYTES;

fn d_bloom_dim() -> u32 { 32 } fn d_thresh() -> f32 { 0.75 } fn d_knee() -> f32 { 0.25 }
fn d_bloom_r() -> u32 { 6 } fn d_anam() -> f32 { 4.0 } fn d_bloom_i() -> f32 { 1.2 }
fn d_tint() -> [f32; 3] { [1.0, 0.85, 0.65] } fn d_shutter_len() -> f32 { 4.0 }
fn d_shutter_samples() -> u32 { 7 } fn d_trk_dim() -> u32 { 128 } fn d_frames() -> usize { 8 }
fn d_occ() -> usize { 4 } fn d_pix() -> String { "pixelate".to_string() }
fn d_blk() -> u32 { 8 } fn d_box_r() -> u32 { 4 } fn d_feather() -> u32 { 2 }
fn d_sr() -> u32 { 48_000 } fn d_ch() -> usize { 2 } fn d_dur_ms() -> u32 { 250 }
fn d_ceil() -> f64 { -1.0 } fn d_look() -> f64 { 2.0 } fn d_fast() -> f64 { 25.0 }
fn d_slow() -> f64 { 250.0 } fn d_sig() -> String { "isp_sine".to_string() }
fn d_fps_num() -> i64 { 30_000 } fn d_fps_den() -> i64 { 1_001 }
fn d_ripple() -> i64 { 30 } fn d_edit_start() -> i64 { 300 } fn d_true() -> bool { true }
fn d_preset() -> String { "atmos_7_1_4_with_object".to_string() }

#[derive(Debug, Deserialize)]
struct AnamorphicGlowReq {
    #[serde(default = "d_bloom_dim")] width: u32,
    #[serde(default = "d_bloom_dim")] height: u32,
    #[serde(default = "d_thresh")] threshold: f32,
    #[serde(default = "d_knee")] knee: f32,
    #[serde(default = "d_bloom_r")] bloom_radius_px: u32,
    #[serde(default = "d_anam")] anamorphic_ratio: f32,
    #[serde(default = "d_bloom_i")] bloom_intensity: f32,
    #[serde(default = "d_tint")] tint_rgb: [f32; 3],
    #[serde(default = "d_shutter_len")] shutter_length_px: f32,
    #[serde(default)] shutter_angle_rad: f32,
    #[serde(default = "d_shutter_samples")] shutter_samples: u32,
}

#[derive(Debug, Deserialize)]
struct KalmanTrackReq {
    #[serde(default = "d_trk_dim")] width: u32,
    #[serde(default = "d_trk_dim")] height: u32,
    #[serde(default = "d_frames")] frames: usize,
    #[serde(default = "d_occ")] occlusion_frame: usize,
    #[serde(default = "d_pix")] privacy_mode: String,
    #[serde(default = "d_blk")] block_size_px: u32,
    #[serde(default = "d_box_r")] box_radius_px: u32,
    #[serde(default = "d_feather")] feather_px: u32,
}

#[derive(Debug, Deserialize)]
struct TruePeakReq {
    #[serde(default = "d_sr")] sample_rate: u32,
    #[serde(default = "d_ch")] channels: usize,
    #[serde(default = "d_dur_ms")] duration_ms: u32,
    #[serde(default = "d_ceil")] ceiling_dbtp: f64,
    #[serde(default = "d_look")] lookahead_ms: f64,
    #[serde(default = "d_fast")] fast_release_ms: f64,
    #[serde(default = "d_slow")] slow_release_ms: f64,
    #[serde(default = "d_sig")] test_signal: String,
}

#[derive(Debug, Deserialize)]
struct MarkerSyncReq {
    #[serde(default = "d_fps_num")] fps_num: i64,
    #[serde(default = "d_fps_den")] fps_den: i64,
    #[serde(default = "d_ripple")] ripple_delta_frames: i64,
    #[serde(default = "d_edit_start")] edit_start_frames: i64,
    #[serde(default = "d_true")] include_csv: bool,
    #[serde(default = "d_true")] include_edl: bool,
}

#[derive(Debug, Deserialize)]
struct AdmBwfReq {
    #[serde(default = "d_preset")] preset: String,
    #[serde(default = "d_true")] embed_wav_roundtrip: bool,
    #[serde(default)] custom_axml: Option<String>,
}

fn parse_req<T: for<'de> Deserialize<'de>>(raw: &str, label: &str) -> Result<T, String> {
    if raw.trim().is_empty() { return Err(format!("{label} request JSON must not be empty")); }
    serde_json::from_str(raw).map_err(|err| format!("invalid {label} JSON: {err}"))
}

fn make_impulse_rgba8(width: u32, height: u32) -> Vec<u8> {
    let (cx, cy) = (width / 2, height / 2);
    let mut rgba = vec![16_u8; (width as usize) * (height as usize) * 4];
    for y in 0..height {
        for x in 0..width {
            let p = ((y * width + x) as usize) * 4;
            if x.abs_diff(cx) <= 1 && y.abs_diff(cy) <= 1 {
                rgba[p] = 255;
                rgba[p + 1] = 250;
                rgba[p + 2] = 240;
            }
            rgba[p + 3] = 255;
        }
    }
    rgba
}

fn make_gradient_rgba8(width: u32, height: u32) -> Vec<u8> {
    let mut rgba = Vec::with_capacity((width as usize) * (height as usize) * 4);
    for y in 0..height {
        for x in 0..width {
            let r = ((x * 255) / width.max(1)) as u8;
            let g = ((y * 255) / height.max(1)) as u8;
            rgba.extend_from_slice(&[r, g, ((x + y) * 127 / (width + height).max(1)) as u8, 255]);
        }
    }
    rgba
}

fn handle_anamorphic_glow_blur(request_json: &str) -> Result<String, String> {
    let req: AnamorphicGlowReq = parse_req(request_json, "anamorphic glow blur")?;
    if req.width == 0 || req.height == 0 || req.width > 256 || req.height > 256 {
        return Err("width/height must be in 1..=256".to_string());
    }
    validate_bloom_motion_blur_wgsl().map_err(|e| e.to_string())?;
    let cfg = BloomMotionBlurConfig {
        threshold: req.threshold, knee: req.knee, bloom_radius_px: req.bloom_radius_px,
        anamorphic_ratio: req.anamorphic_ratio, bloom_intensity: req.bloom_intensity,
        tint_rgb: req.tint_rgb, shutter_length_px: req.shutter_length_px,
        shutter_angle_rad: req.shutter_angle_rad, shutter_samples: req.shutter_samples,
    };
    let rgba = make_impulse_rgba8(req.width, req.height);
    let (out, rep) = apply_bloom_motion_blur_rgba8(&rgba, req.width, req.height, &cfg).map_err(|e| e.to_string())?;
    Ok(json!({
        "ok": true,
        "data": {
            "wgsl_validated": true, "width": rep.width, "height": rep.height,
            "identity_bypass": rep.identity_bypass, "bloom_applied": rep.bloom_applied,
            "motion_blur_applied": rep.motion_blur_applied, "bright_pixel_count": rep.bright_pixel_count,
            "peak_bloom_luma": rep.peak_bloom_luma, "output_bytes": out.len(),
        }
    }).to_string())
}

fn handle_kalman_box_track(request_json: &str) -> Result<String, String> {
    let req: KalmanTrackReq = parse_req(request_json, "kalman box track")?;
    if req.width < 16 || req.height < 16 || req.width > 256 || req.height > 256 {
        return Err("width/height must be in 16..=256".to_string());
    }
    if req.frames < 2 || req.frames > 64 { return Err("frames must be in 2..=64".to_string()); }
    let mode_name = req.privacy_mode.to_ascii_lowercase();
    let mode = match mode_name.as_str() {
        "pixelate" => PrivacyBlurMode::Pixelate { block_size_px: req.block_size_px },
        "box_blur" => PrivacyBlurMode::BoxBlur { radius_px: req.box_radius_px },
        other => return Err(format!("unsupported privacy_mode '{other}'")),
    };
    let mut tracker = MultiObjectTracker::new(MultiObjectTrackerConfig::default()).map_err(|e| e.to_string())?;
    let mut frame = make_gradient_rgba8(req.width, req.height);
    let (mut last_tracks, mut coasted_occlusion) = (Vec::new(), false);
    let occ_active = req.occlusion_frame > 0 && req.occlusion_frame < req.frames;
    for idx in 0..req.frames {
        let is_occluded = occ_active && idx == req.occlusion_frame;
        let dets = if is_occluded { Vec::new() } else {
            let x = (12.0 + (idx as f64) * 3.0).min((req.width.saturating_sub(24)) as f64);
            let y = (16.0 + (idx as f64) * 1.5).min((req.height.saturating_sub(24)) as f64);
            vec![Detection { bbox: BBox2D { x, y, width: 20.0, height: 20.0 }, confidence: 0.95, class_id: 1 }]
        };
        let tracks = tracker.step(idx as u64, &dets, Some((&frame, req.width, req.height))).map_err(|e| e.to_string())?;
        if is_occluded && tracks.iter().any(|t| t.missed_frames > 0) { coasted_occlusion = true; }
        last_tracks = tracks;
    }
    let confirmed_tracks = last_tracks.iter().filter(|t| t.lifecycle == TrackLifecycle::Confirmed).count();
    let anchors = export_callout_anchors(&last_tracks, req.width, req.height).map_err(|e| e.to_string())?;
    let boxes: Vec<BBox2D> = last_tracks.iter().map(|t| t.bbox).collect();
    let blur_cfg = PrivacyBlurConfig { mode, feather_px: req.feather_px, strength: 1.0 };
    let privacy_pixels_modified = apply_privacy_blur_to_rgba8(&mut frame, req.width, req.height, &boxes, &blur_cfg).map_err(|e| e.to_string())?;
    Ok(json!({
        "ok": true,
        "data": {
            "frames_processed": req.frames, "confirmed_tracks": confirmed_tracks,
            "callout_anchor_count": anchors.len(), "privacy_pixels_modified": privacy_pixels_modified,
            "privacy_mode": mode_name, "coasted_occlusion": coasted_occlusion,
        }
    }).to_string())
}

fn handle_true_peak_limiter(request_json: &str) -> Result<String, String> {
    let req: TruePeakReq = parse_req(request_json, "true peak limiter")?;
    if req.duration_ms < 10 || req.duration_ms > 2_000 { return Err("duration_ms must be in 10..=2000".to_string()); }
    if req.channels == 0 || req.channels > 16 { return Err("channels must be in 1..=16".to_string()); }
    if !(8_000..=384_000).contains(&req.sample_rate) { return Err("sample_rate must be in 8000..=384000".to_string()); }
    let sig_name = req.test_signal.to_ascii_lowercase();
    let (amp, freq_hz, phase) = match sig_name.as_str() {
        "isp_sine" => (1.0_f64, f64::from(req.sample_rate) / 4.0, FRAC_PI_4),
        "quiet_sine" => (0.25_f64, 1_000.0_f64, 0.0_f64),
        other => return Err(format!("unsupported test_signal '{other}'")),
    };
    let frames = ((u64::from(req.sample_rate) * u64::from(req.duration_ms)) / 1_000).max(1) as usize;
    let total = frames.checked_mul(req.channels).ok_or_else(|| "sample count overflow".to_string())?;
    let sr = f64::from(req.sample_rate);
    let mut samples = Vec::with_capacity(total);
    for n in 0..frames {
        let s = (amp * (TAU * freq_hz * (n as f64) / sr + phase).sin()) as f32;
        for _ in 0..req.channels { samples.push(s); }
    }
    let cfg = TruePeakLimiterConfig {
        ceiling_dbtp: req.ceiling_dbtp, lookahead_ms: req.lookahead_ms,
        fast_release_ms: req.fast_release_ms, slow_release_ms: req.slow_release_ms,
    };
    let (_out, r) = apply_bs1770_true_peak_limiter(&samples, req.sample_rate, req.channels, &cfg).map_err(|e| e.to_string())?;
    let compliant = r.output_true_peak_dbtp <= cfg.ceiling_dbtp + 0.05;
    Ok(json!({
        "ok": true,
        "data": {
            "input_true_peak_dbtp": r.input_true_peak_dbtp, "output_true_peak_dbtp": r.output_true_peak_dbtp,
            "max_gain_reduction_db": r.max_gain_reduction_db, "samples_attenuated": r.samples_attenuated,
            "lookahead_frames": r.lookahead_frames, "total_frames": r.total_frames, "compliant": compliant,
        }
    }).to_string())
}

fn make_marker(
    id: &str, pos_sec: i64, dur_sec: Option<i64>, label: &str, category: MarkerCategory, color: MarkerColor,
) -> Result<TimelineMarker, String> {
    let position = RationalTime::new(pos_sec, 1).map_err(|e| e.to_string())?;
    let duration = dur_sec.map(|d| RationalTime::new(d, 1)).transpose().map_err(|e| e.to_string())?;
    Ok(TimelineMarker {
        id: id.to_string(), position, duration, label: label.to_string(), note: String::new(),
        color, category, status: MarkerStatus::Open, linked_track_id: None, linked_clip_id: None,
    })
}

fn handle_marker_chapter_sync(request_json: &str) -> Result<String, String> {
    let req: MarkerSyncReq = parse_req(request_json, "marker chapter sync")?;
    if req.fps_num <= 0 || req.fps_den <= 0 { return Err("fps_num and fps_den must be > 0".to_string()); }
    let mut engine = TimelineEngine::new();
    let initial = [
        make_marker("ch-1", 0, None, "Intro", MarkerCategory::Chapter, MarkerColor::Blue)?,
        make_marker("ch-2", 15, None, "Demo", MarkerCategory::Chapter, MarkerColor::Blue)?,
        make_marker("ch-3", 35, None, "Outro", MarkerCategory::Chapter, MarkerColor::Blue)?,
        make_marker("rev-1", 12, Some(8), "Trim check", MarkerCategory::Review, MarkerColor::Yellow)?,
    ];
    for m in initial { execute_marker_command(&mut engine, MarkerCommand::Add(m)).map_err(|e| e.to_string())?; }
    let edit_num = req.edit_start_frames.checked_mul(req.fps_den).ok_or_else(|| "edit_start_frames * fps_den overflow".to_string())?;
    let delta_num = req.ripple_delta_frames.checked_mul(req.fps_den).ok_or_else(|| "ripple_delta_frames * fps_den overflow".to_string())?;
    let edit_start = RationalTime::new(edit_num, req.fps_num).map_err(|e| e.to_string())?;
    let delta = RationalTime::new(delta_num, req.fps_num).map_err(|e| e.to_string())?;
    let mut preview_track = engine.snapshot().markers.clone();
    let shift_report = apply_ripple_edit(&mut preview_track, edit_start, delta).map_err(|e| e.to_string())?;
    execute_marker_command(&mut engine, MarkerCommand::RippleEdit { edit_start, delta }).map_err(|e| e.to_string())?;
    let track = &engine.snapshot().markers;
    let chapters = generate_chapters(track);
    let csv_lines = if req.include_csv { export_chapters_csv(&chapters).lines().count() } else { 0 };
    let edl_lines = if req.include_edl { export_markers_edl_notes(track, req.fps_num, req.fps_den).lines().count() } else { 0 };
    Ok(json!({
        "ok": true,
        "data": {
            "marker_count": track.len(), "shifted_count": shift_report.shifted_count,
            "shortened_count": shift_report.shortened_count, "removed_count": shift_report.removed_ids.len(),
            "chapter_count": chapters.entries.len(), "valid_youtube": chapters.valid_youtube,
            "youtube_text": chapters.youtube_text, "csv_lines": csv_lines, "edl_lines": edl_lines,
        }
    }).to_string())
}

fn minimal_pcm_wav_bytes() -> Vec<u8> {
    let data_bytes = 32_u32;
    let mut wav = Vec::with_capacity(44 + data_bytes as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16_u32.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes());
    wav.extend_from_slice(&48_000_u32.to_le_bytes());
    wav.extend_from_slice(&96_000_u32.to_le_bytes());
    wav.extend_from_slice(&2_u16.to_le_bytes());
    wav.extend_from_slice(&16_u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());
    wav.resize(44 + data_bytes as usize, 0);
    wav
}

fn handle_adm_bwf_validate(request_json: &str) -> Result<String, String> {
    let req: AdmBwfReq = parse_req(request_json, "ADM BWF validate")?;
    let preset_name = req.preset.to_ascii_lowercase();
    let doc = if let Some(xml) = req.custom_axml {
        decode_axml(&xml).map_err(|e| e.to_string())?
    } else {
        match preset_name.as_str() {
            "direct_speakers_5_1" => preset_direct_speakers_5_1(),
            "atmos_7_1_4_with_object" => preset_atmos_7_1_4_with_object(),
            "hoa_ambix" => preset_hoa_ambix(),
            other => return Err(format!("unsupported preset '{other}'")),
        }
    };
    let axml = encode_axml(&doc).map_err(|e| e.to_string())?;
    let chna = encode_chna(&doc.chna).map_err(|e| e.to_string())?;
    let report = validate_adm(&doc);
    let wav_roundtrip_ok = if req.embed_wav_roundtrip {
        let embedded = embed_adm_in_wav_bytes(&minimal_pcm_wav_bytes(), &doc).map_err(|e| e.to_string())?;
        let extracted = extract_adm_from_wav_bytes(&embedded).map_err(|e| e.to_string())?;
        validate_adm(&extracted).valid
    } else {
        false
    };
    Ok(json!({
        "ok": true,
        "data": {
            "preset": preset_name, "valid": report.valid, "programme_count": report.programme_count,
            "object_count": report.object_count, "track_uid_count": report.track_uid_count,
            "chna_uid_count": report.chna_uid_count, "issue_count": report.issues.len(),
            "axml_bytes": axml.len(), "chna_bytes": chna.len(), "wav_roundtrip_ok": wav_roundtrip_ok,
        }
    }).to_string())
}

fn invoke_m27_json_ffi(symbol: &str, req_json: *const c_char, handler: fn(&str) -> Result<String, String>) -> *mut c_char {
    catch_unwind(AssertUnwindSafe(|| {
        if req_json.is_null() { return error_json("req_json pointer must not be null"); }
        // SAFETY: Caller guarantees a valid NUL-terminated C string when non-null.
        let raw = unsafe { CStr::from_ptr(req_json) };
        if raw.to_bytes().len() > MAX_FFI_PAYLOAD_BYTES {
            return error_json(&format!("req_json payload length {} exceeds MAX_FFI_PAYLOAD_BYTES ({MAX_FFI_PAYLOAD_BYTES})", raw.to_bytes().len()));
        }
        let Ok(spec) = raw.to_str() else { return error_json("req_json must be valid UTF-8"); };
        match handler(spec) { Ok(payload) => into_c_string(&payload), Err(msg) => error_json(&msg) }
    })).unwrap_or_else(|_| error_json(&format!("panic caught inside {symbol}")))
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_anamorphic_glow_blur_json(req_json: *const c_char) -> *mut c_char {
    invoke_m27_json_ffi("capstudio_anamorphic_glow_blur_json", req_json, handle_anamorphic_glow_blur)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_kalman_box_track_json(req_json: *const c_char) -> *mut c_char {
    invoke_m27_json_ffi("capstudio_kalman_box_track_json", req_json, handle_kalman_box_track)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_true_peak_limiter_json(req_json: *const c_char) -> *mut c_char {
    invoke_m27_json_ffi("capstudio_true_peak_limiter_json", req_json, handle_true_peak_limiter)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_marker_chapter_sync_json(req_json: *const c_char) -> *mut c_char {
    invoke_m27_json_ffi("capstudio_marker_chapter_sync_json", req_json, handle_marker_chapter_sync)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_adm_bwf_validate_json(req_json: *const c_char) -> *mut c_char {
    invoke_m27_json_ffi("capstudio_adm_bwf_validate_json", req_json, handle_adm_bwf_validate)
}
