// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI FFI exports for Milestone 24.6 — M24 Pro Engines (`#87–#91`).

use std::f64::consts::TAU;
use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_audio::phase_vocoder_stretch::{
    PhaseVocoderConfig, PhaseVocoderRequest, process_phase_vocoder_stretch,
};
use capstudio_interchange::bwf_ixml_meta::{
    BextV2Metadata, IxmlMetadata, IxmlTrack, emit_bwf_wav_bytes, parse_bwf_wav_bytes,
};
use capstudio_shaders::lens_distortion::{
    LensBorderMode, LensDistortionMode, LensDistortionParams, apply_lens_distortion_rgba8,
    validate_lens_distortion_wgsl,
};
use capstudio_timeline::reconform_diff::{
    ReconformClip, ReconformConfig, ReconformDeltaKind, compute_reconform_diff,
};
use capstudio_vfx::guided_filter_matte::{
    GuidedGuidanceMode, GuidedMatteConfig, MatteMorphology, refine_matte_rgba8,
};
use serde::Deserialize;
use serde_json::json;

use crate::ffi_abi::{error_json, into_c_string};
use crate::ffi_contract::MAX_FFI_PAYLOAD_BYTES;

fn d_dim() -> u32 { 32 }
fn d_k1() -> f64 { -0.18 }
fn d_one_f64() -> f64 { 1.0 }
fn d_true() -> bool { true }
fn d_mode_undistort() -> String { "undistort".to_string() }
fn d_radius() -> u32 { 4 }
fn d_eps() -> f64 { 1e-3 }
fn d_guidance_rgb() -> String { "rgb".to_string() }
fn d_morph_none() -> String { "none".to_string() }
fn d_sr() -> u32 { 48_000 }
fn d_stretch() -> f32 { 1.25 }
fn d_project() -> String { "CapStudio Production".to_string() }
fn d_scene() -> String { "12A".to_string() }
fn d_take() -> String { "2".to_string() }
fn d_tc_rate() -> String { "24000/1001".to_string() }
fn d_lufs_centi() -> i16 { -2300 }

#[derive(Debug, Deserialize)]
struct LensDistortionReq {
    #[serde(default = "d_dim")] width: u32,
    #[serde(default = "d_dim")] height: u32,
    #[serde(default = "d_k1")] k1: f64,
    #[serde(default)] k2: f64,
    #[serde(default)] k3: f64,
    #[serde(default)] p1: f64,
    #[serde(default)] p2: f64,
    #[serde(default = "d_one_f64")] zoom: f64,
    #[serde(default = "d_true")] auto_crop_black_borders: bool,
    #[serde(default = "d_mode_undistort")] mode: String,
}

#[derive(Debug, Deserialize)]
struct GuidedMatteReq {
    #[serde(default = "d_dim")] width: u32,
    #[serde(default = "d_dim")] height: u32,
    #[serde(default = "d_radius")] radius: u32,
    #[serde(default = "d_eps")] eps: f64,
    #[serde(default = "d_guidance_rgb")] guidance_mode: String,
    #[serde(default = "d_morph_none")] morphology: String,
    #[serde(default)] morph_radius: u32,
}

#[derive(Debug, Deserialize)]
struct PhaseVocoderReq {
    #[serde(default = "d_sr")] sample_rate_hz: u32,
    #[serde(default = "d_stretch")] stretch_ratio: f32,
    #[serde(default)] pitch_semitones: f32,
    #[serde(default = "d_true")] phase_lock: bool,
    #[serde(default = "d_true")] transient_reset: bool,
    #[serde(default)] samples: Option<Vec<f32>>,
}

#[derive(Debug, Deserialize)]
struct ReconformReq {
    #[serde(default)] old_clips: Option<Vec<ReconformClip>>,
    #[serde(default)] new_clips: Option<Vec<ReconformClip>>,
    #[serde(default = "d_true")] include_unchanged: bool,
}

#[derive(Debug, Deserialize)]
struct BwfIxmlReq {
    #[serde(default = "d_project")] project: String,
    #[serde(default = "d_scene")] scene: String,
    #[serde(default = "d_take")] take: String,
    #[serde(default = "d_tc_rate")] timecode_rate: String,
    #[serde(default)] time_reference: u64,
    #[serde(default = "d_lufs_centi")] loudness_value: i16,
    #[serde(default = "d_sr")] sample_rate_hz: u32,
}

fn parse_req<T: for<'de> Deserialize<'de>>(raw: &str, label: &str) -> Result<T, String> {
    if raw.trim().is_empty() {
        return Err(format!("{label} request JSON must not be empty"));
    }
    serde_json::from_str(raw).map_err(|err| format!("invalid {label} JSON: {err}"))
}

fn handle_lens_distortion(request_json: &str) -> Result<String, String> {
    let req: LensDistortionReq = parse_req(request_json, "lens distortion")?;
    if req.width == 0 || req.height == 0 || req.width > 256 || req.height > 256 {
        return Err("lens distortion FFI preview width/height must be in 1..=256".to_string());
    }
    let mode = match req.mode.to_ascii_lowercase().as_str() {
        "undistort" => LensDistortionMode::Undistort,
        "distort" => LensDistortionMode::Distort,
        other => return Err(format!("unsupported lens distortion mode '{other}'")),
    };
    validate_lens_distortion_wgsl().map_err(|e| e.to_string())?;
    let params = LensDistortionParams {
        k1: req.k1,
        k2: req.k2,
        k3: req.k3,
        p1: req.p1,
        p2: req.p2,
        zoom: req.zoom,
        mode,
        border_mode: LensBorderMode::Black,
        auto_crop_black_borders: req.auto_crop_black_borders,
        ..LensDistortionParams::default()
    };
    let pixels = (req.width as usize) * (req.height as usize);
    let mut rgba = Vec::with_capacity(pixels * 4);
    for y in 0..req.height {
        for x in 0..req.width {
            let r = ((x * 255) / req.width.max(1)) as u8;
            let g = ((y * 255) / req.height.max(1)) as u8;
            rgba.extend_from_slice(&[r, g, 128, 255]);
        }
    }
    let (_out, rep) = apply_lens_distortion_rgba8(&rgba, req.width, req.height, &params)
        .map_err(|e| e.to_string())?;
    Ok(json!({
        "ok": true,
        "data": {
            "wgsl_validated": true,
            "width": rep.width,
            "height": rep.height,
            "mode": req.mode.to_ascii_lowercase(),
            "effective_zoom": rep.effective_zoom,
            "max_roundtrip_error": rep.max_roundtrip_error,
            "out_of_bounds_pixels": rep.out_of_bounds_pixels,
            "valid_pixel_ratio": rep.valid_pixel_ratio,
            "auto_crop_applied": rep.auto_crop_applied,
        }
    })
    .to_string())
}

fn handle_guided_matte(request_json: &str) -> Result<String, String> {
    let req: GuidedMatteReq = parse_req(request_json, "guided matte")?;
    if req.width == 0 || req.height == 0 || req.width > 256 || req.height > 256 {
        return Err("guided matte FFI preview width/height must be in 1..=256".to_string());
    }
    let guidance_mode = match req.guidance_mode.to_ascii_lowercase().as_str() {
        "rgb" => GuidedGuidanceMode::Rgb,
        "luma" => GuidedGuidanceMode::Luma,
        other => return Err(format!("unsupported guidance_mode '{other}'")),
    };
    let morphology = match req.morphology.to_ascii_lowercase().as_str() {
        "none" => MatteMorphology::None,
        "erode" => MatteMorphology::Erode,
        "dilate" => MatteMorphology::Dilate,
        "open" => MatteMorphology::Open,
        "close" => MatteMorphology::Close,
        other => return Err(format!("unsupported morphology '{other}'")),
    };
    let cfg = GuidedMatteConfig {
        radius: req.radius,
        eps: req.eps,
        guidance_mode,
        morphology,
        morph_radius: req.morph_radius,
    };
    let pixels = (req.width as usize) * (req.height as usize);
    let mut guide = Vec::with_capacity(pixels * 4);
    let mut coarse = Vec::with_capacity(pixels);
    for _y in 0..req.height {
        for x in 0..req.width {
            let fg = x >= req.width / 2;
            guide.extend_from_slice(if fg { &[220, 60, 40, 255] } else { &[30, 140, 210, 255] });
            coarse.push(if x + 2 >= req.width / 2 { 1.0_f32 } else { 0.0_f32 });
        }
    }
    let res = refine_matte_rgba8(&guide, &coarse, req.width, req.height, &cfg)
        .map_err(|e| e.to_string())?;
    let m = res.metrics;
    Ok(json!({
        "ok": true,
        "data": {
            "width": m.width,
            "height": m.height,
            "radius": m.radius,
            "eps": m.eps,
            "guidance_mode": req.guidance_mode.to_ascii_lowercase(),
            "mean_alpha_before": m.mean_alpha_before,
            "mean_alpha_after": m.mean_alpha_after,
            "mean_abs_delta": m.mean_abs_delta,
            "soft_edge_ratio": m.soft_edge_ratio,
        }
    })
    .to_string())
}

fn handle_phase_vocoder(request_json: &str) -> Result<String, String> {
    let req: PhaseVocoderReq = parse_req(request_json, "phase vocoder")?;
    const MAX_PHASE_VOCODER_SAMPLES: usize = 48_000 * 10;
    let samples = req.samples.unwrap_or_else(|| {
        (0..4_096)
            .map(|i| ((TAU * 440.0 * i as f64 / f64::from(req.sample_rate_hz.max(1))).sin() * 0.5) as f32)
            .collect()
    });
    if samples.len() > MAX_PHASE_VOCODER_SAMPLES {
        return Err(format!("phase vocoder samples {} exceed {MAX_PHASE_VOCODER_SAMPLES} cap", samples.len()));
    }
    let pv_req = PhaseVocoderRequest {
        samples,
        sample_rate: req.sample_rate_hz,
        config: PhaseVocoderConfig {
            stretch_ratio: req.stretch_ratio,
            pitch_semitones: req.pitch_semitones,
            phase_lock: req.phase_lock,
            transient_reset: req.transient_reset,
            ..PhaseVocoderConfig::default()
        },
    };
    let r = process_phase_vocoder_stretch(&pv_req).map_err(|e| e.to_string())?;
    Ok(json!({
        "ok": true,
        "data": {
            "input_len": r.input_len,
            "output_len": r.output_len,
            "target_len": r.target_len,
            "fft_size": r.fft_size,
            "analysis_hop": r.analysis_hop,
            "synthesis_hop": r.synthesis_hop,
            "stft_frames_processed": r.stft_frames_processed,
            "transient_resets": r.transient_resets,
            "input_peak_abs": r.input_peak_abs,
            "output_peak_abs": r.output_peak_abs,
            "peak_clamped": r.peak_clamped,
        }
    })
    .to_string())
}

fn handle_reconform_diff(request_json: &str) -> Result<String, String> {
    let req: ReconformReq = parse_req(request_json, "reconform diff")?;
    let default_old = vec![
        ReconformClip {
            clip_id: "c1".into(), source_id: "A001".into(), track: "V1".into(),
            src_in: 0, src_out: 100, timeline_in: 0, timeline_out: 100, speed_ratio: 1.0,
        },
        ReconformClip {
            clip_id: "c2".into(), source_id: "A002".into(), track: "V1".into(),
            src_in: 0, src_out: 120, timeline_in: 100, timeline_out: 220, speed_ratio: 1.0,
        },
    ];
    let default_new = vec![
        ReconformClip {
            clip_id: "c1".into(), source_id: "A001".into(), track: "V1".into(),
            src_in: 0, src_out: 100, timeline_in: 0, timeline_out: 100, speed_ratio: 1.0,
        },
        ReconformClip {
            clip_id: "c2".into(), source_id: "A002".into(), track: "V1".into(),
            src_in: 0, src_out: 96, timeline_in: 100, timeline_out: 196, speed_ratio: 1.0,
        },
        ReconformClip {
            clip_id: "c3".into(), source_id: "A003".into(), track: "V1".into(),
            src_in: 0, src_out: 48, timeline_in: 196, timeline_out: 244, speed_ratio: 1.0,
        },
    ];
    let old_clips = req.old_clips.unwrap_or(default_old);
    let new_clips = req.new_clips.unwrap_or(default_new);
    let cfg = ReconformConfig {
        include_unchanged: req.include_unchanged,
        ..ReconformConfig::default()
    };
    let r = compute_reconform_diff(&old_clips, &new_clips, &cfg).map_err(|e| e.to_string())?;
    let changed_events = r
        .events
        .iter()
        .filter(|e| e.kind != ReconformDeltaKind::Unchanged)
        .count();
    Ok(json!({
        "ok": true,
        "data": {
            "myers_distance": r.myers_distance,
            "old_duration": r.old_duration,
            "new_duration": r.new_duration,
            "net_frame_delta": r.net_frame_delta,
            "frame_conservation_ok": r.frame_conservation_ok,
            "event_count": r.events.len(),
            "changed_events": changed_events,
        }
    })
    .to_string())
}

fn handle_bwf_ixml(request_json: &str) -> Result<String, String> {
    let req: BwfIxmlReq = parse_req(request_json, "BWF/iXML")?;
    let bext = BextV2Metadata {
        description: format!("{} Sc {} Tk {}", req.project, req.scene, req.take),
        time_reference: req.time_reference,
        loudness_value: req.loudness_value,
        ..BextV2Metadata::default()
    };
    let ixml = IxmlMetadata {
        project: req.project,
        scene: req.scene,
        take: req.take,
        tape: "SND001".to_string(),
        note: "CapStudio BWF v2".to_string(),
        timecode_rate: req.timecode_rate,
        timecode_flag: "NDF".to_string(),
        tracks: vec![IxmlTrack {
            channel_index: 1,
            interleave_index: 1,
            name: "Boom 1".to_string(),
            function: "Boom".to_string(),
        }],
    };
    let wav = emit_bwf_wav_bytes(Some(&bext), Some(&ixml), req.sample_rate_hz, 1, &[0, 0, 0, 0])
        .map_err(|e| e.to_string())?;
    let parsed = parse_bwf_wav_bytes(&wav).map_err(|e| e.to_string())?;
    let roundtrip_ok = parsed.bext.as_ref() == Some(&bext) && parsed.ixml.as_ref() == Some(&ixml);
    Ok(json!({
        "ok": true,
        "data": {
            "bext_version": parsed.bext.as_ref().map_or(0, |b| b.version),
            "time_reference": parsed.bext.as_ref().map_or(0, |b| b.time_reference),
            "loudness_value": parsed.bext.as_ref().map_or(0, |b| b.loudness_value),
            "scene": parsed.ixml.as_ref().map_or("", |x| x.scene.as_str()),
            "take": parsed.ixml.as_ref().map_or("", |x| x.take.as_str()),
            "track_count": parsed.ixml.as_ref().map_or(0, |x| x.tracks.len()),
            "chunk_count": parsed.chunk_ids.len(),
            "total_bytes": parsed.total_bytes,
            "roundtrip_ok": roundtrip_ok,
        }
    })
    .to_string())
}

fn invoke_m24_json_ffi(
    symbol: &str,
    req_json: *const c_char,
    handler: fn(&str) -> Result<String, String>,
) -> *mut c_char {
    catch_unwind(AssertUnwindSafe(|| {
        if req_json.is_null() {
            return error_json("req_json pointer must not be null");
        }
        // SAFETY: Caller guarantees a valid NUL-terminated C string when non-null.
        let raw = unsafe { CStr::from_ptr(req_json) };
        if raw.to_bytes().len() > MAX_FFI_PAYLOAD_BYTES {
            return error_json(&format!(
                "req_json payload length {} exceeds MAX_FFI_PAYLOAD_BYTES ({MAX_FFI_PAYLOAD_BYTES})",
                raw.to_bytes().len()
            ));
        }
        let Ok(spec) = raw.to_str() else {
            return error_json("req_json must be valid UTF-8");
        };
        match handler(spec) {
            Ok(payload) => into_c_string(&payload),
            Err(msg) => error_json(&msg),
        }
    }))
    .unwrap_or_else(|_| error_json(&format!("panic caught inside {symbol}")))
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_lens_distortion_json(req_json: *const c_char) -> *mut c_char {
    invoke_m24_json_ffi("capstudio_lens_distortion_json", req_json, handle_lens_distortion)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_guided_matte_refine_json(req_json: *const c_char) -> *mut c_char {
    invoke_m24_json_ffi("capstudio_guided_matte_refine_json", req_json, handle_guided_matte)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_phase_vocoder_stretch_json(req_json: *const c_char) -> *mut c_char {
    invoke_m24_json_ffi("capstudio_phase_vocoder_stretch_json", req_json, handle_phase_vocoder)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_reconform_diff_json(req_json: *const c_char) -> *mut c_char {
    invoke_m24_json_ffi("capstudio_reconform_diff_json", req_json, handle_reconform_diff)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_bwf_ixml_meta_json(req_json: *const c_char) -> *mut c_char {
    invoke_m24_json_ffi("capstudio_bwf_ixml_meta_json", req_json, handle_bwf_ixml)
}
