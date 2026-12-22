// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI FFI exports for Milestone 22.6 — M22 Pro Engines (`#77–#81`).

use std::f32::consts::TAU;
use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_audio::ambisonics_foa::{
    FOA_CHANNEL_COUNT, FoaRotationDeg, FoaSourceConfig, decode_foa_to_stereo_binaural,
    encode_mono_to_foa_ambix, rotate_foa_so3,
};
use capstudio_container::hdr10plus_meta::Hdr10PlusMetadata;
use capstudio_interchange::cmx3600_edl::{
    Cmx3600Edl, EdlAscCdl, EdlEvent, EdlM2Speed, EdlTransition, edl_to_fcpxml_114_metadata_note,
    emit_cmx3600_edl, parse_cmx3600_edl,
};
use capstudio_interchange::timecode::Timebase;
use capstudio_shaders::asc_cdl_rgc::{
    AcesRgcParams, AscCdlParams, AscCdlRgcConfig, RgcDirection, apply_asc_cdl_rgc_rgba8,
    validate_asc_cdl_rgc_wgsl,
};
use capstudio_timeline::script_align::{
    ScriptAlignConfig, ScriptLine, TakeTranscript, TranscriptToken, align_script_to_timeline,
};
use capstudio_vfx::planar_homography::{
    PlanarHomographyConfig, Point2D, PointCorrespondence, estimate_planar_homography_ransac,
};
use serde::Deserialize;
use serde_json::json;

use crate::ffi_abi::{error_json, into_c_string};
use crate::ffi_contract::MAX_FFI_PAYLOAD_BYTES;

const MAX_CDL_DIM: u32 = 256;
const MAX_FOA_FFI_FRAMES: usize = 48_000;
const MAX_CORRESPONDENCES: usize = 1_024;

fn d_8() -> u32 { 8 }
fn d_one_vec3() -> [f32; 3] { [1.0, 1.0, 1.0] }
fn d_zero_vec3() -> [f32; 3] { [0.0, 0.0, 0.0] }
fn d_one_f32() -> f32 { 1.0 }
fn d_true() -> bool { true }
fn d_rgc_dir() -> String { "forward".to_string() }
fn d_ransac_iters() -> u32 { 128 }
fn d_inlier_thresh() -> f64 { 2.0 }
fn d_seed() -> u64 { 42 }
fn d_az() -> f32 { 45.0 }
fn d_dist() -> f32 { 1.5 }
fn d_yaw() -> f32 { 30.0 }
fn d_sr() -> u32 { 48_000 }
fn d_frames() -> usize { 256 }
fn d_pre_roll() -> u64 { 100 }
fn d_post_roll() -> u64 { 150 }
fn d_edl_title() -> String { "CAPSTUDIO_M22".to_string() }
fn d_target_nits() -> f64 { 1_000.0 }

#[derive(Debug, Deserialize)]
struct AscCdlRgcRequest {
    #[serde(default = "d_8")] width: u32,
    #[serde(default = "d_8")] height: u32,
    #[serde(default = "d_one_vec3")] slope: [f32; 3],
    #[serde(default = "d_zero_vec3")] offset: [f32; 3],
    #[serde(default = "d_one_vec3")] power: [f32; 3],
    #[serde(default = "d_one_f32")] saturation: f32,
    #[serde(default = "d_true")] rgc_enabled: bool,
    #[serde(default = "d_rgc_dir")] rgc_direction: String,
}

#[derive(Debug, Deserialize)]
struct PlanarHomographyRequest {
    #[serde(default = "d_ransac_iters")] max_iterations: u32,
    #[serde(default = "d_inlier_thresh")] inlier_threshold_px: f64,
    #[serde(default = "d_seed")] seed: u64,
    #[serde(default = "d_true")] refine_inliers: bool,
    #[serde(default)] correspondences: Option<Vec<PointCorrespondence>>,
}

#[derive(Debug, Deserialize)]
struct AmbisonicsFoaRequest {
    #[serde(default = "d_az")] azimuth_deg: f32,
    #[serde(default)] elevation_deg: f32,
    #[serde(default = "d_dist")] distance_m: f32,
    #[serde(default = "d_yaw")] yaw_deg: f32,
    #[serde(default)] pitch_deg: f32,
    #[serde(default)] roll_deg: f32,
    #[serde(default = "d_sr")] sample_rate: u32,
    #[serde(default = "d_frames")] frames: usize,
}

#[derive(Debug, Deserialize)]
struct ScriptToTimelineRequest {
    #[serde(default)] script_lines: Option<Vec<ScriptLine>>,
    #[serde(default)] takes: Option<Vec<TakeTranscript>>,
    #[serde(default = "d_pre_roll")] pre_roll_ms: u64,
    #[serde(default = "d_post_roll")] post_roll_ms: u64,
}

#[derive(Debug, Deserialize)]
struct EdlHdr10PlusRequest {
    #[serde(default = "d_edl_title")] title: String,
    #[serde(default)] drop_frame: bool,
    #[serde(default = "d_target_nits")] target_nits: f64,
    #[serde(default)] edl_text: Option<String>,
}

fn parse_req<T: for<'de> Deserialize<'de>>(raw: &str, label: &str) -> Result<T, String> {
    if raw.trim().is_empty() {
        return Err(format!("{label} request JSON must not be empty"));
    }
    serde_json::from_str(raw).map_err(|err| format!("invalid {label} JSON: {err}"))
}

fn gen_cdl_test_rgba8(width: u32, height: u32) -> Vec<u8> {
    let (w, h) = (width as usize, height as usize);
    let mut out = vec![0_u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 4;
            let (r, g) = (((x * 255) / w.max(1)) as u8, ((y * 255) / h.max(1)) as u8);
            let b = if (x + y) % 3 == 0 { 16 } else { 220 };
            out[i..i + 4].copy_from_slice(&[r, g, b, 255]);
        }
    }
    out
}

fn handle_asc_cdl_rgc(request_json: &str) -> Result<String, String> {
    let req: AscCdlRgcRequest = parse_req(request_json, "ASC CDL/RGC")?;
    if req.width == 0 || req.height == 0 {
        return Err("width and height must be greater than zero".to_string());
    }
    if req.width > MAX_CDL_DIM || req.height > MAX_CDL_DIM {
        return Err(format!("dimensions {}x{} exceed FFI cap {MAX_CDL_DIM}", req.width, req.height));
    }
    let direction = match req.rgc_direction.as_str() {
        "forward" => RgcDirection::Forward,
        "inverse" => RgcDirection::Inverse,
        other => return Err(format!("unsupported rgc_direction: {other}")),
    };
    let wgsl_validated = validate_asc_cdl_rgc_wgsl().is_ok();
    let cfg = AscCdlRgcConfig {
        cdl: AscCdlParams { slope: req.slope, offset: req.offset, power: req.power, saturation: req.saturation },
        rgc: AcesRgcParams { enabled: req.rgc_enabled, direction, ..AcesRgcParams::default() },
    };
    cfg.validate().map_err(|err| err.to_string())?;
    let rgba = gen_cdl_test_rgba8(req.width, req.height);
    let (_, report) = apply_asc_cdl_rgc_rgba8(&rgba, req.width, req.height, &cfg).map_err(|err| err.to_string())?;
    Ok(json!({
        "ok": true,
        "data": {
            "wgsl_validated": wgsl_validated, "width": report.width, "height": report.height,
            "compressed_pixels": report.compressed_pixels, "clipped_channels": report.clipped_channels,
            "max_channel_out": report.max_channel_out,
        }
    })
    .to_string())
}

fn default_homography_correspondences() -> Vec<PointCorrespondence> {
    let h = [1.05, 0.08, 12.0, -0.04, 0.98, 8.0, 0.0005, -0.0002, 1.0];
    let project = |x: f64, y: f64| -> Point2D {
        let w = h[6] * x + h[7] * y + h[8];
        Point2D { x: (h[0] * x + h[1] * y + h[2]) / w, y: (h[3] * x + h[4] * y + h[5]) / w }
    };
    let inliers = [(0.0, 0.0), (100.0, 0.0), (100.0, 80.0), (0.0, 80.0), (50.0, 40.0), (25.0, 65.0)];
    let mut out: Vec<PointCorrespondence> = inliers
        .into_iter()
        .map(|(x, y)| PointCorrespondence { src: Point2D { x, y }, dst: project(x, y) })
        .collect();
    out.push(PointCorrespondence { src: Point2D { x: 40.0, y: 10.0 }, dst: Point2D { x: 240.0, y: -120.0 } });
    out.push(PointCorrespondence { src: Point2D { x: 85.0, y: 70.0 }, dst: Point2D { x: -95.0, y: 210.0 } });
    out
}

fn handle_planar_homography(request_json: &str) -> Result<String, String> {
    let req: PlanarHomographyRequest = parse_req(request_json, "planar homography")?;
    let correspondences = match req.correspondences {
        Some(c) if c.len() > MAX_CORRESPONDENCES => {
            return Err(format!("correspondences length {} exceeds max {MAX_CORRESPONDENCES}", c.len()));
        }
        Some(c) => c,
        None => default_homography_correspondences(),
    };
    let cfg = PlanarHomographyConfig {
        max_iterations: req.max_iterations, inlier_threshold_px: req.inlier_threshold_px,
        seed: req.seed, refine_inliers: req.refine_inliers,
    };
    let report = estimate_planar_homography_ransac(&correspondences, &cfg).map_err(|err| err.to_string())?;
    Ok(json!({
        "ok": true,
        "data": {
            "inlier_count": report.inlier_count, "total_points": report.total_points,
            "mean_reprojection_error_px": report.mean_reprojection_error_px,
            "iterations_run": report.iterations_run, "determinant": report.matrix.determinant(),
            "matrix": report.matrix.h,
        }
    })
    .to_string())
}

fn handle_ambisonics_foa(request_json: &str) -> Result<String, String> {
    let req: AmbisonicsFoaRequest = parse_req(request_json, "ambisonics FOA")?;
    if req.frames == 0 || req.frames > MAX_FOA_FFI_FRAMES {
        return Err(format!("frames must be in 1..={MAX_FOA_FFI_FRAMES}"));
    }
    let src_cfg = FoaSourceConfig {
        azimuth_deg: req.azimuth_deg, elevation_deg: req.elevation_deg,
        distance_m: req.distance_m, sample_rate: req.sample_rate,
    };
    src_cfg.validate().map_err(|err| err.to_string())?;
    let mono: Vec<f32> = (0..req.frames)
        .map(|i| 0.35 * (TAU * 440.0 * i as f32 / req.sample_rate as f32).sin())
        .collect();
    let encoded = encode_mono_to_foa_ambix(&mono, &src_cfg).map_err(|err| err.to_string())?;
    let rot = FoaRotationDeg { yaw_deg: req.yaw_deg, pitch_deg: req.pitch_deg, roll_deg: req.roll_deg };
    let rotated = rotate_foa_so3(&encoded, &rot).map_err(|err| err.to_string())?;
    let stereo = decode_foa_to_stereo_binaural(&rotated).map_err(|err| err.to_string())?;
    let (energy_before, energy_after) = (encoded.total_energy(), rotated.total_energy());
    Ok(json!({
        "ok": true,
        "data": {
            "channels": FOA_CHANNEL_COUNT, "frames": req.frames,
            "energy_before": energy_before, "energy_after": energy_after,
            "energy_delta": (energy_after - energy_before).abs(), "peak_abs": stereo.peak_abs,
        }
    })
    .to_string())
}

fn default_script_sample() -> (Vec<ScriptLine>, Vec<TakeTranscript>) {
    let lines = vec![
        ScriptLine { line_id: "l1".to_string(), text: "Hello welcome back".to_string() },
        ScriptLine { line_id: "l2".to_string(), text: "नमस्ते आज हम शुरू करते हैं".to_string() },
    ];
    let tok = |text: &str, start_ms: u64, end_ms: u64| TranscriptToken {
        text: text.to_string(), start_ms, end_ms,
    };
    let takes = vec![
        TakeTranscript {
            take_id: "take_a".to_string(),
            tokens: vec![tok("Hello", 200, 500), tok("welcome", 520, 820), tok("back", 850, 1_100)],
        },
        TakeTranscript {
            take_id: "take_b".to_string(),
            tokens: vec![
                tok("नमस्ते", 300, 650), tok("आज", 680, 900), tok("हम", 920, 1_100),
                tok("शुरू", 1_120, 1_400), tok("करते", 1_420, 1_700), tok("हैं", 1_720, 1_900),
            ],
        },
    ];
    (lines, takes)
}

fn handle_script_to_timeline(request_json: &str) -> Result<String, String> {
    let req: ScriptToTimelineRequest = parse_req(request_json, "script to timeline")?;
    let (default_lines, default_takes) = default_script_sample();
    let script_lines = req.script_lines.unwrap_or(default_lines);
    let takes = req.takes.unwrap_or(default_takes);
    let cfg = ScriptAlignConfig {
        pre_roll_ms: req.pre_roll_ms, post_roll_ms: req.post_roll_ms, ..ScriptAlignConfig::default()
    };
    let plan = align_script_to_timeline(&script_lines, &takes, &cfg).map_err(|err| err.to_string())?;
    let selected_takes: Vec<String> = plan.segments.iter().map(|s| s.take_id.clone()).collect();
    Ok(json!({
        "ok": true,
        "data": {
            "segment_count": plan.segments.len(), "unmatched_count": plan.unmatched_line_ids.len(),
            "total_duration_ms": plan.total_duration_ms, "mean_coverage": plan.mean_coverage,
            "selected_takes": selected_takes,
        }
    })
    .to_string())
}

fn build_default_edl(title: &str, drop_frame: bool) -> Cmx3600Edl {
    let (timebase, sep) = if drop_frame { (Timebase::FPS_29_97, ';') } else { (Timebase::FPS_24, ':') };
    let tc = |s: u8| format!("01:00:{s:02}{sep}00");
    let events = vec![
        EdlEvent {
            event_number: 1, reel: "A001".to_string(), track: "V".to_string(), transition: EdlTransition::Cut,
            src_in: tc(0), src_out: tc(4), rec_in: tc(0), rec_out: tc(4), clip_name: Some("SHOT_01".to_string()),
            asc_cdl: Some(EdlAscCdl {
                slope: [1.1, 1.0, 0.95], offset: [0.01, 0.0, -0.01], power: [1.0, 1.02, 0.98], saturation: Some(1.08),
            }),
            m2_speed: None,
        },
        EdlEvent {
            event_number: 2, reel: "B002".to_string(), track: "V".to_string(),
            transition: EdlTransition::Dissolve { duration_frames: 12 },
            src_in: tc(10), src_out: tc(16), rec_in: tc(4), rec_out: tc(10), clip_name: Some("SHOT_02".to_string()),
            asc_cdl: None,
            m2_speed: Some(EdlM2Speed {
                reel: "B002".to_string(), fps: if drop_frame { 29.97 } else { 48.0 }, source_in_tc: tc(10),
            }),
        },
    ];
    Cmx3600Edl { title: title.to_string(), drop_frame, timebase, events }
}

fn handle_edl_hdr10plus(request_json: &str) -> Result<String, String> {
    let req: EdlHdr10PlusRequest = parse_req(request_json, "EDL/HDR10+")?;
    let timebase = if req.drop_frame { Timebase::FPS_29_97 } else { Timebase::FPS_24 };
    let parsed_edl = match req.edl_text.as_deref() {
        Some(raw_edl) => parse_cmx3600_edl(raw_edl, timebase).map_err(|err| err.to_string())?,
        None => build_default_edl(&req.title, req.drop_frame),
    };
    let emitted = emit_cmx3600_edl(&parsed_edl).map_err(|err| err.to_string())?;
    let reparsed = parse_cmx3600_edl(&emitted, timebase).map_err(|err| err.to_string())?;
    let edl_roundtrip_ok = reparsed == parsed_edl;
    let fcpxml = edl_to_fcpxml_114_metadata_note(&reparsed).map_err(|err| err.to_string())?;
    let fcpxml_114_valid = fcpxml.contains("version=\"1.14\"") && fcpxml.contains("</fcpxml>");
    let hdr_meta = Hdr10PlusMetadata {
        target_display_max_luminance_nits: req.target_nits,
        max_rgb_nits: [req.target_nits * 0.9, req.target_nits * 0.85, req.target_nits * 0.8],
        percentile_values_nits: vec![10.0, 100.0, req.target_nits * 0.5],
        knee_point_x: 1_024, knee_point_y: 1_536, bezier_curve_anchors: vec![512, 1_024, 2_048, 3_072],
    };
    let t35_bytes = hdr_meta.to_t35_bytes().map_err(|err| err.to_string())?;
    let hdr_reparsed = Hdr10PlusMetadata::from_t35_bytes(&t35_bytes).map_err(|err| err.to_string())?;
    Ok(json!({
        "ok": true,
        "data": {
            "event_count": reparsed.events.len(), "edl_roundtrip_ok": edl_roundtrip_ok,
            "fcpxml_114_valid": fcpxml_114_valid, "t35_bytes_len": t35_bytes.len(),
            "t35_roundtrip_ok": hdr_reparsed == hdr_meta,
            "target_nits": hdr_reparsed.target_display_max_luminance_nits,
        }
    })
    .to_string())
}

fn invoke_m22_json_ffi(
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
pub unsafe extern "C" fn capstudio_asc_cdl_rgc_json(req_json: *const c_char) -> *mut c_char {
    invoke_m22_json_ffi("capstudio_asc_cdl_rgc_json", req_json, handle_asc_cdl_rgc)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_planar_homography_json(req_json: *const c_char) -> *mut c_char {
    invoke_m22_json_ffi("capstudio_planar_homography_json", req_json, handle_planar_homography)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_ambisonics_foa_json(req_json: *const c_char) -> *mut c_char {
    invoke_m22_json_ffi("capstudio_ambisonics_foa_json", req_json, handle_ambisonics_foa)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_script_to_timeline_json(req_json: *const c_char) -> *mut c_char {
    invoke_m22_json_ffi("capstudio_script_to_timeline_json", req_json, handle_script_to_timeline)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_edl_hdr10plus_json(req_json: *const c_char) -> *mut c_char {
    invoke_m22_json_ffi("capstudio_edl_hdr10plus_json", req_json, handle_edl_hdr10plus)
}
