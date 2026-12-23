// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI FFI exports for Milestone 25.6 — M25 Pro Engines (`#92–#96`).

use std::f64::consts::TAU;
use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_api::RationalTime;
use capstudio_audio::fdn_reverb::{
    FdnReverbConfig, FdnReverbPreset, probe_fdn_reverb_impulse, process_fdn_reverb_stereo,
};
use capstudio_interchange::ale_dailies::{AleDailiesRequest, inspect_ale, parse_ale};
use capstudio_shaders::hue_curves_grade::{
    CurveKnot, HueCurvesGradeConfig, apply_hue_curves_grade_lut_rgba8,
    apply_hue_curves_grade_rgba8, measure_periodic_wrap_continuity, validate_hue_curves_grade_wgsl,
};
use capstudio_timeline::take_comping::{AuditionSlot, CrossfadeCurve, TakeLane};
use capstudio_vfx::roto_bezier_mask::{
    RotoCombineMode, RotoFeatherFalloff, RotoFillRule, RotoMaskConfig, RotoSubpath, RotoTransform,
    RotoVertex, rasterize_roto_mask,
};
use serde::Deserialize;
use serde_json::json;

use crate::ffi_abi::{error_json, into_c_string};
use crate::ffi_contract::MAX_FFI_PAYLOAD_BYTES;

fn d_dim() -> u32 { 32 }
fn d_hue_shift() -> f32 { 0.08 }
fn d_sat_mult() -> f32 { 1.25 }
fn d_lum_off() -> f32 { 0.04 }
fn d_one_f32() -> f32 { 1.0 }
fn d_feather() -> f64 { 2.0 }
fn d_fill_nonzero() -> String { "non_zero".to_string() }
fn d_preset_plate() -> String { "studio_plate".to_string() }
fn d_sr() -> u32 { 48_000 }
fn d_ir_dur() -> f64 { 1.0 }
fn d_slot_id() -> String { "audition_1".to_string() }
fn d_track_id() -> String { "a1".to_string() }
fn d_take_1() -> String { "take_1".to_string() }
fn d_take_2() -> String { "take_2".to_string() }
fn d_xfade_ms() -> u32 { 15 }
fn d_xfade_curve() -> String { "equal_power".to_string() }
fn d_true() -> bool { true }

const DEFAULT_ALE_SAMPLE: &str = concat!(
    "Heading\n",
    "FIELD_DELIM\tTABS\n",
    "VIDEO_FORMAT\t1080\n",
    "AUDIO_FORMAT\t48khz\n",
    "FPS\t23.976\n",
    "TAPE\tA001R1AB\n\n",
    "Column\n",
    "Name\tTracks\tStart\tEnd\tTape\tScene\tTake\tASC_SOP\tASC_SAT\n\n",
    "Data\n",
    "A001C001_260101\tVA1A2\t01:00:00:00\t01:00:04:00\tA001R1AB\t14A\t3\t((1.050000 1.000000 0.960000)(0.010000 0.000000 -0.010000)(1.000000 1.000000 1.000000))\t1.100000\n",
    "A001C002_260101\tVA1A2\t01:00:10:00\t01:00:16:12\tA001R1AB\t14A\t4\t((1.000000 1.000000 1.000000)(0.000000 0.000000 0.000000)(1.000000 1.000000 1.000000))\t1.000000\n"
);

#[derive(Debug, Deserialize)]
struct HueCurvesReq {
    #[serde(default = "d_dim")] width: u32,
    #[serde(default = "d_dim")] height: u32,
    #[serde(default = "d_hue_shift")] hue_shift_turns: f32,
    #[serde(default = "d_sat_mult")] sat_multiplier: f32,
    #[serde(default = "d_lum_off")] lum_offset: f32,
    #[serde(default = "d_one_f32")] mix: f32,
    #[serde(default)] config: Option<HueCurvesGradeConfig>,
}

#[derive(Debug, Deserialize)]
struct RotoBezierReq {
    #[serde(default = "d_dim")] width: u32,
    #[serde(default = "d_dim")] height: u32,
    #[serde(default = "d_feather")] inner_feather_px: f64,
    #[serde(default = "d_feather")] outer_feather_px: f64,
    #[serde(default = "d_fill_nonzero")] fill_rule: String,
    #[serde(default = "d_one_f32")] opacity: f32,
    #[serde(default)] invert_output: bool,
    #[serde(default)] config: Option<RotoMaskConfig>,
}

#[derive(Debug, Deserialize)]
struct FdnReverbReq {
    #[serde(default = "d_preset_plate")] preset: String,
    #[serde(default = "d_sr")] sample_rate_hz: u32,
    #[serde(default)] rt60_low_s: Option<f64>,
    #[serde(default)] rt60_high_s: Option<f64>,
    #[serde(default)] pre_delay_ms: Option<f64>,
    #[serde(default)] room_size: Option<f64>,
    #[serde(default)] wet_mix: Option<f64>,
    #[serde(default)] stereo_width: Option<f64>,
    #[serde(default)] probe_impulse: bool,
    #[serde(default = "d_ir_dur")] ir_duration_s: f64,
    #[serde(default)] samples: Option<Vec<f32>>,
}

#[derive(Debug, Deserialize)]
struct TakeCompingReq {
    #[serde(default = "d_slot_id")] slot_id: String,
    #[serde(default = "d_track_id")] track_id: String,
    #[serde(default = "d_take_1")] active_take: String,
    #[serde(default = "d_take_2")] swipe_take: String,
    #[serde(default = "d_xfade_ms")] crossfade_ms: u32,
    #[serde(default = "d_xfade_curve")] crossfade_curve: String,
}

#[derive(Debug, Deserialize)]
struct AleDailiesReq {
    #[serde(default)] ale_text: Option<String>,
    #[serde(default = "d_true")] emit_roundtrip: bool,
}

fn parse_req<T: for<'de> Deserialize<'de>>(raw: &str, label: &str) -> Result<T, String> {
    if raw.trim().is_empty() {
        return Err(format!("{label} request JSON must not be empty"));
    }
    serde_json::from_str(raw).map_err(|err| format!("invalid {label} JSON: {err}"))
}

fn handle_hue_curves(request_json: &str) -> Result<String, String> {
    let req: HueCurvesReq = parse_req(request_json, "hue curves")?;
    if req.width == 0 || req.height == 0 || req.width > 256 || req.height > 256 {
        return Err("hue curves FFI preview width/height must be in 1..=256".to_string());
    }
    validate_hue_curves_grade_wgsl().map_err(|e| e.to_string())?;
    let cfg = match req.config {
        Some(c) => c,
        None => HueCurvesGradeConfig {
            hue_vs_hue: vec![
                CurveKnot::new(0.0, 0.0),
                CurveKnot::new(0.33, req.hue_shift_turns),
                CurveKnot::new(0.67, -req.hue_shift_turns * 0.5),
            ],
            hue_vs_sat: vec![
                CurveKnot::new(0.0, 1.0),
                CurveKnot::new(0.33, req.sat_multiplier),
                CurveKnot::new(0.67, 1.0),
            ],
            hue_vs_lum: vec![
                CurveKnot::new(0.0, 0.0),
                CurveKnot::new(0.5, req.lum_offset),
            ],
            mix: req.mix,
            ..HueCurvesGradeConfig::default()
        },
    };
    let cont = measure_periodic_wrap_continuity(&cfg).map_err(|e| e.to_string())?;
    let pixels = (req.width as usize) * (req.height as usize);
    let mut rgba = Vec::with_capacity(pixels * 4);
    for y in 0..req.height {
        for x in 0..req.width {
            let r = ((x * 255) / req.width.max(1)) as u8;
            let g = ((y * 255) / req.height.max(1)) as u8;
            let b = 255_u8.saturating_sub(r / 2);
            rgba.extend_from_slice(&[r, g, b, 255]);
        }
    }
    let (cpu_out, rep) =
        apply_hue_curves_grade_rgba8(&rgba, req.width, req.height, &cfg).map_err(|e| e.to_string())?;
    let (lut_out, _) = apply_hue_curves_grade_lut_rgba8(&rgba, req.width, req.height, &cfg)
        .map_err(|e| e.to_string())?;
    let cpu_lut_max_diff_lsb = cpu_out
        .iter()
        .zip(lut_out.iter())
        .map(|(a, b)| a.abs_diff(*b))
        .max()
        .unwrap_or(0);
    Ok(json!({
        "ok": true,
        "data": {
            "wgsl_validated": true,
            "width": rep.width,
            "height": rep.height,
            "pixel_count": rep.pixel_count,
            "is_identity": rep.is_identity,
            "achromatic_pixels": rep.achromatic_pixels,
            "max_channel_delta_lsb": rep.max_channel_delta_lsb,
            "mean_abs_delta_lsb": rep.mean_abs_delta_lsb,
            "cpu_lut_max_diff_lsb": cpu_lut_max_diff_lsb,
            "wrap_value_gap": cont.max_value_gap,
            "wrap_derivative_gap": cont.max_derivative_gap,
            "mix": rep.mix,
        }
    })
    .to_string())
}

fn handle_roto_bezier(request_json: &str) -> Result<String, String> {
    let req: RotoBezierReq = parse_req(request_json, "roto bezier")?;
    let (cfg, fill_label) = match req.config {
        Some(c) => {
            if c.width > 256 || c.height > 256 {
                return Err("roto bezier FFI preview width/height must be in 1..=256".to_string());
            }
            let lbl = match c.subpaths.first().map(|s| s.fill_rule) {
                Some(RotoFillRule::EvenOdd) => "even_odd",
                _ => "non_zero",
            };
            (c, lbl.to_string())
        }
        None => {
            if req.width == 0 || req.height == 0 || req.width > 256 || req.height > 256 {
                return Err("roto bezier FFI preview width/height must be in 1..=256".to_string());
            }
            let fill_rule = match req.fill_rule.to_ascii_lowercase().as_str() {
                "non_zero" | "nonzero" => RotoFillRule::NonZero,
                "even_odd" | "evenodd" => RotoFillRule::EvenOdd,
                other => return Err(format!("unsupported fill_rule '{other}'")),
            };
            let w = f64::from(req.width);
            let h = f64::from(req.height);
            let subpath = RotoSubpath {
                id: "mask_main".to_string(),
                vertices: vec![
                    RotoVertex::corner(w * 0.20, h * 0.20),
                    RotoVertex::corner(w * 0.80, h * 0.20),
                    RotoVertex::corner(w * 0.80, h * 0.80),
                    RotoVertex::corner(w * 0.20, h * 0.80),
                ],
                holes: vec![],
                keyframes: vec![],
                transform: RotoTransform::default(),
                fill_rule,
                combine_mode: RotoCombineMode::Add,
                inner_feather_px: req.inner_feather_px,
                outer_feather_px: req.outer_feather_px,
                feather_falloff: RotoFeatherFalloff::Smoothstep,
                opacity: req.opacity,
                inverted: false,
            };
            let cfg = RotoMaskConfig {
                width: req.width,
                height: req.height,
                time_sec: 0.0,
                flatness_tol_px: 0.5,
                max_subdivision_depth: 6,
                invert_output: req.invert_output,
                subpaths: vec![subpath],
            };
            (cfg, req.fill_rule.to_ascii_lowercase())
        }
    };
    let res = rasterize_roto_mask(&cfg).map_err(|e| e.to_string())?;
    let m = res.metrics;
    Ok(json!({
        "ok": true,
        "data": {
            "width": res.width,
            "height": res.height,
            "fill_rule": fill_label,
            "subpath_count": m.subpath_count,
            "flattened_segment_count": m.flattened_segment_count,
            "coverage_ratio": m.coverage_ratio,
            "opaque_pixel_count": m.opaque_pixel_count,
            "feathered_pixel_count": m.feathered_pixel_count,
            "transparent_pixel_count": m.transparent_pixel_count,
            "min_alpha": m.min_alpha,
            "max_alpha": m.max_alpha,
        }
    })
    .to_string())
}

fn handle_fdn_reverb(request_json: &str) -> Result<String, String> {
    let req: FdnReverbReq = parse_req(request_json, "FDN reverb")?;
    let preset = match req.preset.to_ascii_lowercase().as_str() {
        "tight_room" => FdnReverbPreset::TightRoom,
        "studio_plate" => FdnReverbPreset::StudioPlate,
        "concert_hall" => FdnReverbPreset::ConcertHall,
        "cathedral" => FdnReverbPreset::Cathedral,
        other => return Err(format!("unsupported FDN reverb preset '{other}'")),
    };
    let mut cfg = FdnReverbConfig::from_preset(preset, req.sample_rate_hz);
    if let Some(v) = req.rt60_low_s { cfg.rt60_low_s = v; }
    if let Some(v) = req.rt60_high_s { cfg.rt60_high_s = v; }
    if let Some(v) = req.pre_delay_ms { cfg.pre_delay_ms = v; }
    if let Some(v) = req.room_size { cfg.room_size = v; }
    if let Some(v) = req.wet_mix { cfg.wet_mix = v; }
    if let Some(v) = req.stereo_width { cfg.stereo_width = v; }

    let rep = if req.probe_impulse {
        if !req.ir_duration_s.is_finite() || !(0.2..=4.0).contains(&req.ir_duration_s) {
            return Err("FFI probe ir_duration_s must be in [0.2, 4.0]".to_string());
        }
        let (r, _metrics) = probe_fdn_reverb_impulse(&cfg, req.ir_duration_s)
            .map_err(|e| e.to_string())?;
        r
    } else {
        let stereo = req.samples.unwrap_or_else(|| {
            let frames = 2_048_usize;
            let mut buf = Vec::with_capacity(frames * 2);
            for i in 0..frames {
                let env = if i < 256 { 1.0 - (i as f64 / 256.0) } else { 0.0 };
                let s = ((TAU * 440.0 * i as f64 / f64::from(cfg.sample_rate.max(1))).sin()
                    * 0.5
                    * env) as f32;
                buf.push(s);
                buf.push(s * 0.9);
            }
            buf
        });
        process_fdn_reverb_stereo(&stereo, &cfg).map_err(|e| e.to_string())?
    };
    Ok(json!({
        "ok": true,
        "data": {
            "preset": req.preset.to_ascii_lowercase(),
            "frames_processed": rep.frames_processed,
            "sample_rate": rep.sample_rate,
            "prime_delay_lengths": rep.prime_delay_lengths,
            "pre_delay_samples": rep.pre_delay_samples,
            "output_peak_dbfs": rep.output_peak_dbfs,
            "output_rms_dbfs": rep.output_rms_dbfs,
            "dry_passthrough": rep.dry_passthrough,
            "measured_rt60_s": rep.measured_rt60_s,
            "late_tail_lr_correlation": rep.late_tail_lr_correlation,
        }
    })
    .to_string())
}

fn handle_take_comping(request_json: &str) -> Result<String, String> {
    let req: TakeCompingReq = parse_req(request_json, "take comping")?;
    let curve = match req.crossfade_curve.to_ascii_lowercase().as_str() {
        "equal_power" => CrossfadeCurve::EqualPower,
        "linear" => CrossfadeCurve::Linear,
        "s_curve" | "scurve" => CrossfadeCurve::SCurve,
        other => return Err(format!("unsupported crossfade_curve '{other}'")),
    };
    let rt = |frames: i64| RationalTime::new(frames * 1001, 24_000).map_err(|e| e.to_string());
    let slot_start = rt(0)?;
    let slot_dur = rt(120)?;
    let src_in = rt(0)?;
    let src_out = rt(240)?;
    let takes = vec![
        TakeLane {
            take_id: "take_1".into(), source_id: "media/take1.mov".into(),
            src_in, src_out, sync_offset: RationalTime::ZERO,
            rating: 4, notes: "clean read".into(), favorite: false,
        },
        TakeLane {
            take_id: "take_2".into(), source_id: "media/take2.mov".into(),
            src_in, src_out, sync_offset: RationalTime::ZERO,
            rating: 5, notes: "best inflection".into(), favorite: true,
        },
        TakeLane {
            take_id: "take_3".into(), source_id: "media/take3.mov".into(),
            src_in, src_out, sync_offset: RationalTime::ZERO,
            rating: 3, notes: "alt cadence".into(), favorite: false,
        },
    ];
    let mut slot = AuditionSlot::new(
        req.slot_id,
        req.track_id,
        slot_start,
        slot_dur,
        takes,
        req.active_take,
    )
    .map_err(|e| e.to_string())?;
    slot.set_crossfade(req.crossfade_ms, curve).map_err(|e| e.to_string())?;
    let swipe_in = rt(40)?;
    let swipe_out = rt(80)?;
    slot.swipe_comp_range(&req.swipe_take, swipe_in, swipe_out).map_err(|e| e.to_string())?;
    let plan = slot.flatten_to_plan().map_err(|e| e.to_string())?;
    let commands = slot.commit_comp_to_commands(&[]).map_err(|e| e.to_string())?;
    let mut sum_dur = RationalTime::ZERO;
    for clip in &plan.clips {
        sum_dur = sum_dur.checked_add(clip.duration).map_err(|e| e.to_string())?;
    }
    let duration_conserved = sum_dur == plan.total_duration;
    Ok(json!({
        "ok": true,
        "data": {
            "slot_id": slot.slot_id,
            "active_take_id": slot.active_take_id,
            "take_count": slot.takes.len(),
            "segment_count": slot.segments.len(),
            "flattened_clip_count": plan.clips.len(),
            "crossfade_count": plan.crossfades.len(),
            "command_count": commands.len(),
            "duration_conserved": duration_conserved,
            "crossfade_ms": slot.crossfade_ms,
        }
    })
    .to_string())
}

fn handle_ale_dailies(request_json: &str) -> Result<String, String> {
    let req: AleDailiesReq = parse_req(request_json, "ALE dailies")?;
    let ale_text = req.ale_text.unwrap_or_else(|| DEFAULT_ALE_SAMPLE.to_string());
    let rep = inspect_ale(&AleDailiesRequest {
        ale_text,
        emit_roundtrip: req.emit_roundtrip,
    })
    .map_err(|e| e.to_string())?;
    let roundtrip_ok = match &rep.emitted_ale {
        Some(emitted) => parse_ale(emitted)
            .map(|doc| doc.rows.len() == rep.row_count && doc.columns == rep.columns)
            .unwrap_or(false),
        None => true,
    };
    let first = rep.rows.first();
    Ok(json!({
        "ok": true,
        "data": {
            "row_count": rep.row_count,
            "column_count": rep.column_count,
            "fps": rep.fps,
            "cdl_row_count": rep.cdl_row_count,
            "total_duration_frames": rep.total_duration_frames,
            "roundtrip_ok": roundtrip_ok,
            "first_clip_name": first.map_or("", |r| r.name.as_str()),
            "first_scene": first.and_then(|r| r.scene.as_deref()).unwrap_or(""),
            "first_take": first.and_then(|r| r.take.as_deref()).unwrap_or(""),
        }
    })
    .to_string())
}

fn invoke_m25_json_ffi(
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
pub unsafe extern "C" fn capstudio_hue_curves_grade_json(req_json: *const c_char) -> *mut c_char {
    invoke_m25_json_ffi("capstudio_hue_curves_grade_json", req_json, handle_hue_curves)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_roto_bezier_mask_json(req_json: *const c_char) -> *mut c_char {
    invoke_m25_json_ffi("capstudio_roto_bezier_mask_json", req_json, handle_roto_bezier)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_fdn_reverb_json(req_json: *const c_char) -> *mut c_char {
    invoke_m25_json_ffi("capstudio_fdn_reverb_json", req_json, handle_fdn_reverb)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_take_comping_json(req_json: *const c_char) -> *mut c_char {
    invoke_m25_json_ffi("capstudio_take_comping_json", req_json, handle_take_comping)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_ale_dailies_json(req_json: *const c_char) -> *mut c_char {
    invoke_m25_json_ffi("capstudio_ale_dailies_json", req_json, handle_ale_dailies)
}
