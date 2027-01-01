// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI FFI exports for Milestone 23.6 — M23 Pro Engines (`#82–#86`).

use std::f64::consts::TAU;
use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_audio::dynamic_eq_isolate::{
    DENORMAL_FLUSH_THRESHOLD, DialogueIsolateConfig, DynamicEqBandConfig, DynamicEqIsolateRequest,
    SplitDeEsserConfig, process_dynamic_eq_isolate,
};
use capstudio_audio::multicam_sync::{
    DEFAULT_MIN_PSR, MulticamSyncConfig, MulticamSyncRequest, sync_multicam_audio,
};
use capstudio_interchange::caption_compliance::{
    BIDI_FSI, BIDI_PDI, CaptionComplianceRequest, CaptionCue, CaptionStandard,
    validate_and_fix_captions,
};
use capstudio_shaders::lut_cube_cie::{
    CubeLutKind, LutCubeCieRequest, run_lut_cube_cie, validate_lut_tetrahedral_cie_wgsl,
};
use capstudio_vfx::gyro_stabilize::{
    GyroSample, GyroSmootherKind, GyroStabilizeConfig, UnitQuat, run_gyro_stabilize,
};
use serde::Deserialize;
use serde_json::json;

use crate::ffi_abi::{error_json, into_c_string};
use crate::ffi_contract::MAX_FFI_PAYLOAD_BYTES;

const MAX_SYNC_SAMPLES: usize = 480_000;
const MAX_CUES_FFI: usize = 10_000;
const SYNTH_SYNC_LEN: usize = 16_384;
const SYNTH_EQ_LEN: usize = 4_096;
const SYNTH_GYRO_FRAMES: usize = 32;

const DEFAULT_CUBE_3D: &str = "TITLE \"CapStudio M23 Identity\"\nLUT_3D_SIZE 2\n\
0.0 0.0 0.0\n1.0 0.0 0.0\n0.0 1.0 0.0\n1.0 1.0 0.0\n\
0.0 0.0 1.0\n1.0 0.0 1.0\n0.0 1.0 1.0\n1.0 1.0 1.0\n";

fn d_sr() -> u32 { 48_000 }
fn d_delay() -> f64 { 12.5 }
fn d_drift() -> f64 { 25.0 }
fn d_min_psr() -> f64 { DEFAULT_MIN_PSR }
fn d_gamut() -> String { "rec709".to_string() }
fn d_true() -> bool { true }
fn d_smoother() -> String { "savitzky_golay".to_string() }
fn d_sg_order() -> u32 { 2 }
fn d_readout_ms() -> f64 { 12.0 }
fn d_scanlines() -> usize { 8 }
fn d_max_zoom() -> f64 { 1.15 }
fn d_width() -> f64 { 1920.0 }
fn d_height() -> f64 { 1080.0 }
fn d_eq_freq() -> f32 { 3_000.0 }
fn d_eq_thresh() -> f32 { -18.0 }
fn d_eq_max_cut() -> f32 { 9.0 }
fn d_deess_thresh() -> f32 { -12.0 }
fn d_iso_strength() -> f32 { 1.2 }
fn d_beta() -> f32 { 0.01 }
fn d_std() -> String { "netflix_timed_text".to_string() }
fn d_fps() -> f64 { 24.0 }

#[derive(Debug, Deserialize)]
struct MulticamSyncReq {
    #[serde(default = "d_sr")] sample_rate_hz: u32,
    #[serde(default = "d_delay")] delay_samples: f64,
    #[serde(default = "d_drift")] drift_ppm: f64,
    #[serde(default = "d_min_psr")] min_psr: f64,
    #[serde(default)] reference_samples: Option<Vec<f32>>,
    #[serde(default)] target_samples: Option<Vec<f32>>,
}

#[derive(Debug, Deserialize)]
struct LutCubeCieReq {
    #[serde(default)] cube_text: Option<String>,
    #[serde(default = "d_gamut")] gamut: String,
    #[serde(default = "d_true")] input_is_srgb: bool,
    #[serde(default)] samples: Option<Vec<[f32; 3]>>,
}

#[derive(Debug, Deserialize)]
struct GyroStabilizeReq {
    #[serde(default = "d_smoother")] smoother: String,
    #[serde(default = "d_sg_order")] sg_order: u32,
    #[serde(default = "d_readout_ms")] readout_ms: f64,
    #[serde(default = "d_scanlines")] scanline_count: usize,
    #[serde(default = "d_max_zoom")] max_zoom: f64,
    #[serde(default = "d_width")] width: f64,
    #[serde(default = "d_height")] height: f64,
}

#[derive(Debug, Deserialize)]
struct DynamicEqIsolateReq {
    #[serde(default = "d_sr")] sample_rate_hz: u32,
    #[serde(default = "d_eq_freq")] eq_freq_hz: f32,
    #[serde(default = "d_eq_thresh")] eq_threshold_db: f32,
    #[serde(default = "d_eq_max_cut")] eq_max_cut_db: f32,
    #[serde(default = "d_deess_thresh")] deess_threshold_db: f32,
    #[serde(default = "d_iso_strength")] isolate_strength: f32,
    #[serde(default = "d_beta")] spectral_floor_beta: f32,
}

#[derive(Debug, Deserialize)]
struct CaptionComplianceReq {
    #[serde(default = "d_std")] standard: String,
    #[serde(default = "d_fps")] fps: f64,
    #[serde(default = "d_true")] auto_fix: bool,
    #[serde(default)] cues: Option<Vec<CaptionCue>>,
}

fn parse_req<T: for<'de> Deserialize<'de>>(raw: &str, label: &str) -> Result<T, String> {
    if raw.trim().is_empty() {
        return Err(format!("{label} request JSON must not be empty"));
    }
    serde_json::from_str(raw).map_err(|err| format!("invalid {label} JSON: {err}"))
}

fn gen_sync_pair(len: usize, delay: f64, drift_ppm: f64) -> (Vec<f32>, Vec<f32>) {
    let (pad, total) = (256usize, len + 512);
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    let src: Vec<f64> = (0..total).map(|_| {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        0.45 * (((state >> 33) as f64) / (u32::MAX as f64 * 0.5) - 1.0)
    }).collect();
    let sample_at = |pos: f64| -> f32 {
        let p = pos.clamp(0.0, (total - 2) as f64);
        let idx = p.floor() as usize;
        let frac = p - idx as f64;
        (src[idx] * (1.0 - frac) + src[idx + 1] * frac) as f32
    };
    let scale = drift_ppm * 1e-6;
    let reference = (0..len).map(|i| src[pad + i] as f32).collect();
    let target = (0..len).map(|i| sample_at((pad + i) as f64 - delay - (i as f64) * scale)).collect();
    (reference, target)
}

fn handle_multicam_sync(request_json: &str) -> Result<String, String> {
    let req: MulticamSyncReq = parse_req(request_json, "multicam sync")?;
    if !req.delay_samples.is_finite() || !req.drift_ppm.is_finite() {
        return Err("delay_samples and drift_ppm must be finite".to_string());
    }
    let (reference, target) = match (req.reference_samples, req.target_samples) {
        (Some(r), Some(t)) => (r, t),
        (Some(_), None) | (None, Some(_)) => {
            return Err("provide both reference_samples and target_samples, or neither".to_string());
        }
        (None, None) => gen_sync_pair(SYNTH_SYNC_LEN, req.delay_samples, req.drift_ppm),
    };
    if reference.len() > MAX_SYNC_SAMPLES || target.len() > MAX_SYNC_SAMPLES {
        return Err(format!("sample buffer exceeds cap of {MAX_SYNC_SAMPLES}"));
    }
    let cfg = MulticamSyncConfig { sample_rate: req.sample_rate_hz, min_psr: req.min_psr, ..MulticamSyncConfig::default() };
    let r = sync_multicam_audio(&MulticamSyncRequest { reference, target, config: cfg }).map_err(|e| e.to_string())?;
    Ok(json!({
        "ok": true,
        "data": {
            "accepted": r.accepted, "status": r.status.as_str(), "delay_samples": r.offset_samples,
            "delay_ms": r.offset_ms, "psr": r.psr, "drift_ppm": r.drift_ppm, "window_count": r.window_count,
        }
    }).to_string())
}

fn handle_lut_cube_cie(request_json: &str) -> Result<String, String> {
    let req: LutCubeCieReq = parse_req(request_json, "LUT cube CIE")?;
    let gamut = req.gamut.to_ascii_lowercase();
    if !matches!(gamut.as_str(), "rec709" | "display_p3" | "rec2020") {
        return Err(format!("unsupported gamut: {}", req.gamut));
    }
    let cube_text = req.cube_text.unwrap_or_else(|| DEFAULT_CUBE_3D.to_string());
    let samples = req.samples.unwrap_or_else(|| vec![
        [0.0, 0.0, 0.0], [0.5, 0.5, 0.5], [1.0, 1.0, 1.0], [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.9, 0.5, 0.2], [0.2, 0.6, 0.85],
    ]);
    let r = run_lut_cube_cie(&LutCubeCieRequest { cube_text, samples, input_is_srgb: req.input_is_srgb })
        .map_err(|e| e.to_string())?;
    let gamut_violations = match gamut.as_str() {
        "display_p3" => r.histogram.display_p3_violations,
        "rec2020" => r.histogram.rec2020_violations,
        _ => r.histogram.rec709_violations,
    } as usize;
    Ok(json!({
        "ok": true,
        "data": {
            "title": r.title.unwrap_or_default(), "lut_size": r.size,
            "is_3d": matches!(r.kind, CubeLutKind::Lut3D),
            "wgsl_validated": validate_lut_tetrahedral_cie_wgsl().is_ok(),
            "sample_count": r.histogram.total_samples as usize, "gamut_violations": gamut_violations,
            "gamut": gamut,
            "xy_nonzero_bins": r.histogram.xy_bins.iter().filter(|&&v| v > 0).count(),
            "uv_nonzero_bins": r.histogram.uv_prime_bins.iter().filter(|&&v| v > 0).count(),
        }
    }).to_string())
}

fn quat_jerk_energy(qs: &[UnitQuat]) -> f64 {
    qs.windows(3).map(|w| {
        let (a, b, c) = (w[0].to_array(), w[1].to_array(), w[2].to_array());
        (0..4).map(|k| (a[k] - 2.0 * b[k] + c[k]).powi(2)).sum::<f64>()
    }).sum()
}

fn handle_gyro_stabilize(request_json: &str) -> Result<String, String> {
    let req: GyroStabilizeReq = parse_req(request_json, "gyro stabilize")?;
    let smoother_kind = match req.smoother.as_str() {
        "savitzky_golay" => match req.sg_order {
            2 => GyroSmootherKind::SavitzkyGolay2,
            4 => GyroSmootherKind::SavitzkyGolay4,
            other => return Err(format!("unsupported sg_order {other}; expected 2 or 4")),
        },
        "irls_tripod" => GyroSmootherKind::IrlsTripodLock,
        other => return Err(format!("unsupported smoother: {other}")),
    };
    if !req.width.is_finite() || !req.height.is_finite() || req.width < 16.0 || req.height < 16.0 {
        return Err("width and height must be finite and >= 16.0".to_string());
    }
    let cfg = GyroStabilizeConfig {
        smoother: smoother_kind, sg_window: 7, readout_ms: req.readout_ms, scanline_count: req.scanline_count,
        frame_width: req.width.round() as u32, frame_height: req.height.round() as u32,
        max_zoom: req.max_zoom, ..GyroStabilizeConfig::default()
    };
    let samples: Vec<GyroSample> = (0..SYNTH_GYRO_FRAMES).map(|i| {
        let (t, jitter) = (i as f64 / 30.0, if i % 2 == 0 { 0.35 } else { -0.35 });
        GyroSample { wx: 0.08 * (TAU * 0.5 * t).sin() + jitter * 0.5, wy: 0.15 + jitter * 0.8, wz: jitter * 0.25, dt_sec: 1.0 / 30.0 }
    }).collect();
    let r = run_gyro_stabilize(&samples, &cfg).map_err(|e| e.to_string())?;
    let raw_qs: Vec<UnitQuat> = r.frames.iter().map(|f| f.raw_quat).collect();
    let smooth_qs: Vec<UnitQuat> = r.frames.iter().map(|f| f.smooth_quat).collect();
    let (raw_e, smooth_e) = (quat_jerk_energy(&raw_qs), quat_jerk_energy(&smooth_qs));
    let jitter_reduction_pct = if raw_e > 1e-12 { ((1.0 - smooth_e / raw_e) * 100.0).clamp(0.0, 100.0) } else { 0.0 };
    let hemisphere_continuous = raw_qs.windows(2).all(|w| w[0].dot(w[1]) >= -1e-9)
        && smooth_qs.windows(2).all(|w| w[0].dot(w[1]) >= -1e-9);
    Ok(json!({
        "ok": true,
        "data": {
            "frame_count": r.frames.len(), "smoother": req.smoother, "auto_zoom": r.auto_zoom,
            "within_max_zoom": r.auto_zoom <= req.max_zoom + 1e-9, "jitter_reduction_pct": jitter_reduction_pct,
            "scanline_count": r.frames.first().map_or(0, |f| f.scanlines.len()),
            "hemisphere_continuous": hemisphere_continuous,
        }
    }).to_string())
}

fn rms_slice(buf: &[f32]) -> f64 {
    if buf.is_empty() { return 0.0; }
    (buf.iter().map(|&x| (x as f64) * (x as f64)).sum::<f64>() / buf.len() as f64).sqrt()
}

fn handle_dynamic_eq_isolate(request_json: &str) -> Result<String, String> {
    let req: DynamicEqIsolateReq = parse_req(request_json, "dynamic EQ isolate")?;
    if req.sample_rate_hz == 0 {
        return Err("sample_rate_hz must be greater than zero".to_string());
    }
    if !req.eq_freq_hz.is_finite() || !req.eq_threshold_db.is_finite() || !req.eq_max_cut_db.is_finite()
        || !req.deess_threshold_db.is_finite() || !req.isolate_strength.is_finite() || !req.spectral_floor_beta.is_finite()
    {
        return Err("all DSP parameters must be finite".to_string());
    }
    let sr = req.sample_rate_hz as f64;
    let samples: Vec<f32> = (0..SYNTH_EQ_LEN).map(|i| {
        let t = i as f64 / sr;
        let noise = 0.01 * ((TAU * 137.0 * t).sin() + (TAU * 911.0 * t).cos());
        if i < SYNTH_EQ_LEN / 2 {
            noise as f32
        } else {
            (noise + 0.35 * (TAU * req.eq_freq_hz as f64 * t).sin() + 0.32 * (TAU * 6_500.0 * t).sin()) as f32
        }
    }).collect();
    let ratio_threshold = 10.0_f32.powf(req.deess_threshold_db / 20.0).clamp(0.05, 0.95);
    let r = process_dynamic_eq_isolate(&DynamicEqIsolateRequest {
        samples: samples.clone(),
        sample_rate: req.sample_rate_hz,
        eq_bands: vec![DynamicEqBandConfig {
            freq_hz: req.eq_freq_hz, threshold_db: req.eq_threshold_db,
            max_cut_db: req.eq_max_cut_db, ..DynamicEqBandConfig::default()
        }],
        deesser: SplitDeEsserConfig { ratio_threshold, ..SplitDeEsserConfig::default() },
        isolate: DialogueIsolateConfig {
            over_subtraction_alpha: req.isolate_strength, spectral_floor_beta: req.spectral_floor_beta,
            noise_profile_frames: 6, ..DialogueIsolateConfig::default()
        },
    }).map_err(|e| e.to_string())?;
    let mid = samples.len() / 2;
    let in_snr = 20.0 * (rms_slice(&samples[mid..]).max(1e-12) / rms_slice(&samples[..mid]).max(1e-12)).log10();
    let out_snr = 20.0 * (rms_slice(&r.output[mid..]).max(1e-12) / rms_slice(&r.output[..mid]).max(1e-12)).log10();
    let snr_improvement_db = if (out_snr - in_snr).is_finite() { out_snr - in_snr } else { 0.0 };
    Ok(json!({
        "ok": true,
        "data": {
            "sample_count": r.output.len(),
            "eq_max_gain_reduction_db": r.eq_max_reduction_db.first().copied().unwrap_or(0.0) as f64,
            "deess_max_reduction_db": r.deesser_max_reduction_db as f64,
            "snr_improvement_db": snr_improvement_db,
            "denormals_flushed": r.output.iter().all(|&s| s == 0.0 || (s as f64).abs() >= DENORMAL_FLUSH_THRESHOLD),
            "all_finite": r.output.iter().all(|s| s.is_finite()),
        }
    }).to_string())
}

fn default_multilingual_cues() -> Vec<CaptionCue> {
    vec![
        CaptionCue { index: 1, start_ms: 0.0, end_ms: 500.0, text: "Welcome to CapStudio professional broadcast caption compliance check today".to_string() },
        CaptionCue { index: 2, start_ms: 600.0, end_ms: 2_600.0, text: "नमस्ते प्रशिक्षण कार्यक्रम में आपका हार्दिक स्वागत है".to_string() },
        CaptionCue { index: 3, start_ms: 2_800.0, end_ms: 4_800.0, text: "مرحبا CapStudio 2026".to_string() },
    ]
}

fn is_devanagari_combining(c: char) -> bool {
    matches!(c, '\u{0900}'..='\u{0903}' | '\u{093A}'..='\u{093C}' | '\u{093E}'..='\u{094F}' | '\u{0951}'..='\u{0957}' | '\u{0962}'..='\u{0963}')
}

fn is_arabic(c: char) -> bool {
    matches!(c, '\u{0600}'..='\u{06FF}' | '\u{0750}'..='\u{077F}' | '\u{08A0}'..='\u{08FF}' | '\u{FB50}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFF}')
}

fn handle_caption_compliance(request_json: &str) -> Result<String, String> {
    let req: CaptionComplianceReq = parse_req(request_json, "caption compliance")?;
    let std_enum = match req.standard.as_str() {
        "cea608" => CaptionStandard::Cea608,
        "cea708" => CaptionStandard::Cea708,
        "ebu_tt_d" => CaptionStandard::EbuTtD,
        "netflix_timed_text" => CaptionStandard::NetflixTimedText,
        other => return Err(format!("unsupported caption standard: {other}")),
    };
    let cues = req.cues.unwrap_or_else(default_multilingual_cues);
    if cues.len() > MAX_CUES_FFI {
        return Err(format!("cue count {} exceeds cap {MAX_CUES_FFI}", cues.len()));
    }
    let mut orig_sorted = cues.clone();
    orig_sorted.sort_by(|a, b| a.start_ms.total_cmp(&b.start_ms));
    let r = validate_and_fix_captions(&CaptionComplianceRequest {
        standard: std_enum, fps: req.fps, cues, shot_changes_ms: Vec::new(),
        cps_latin_override: None, cps_cjk_indic_override: None, auto_fix: req.auto_fix,
    }).map_err(|e| e.to_string())?;
    let fixed_cue_count = r.fixed_cues.iter().zip(orig_sorted.iter()).filter(|(a, b)| a != b).count();
    let devanagari_intact = r.fixed_cues.iter().all(|c| {
        c.text.split('\n').all(|l| l.chars().next().is_none_or(|ch| !is_devanagari_combining(ch)))
    });
    let arabic_bidi_isolated = r.fixed_cues.iter().all(|c| c.text.split('\n').all(|l| {
        let mixed = l.chars().any(is_arabic) && l.chars().any(|ch| ch.is_ascii_alphanumeric());
        !mixed || (l.contains(BIDI_FSI) && l.contains(BIDI_PDI))
    }));
    let passed_after_fix = validate_and_fix_captions(&CaptionComplianceRequest {
        standard: std_enum, fps: req.fps, cues: r.fixed_cues.clone(), shot_changes_ms: Vec::new(),
        cps_latin_override: None, cps_cjk_indic_override: None, auto_fix: false,
    }).map(|v| v.compliant).unwrap_or(false);
    Ok(json!({
        "ok": true,
        "data": {
            "standard": req.standard, "cue_count": r.total_cues, "violation_count": r.violations.len(),
            "fixed_cue_count": fixed_cue_count, "devanagari_intact": devanagari_intact,
            "arabic_bidi_isolated": arabic_bidi_isolated, "passed_after_fix": passed_after_fix,
        }
    }).to_string())
}

fn invoke_m23_json_ffi(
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
pub unsafe extern "C" fn capstudio_multicam_sync_json(req_json: *const c_char) -> *mut c_char {
    invoke_m23_json_ffi("capstudio_multicam_sync_json", req_json, handle_multicam_sync)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_lut_cube_cie_json(req_json: *const c_char) -> *mut c_char {
    invoke_m23_json_ffi("capstudio_lut_cube_cie_json", req_json, handle_lut_cube_cie)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_gyro_stabilize_json(req_json: *const c_char) -> *mut c_char {
    invoke_m23_json_ffi("capstudio_gyro_stabilize_json", req_json, handle_gyro_stabilize)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_dynamic_eq_isolate_json(req_json: *const c_char) -> *mut c_char {
    invoke_m23_json_ffi("capstudio_dynamic_eq_isolate_json", req_json, handle_dynamic_eq_isolate)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_caption_compliance_json(req_json: *const c_char) -> *mut c_char {
    invoke_m23_json_ffi("capstudio_caption_compliance_json", req_json, handle_caption_compliance)
}
