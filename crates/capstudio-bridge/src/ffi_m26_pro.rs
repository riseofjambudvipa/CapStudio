// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI FFI exports for Milestone 26.6 — M26 Pro Engines (`#97–#101`).

use std::collections::BTreeMap;
use std::f64::consts::TAU;
use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_api::RationalTime;
use capstudio_audio::audio_restoration::{AudioRestorationConfig, restore_audio_f32};
use capstudio_interchange::imf_package::{
    ImfAssetEntry, ImfAssetMap, ImfCompositionPlaylist, ImfEditRate, ImfHashAlgorithm,
    ImfPackingList, ImfPklAsset, ImfResource, ImfSegment, ImfSequence, ImfSequenceKind,
    ImfValidationSeverity, validate_imf_package,
};
use capstudio_interchange::imf_xml::{
    base64_encode, emit_asset_map_xml, emit_cpl_xml, emit_pkl_xml, parse_asset_map_xml,
    parse_cpl_xml, parse_pkl_xml, sha1_digest, sha256_digest,
};
use capstudio_shaders::color_wheels_grade::{
    AdaptationMethod, ColorWheelTriplet, ColorWheelsConfig, apply_color_wheels_rgba8,
    validate_color_wheels_wgsl,
};
use capstudio_timeline::tempo_map::{
    GridDivision, PPQN, SnapMode, TempoCurve, TempoMap, TempoNode, TimeSignature,
};
use capstudio_timeline::tempo_map_ops::{
    quantize_time_to_frame, snap_time_to_grid, validate_tempo_map,
};
use capstudio_vfx::telea_inpaint::{TeleaInpaintConfig, inpaint_telea_rgba8};
use serde::Deserialize;
use serde_json::json;

use crate::ffi_abi::{error_json, into_c_string};
use crate::ffi_contract::MAX_FFI_PAYLOAD_BYTES;

fn d_cw_dim() -> u32 { 16 } fn d_telea_dim() -> u32 { 24 }
fn d_temp_k() -> f64 { 6500.0 } fn d_one_f64() -> f64 { 1.0 }
fn d_pivot() -> f64 { 0.435 } fn d_bradford() -> String { "bradford".to_string() }
fn d_eps() -> u32 { 5 } fn d_dilate() -> u32 { 1 }
fn d_thresh() -> f32 { 0.5 } fn d_sr() -> u32 { 48_000 }
fn d_ch() -> u16 { 1 } fn d_dehum_hz() -> f64 { 50.0 }
fn d_harm() -> usize { 4 } fn d_true() -> bool { true }
fn d_base_bpm() -> f64 { 120.0 } fn d_target_bpm() -> f64 { 140.0 }
fn d_linear() -> String { "linear".to_string() } fn d_ramp_end() -> f64 { 10.0 }
fn d_query_sec() -> f64 { 5.0 } fn d_four() -> u16 { 4 }
fn d_quarter() -> String { "quarter".to_string() } fn d_sha256() -> String { "sha256".to_string() }
fn d_fps_num() -> u64 { 30_000 } fn d_fps_den() -> u64 { 1_001 }

#[derive(Debug, Deserialize)]
struct ColorWheelsReq {
    #[serde(default = "d_cw_dim")] width: u32,
    #[serde(default = "d_cw_dim")] height: u32,
    #[serde(default = "d_temp_k")] temperature_k: f64,
    #[serde(default)] tint_duv: f64,
    #[serde(default = "d_bradford")] adaptation: String,
    #[serde(default = "d_one_f64")] contrast: f64,
    #[serde(default = "d_pivot")] pivot: f64,
    #[serde(default = "d_one_f64")] saturation: f64,
    #[serde(default)] lift_y: Option<f64>, #[serde(default)] gamma_y: Option<f64>,
    #[serde(default)] gain_y: Option<f64>, #[serde(default)] offset_y: Option<f64>,
    #[serde(default)] log_shadow_y: Option<f64>, #[serde(default)] log_midtone_y: Option<f64>,
    #[serde(default)] log_highlight_y: Option<f64>, #[serde(default)] rgba8: Option<Vec<u8>>,
}

#[derive(Debug, Deserialize)]
struct TeleaInpaintReq {
    #[serde(default = "d_telea_dim")] width: u32,
    #[serde(default = "d_telea_dim")] height: u32,
    #[serde(default = "d_eps")] epsilon_radius: u32,
    #[serde(default = "d_dilate")] mask_dilate_px: u32,
    #[serde(default = "d_thresh")] mask_threshold: f32,
    #[serde(default)] rgba8: Option<Vec<u8>>,
    #[serde(default)] mask: Option<Vec<f32>>,
}

#[derive(Debug, Deserialize)]
struct AudioRestoreReq {
    #[serde(default = "d_sr")] sample_rate_hz: u32,
    #[serde(default = "d_ch")] channels: u16,
    #[serde(default = "d_dehum_hz")] dehum_hz: f64,
    #[serde(default = "d_harm")] dehum_harmonics: usize,
    #[serde(default = "d_true")] deplosive_enabled: bool,
    #[serde(default = "d_true")] declick_enabled: bool,
    #[serde(default = "d_true")] declip_enabled: bool,
    #[serde(default)] samples: Option<Vec<f32>>,
}

#[derive(Debug, Deserialize)]
struct TempoMapEvalReq {
    #[serde(default = "d_base_bpm")] base_bpm: f64,
    #[serde(default = "d_target_bpm")] target_bpm: f64,
    #[serde(default = "d_linear")] curve: String,
    #[serde(default = "d_ramp_end")] ramp_end_sec: f64,
    #[serde(default = "d_query_sec")] query_sec: f64,
    #[serde(default = "d_four")] time_sig_num: u16,
    #[serde(default = "d_four")] time_sig_den: u16,
    #[serde(default = "d_quarter")] grid_division: String,
    #[serde(default = "d_fps_num")] fps_num: u64,
    #[serde(default = "d_fps_den")] fps_den: u64,
}

#[derive(Debug, Deserialize)]
struct ImfValidateReq {
    #[serde(default = "d_sha256")] hash_algorithm: String,
    #[serde(default)] asset_map_xml: Option<String>,
    #[serde(default)] pkl_xml: Option<String>,
    #[serde(default)] cpl_xml: Option<String>,
    #[serde(default)] tamper_test: bool,
}

fn parse_req<T: for<'de> Deserialize<'de>>(raw: &str, label: &str) -> Result<T, String> {
    if raw.trim().is_empty() { return Err(format!("{label} request JSON must not be empty")); }
    serde_json::from_str(raw).map_err(|err| format!("invalid {label} JSON: {err}"))
}

fn make_gradient_rgba8(width: u32, height: u32) -> Vec<u8> {
    let mut rgba = Vec::with_capacity((width as usize) * (height as usize) * 4);
    for y in 0..height {
        for x in 0..width {
            let r = ((x * 255) / width.max(1)) as u8;
            let g = ((y * 255) / height.max(1)) as u8;
            rgba.extend_from_slice(&[r, g, 255_u8.saturating_sub(r / 2), 255]);
        }
    }
    rgba
}

fn rec709_luma(r: u8, g: u8, b: u8) -> f64 {
    (0.2126 * f64::from(r) + 0.7152 * f64::from(g) + 0.0722 * f64::from(b)) / 255.0
}

fn handle_color_wheels_grade(request_json: &str) -> Result<String, String> {
    let req: ColorWheelsReq = parse_req(request_json, "color wheels grade")?;
    if req.width == 0 || req.height == 0 || req.width > 256 || req.height > 256 {
        return Err("color wheels width/height must be in 1..=256".to_string());
    }
    let adapt_name = req.adaptation.to_ascii_lowercase();
    let method = match adapt_name.as_str() {
        "bradford" => AdaptationMethod::Bradford,
        "cat16" => AdaptationMethod::Cat16,
        other => return Err(format!("unsupported adaptation method '{other}'")),
    };
    validate_color_wheels_wgsl().map_err(|e| e.to_string())?;
    let mut cfg = ColorWheelsConfig {
        contrast: req.contrast as f32,
        pivot: req.pivot as f32,
        saturation: req.saturation as f32,
        ..ColorWheelsConfig::default()
    };
    cfg.white_balance.kelvin = req.temperature_k;
    cfg.white_balance.tint_duv = req.tint_duv;
    cfg.white_balance.method = method;
    for (slot, val) in [
        (&mut cfg.lift, req.lift_y), (&mut cfg.gamma, req.gamma_y), (&mut cfg.gain, req.gain_y),
        (&mut cfg.offset, req.offset_y), (&mut cfg.log_shadow, req.log_shadow_y),
        (&mut cfg.log_midtone, req.log_midtone_y), (&mut cfg.log_highlight, req.log_highlight_y),
    ] {
        if let Some(v) = val { let f = v as f32; *slot = ColorWheelTriplet::new(f, f, f); }
    }
    let rgba = req.rgba8.unwrap_or_else(|| make_gradient_rgba8(req.width, req.height));
    let (out, rep) = apply_color_wheels_rgba8(&rgba, req.width, req.height, &cfg).map_err(|e| e.to_string())?;
    let sum_luma_delta: f64 = rgba.as_chunks::<4>().0.iter().zip(out.as_chunks::<4>().0.iter())
        .map(|(a, b)| rec709_luma(b[0], b[1], b[2]) - rec709_luma(a[0], a[1], a[2])).sum();
    let mean_luma_delta = if rep.pixel_count > 0 { sum_luma_delta / rep.pixel_count as f64 } else { 0.0 };
    Ok(json!({
        "ok": true,
        "data": {
            "wgsl_validated": true, "adaptation": adapt_name, "temperature_k": req.temperature_k,
            "tint_duv": req.tint_duv, "pixels_processed": rep.pixel_count,
            "identity_bypass": rep.is_identity, "mean_luma_delta": mean_luma_delta,
            "output_bytes": out.len(),
        }
    }).to_string())
}

fn check_unmasked_preserved(src: &[u8], dst: &[u8], width: u32, height: u32, mask: &[f32], thr: f32, dil: u32) -> bool {
    let (w, h) = (width as usize, height as usize);
    let r = usize::try_from(dil).unwrap_or(w.max(h));
    for y in 0..h {
        for x in 0..w {
            let (y0, y1) = (y.saturating_sub(r), y.saturating_add(r).min(h.saturating_sub(1)));
            let (x0, x1) = (x.saturating_sub(r), x.saturating_add(r).min(w.saturating_sub(1)));
            let mut near = false;
            'scan: for ny in y0..=y1 {
                for nx in x0..=x1 {
                    if mask[ny * w + nx] > thr { near = true; break 'scan; }
                }
            }
            if !near {
                let p = (y * w + x) * 4;
                if src[p..p + 4] != dst[p..p + 4] { return false; }
            }
        }
    }
    true
}

fn handle_telea_inpaint(request_json: &str) -> Result<String, String> {
    let req: TeleaInpaintReq = parse_req(request_json, "telea inpaint")?;
    if req.width == 0 || req.height == 0 || req.width > 256 || req.height > 256 {
        return Err("telea inpaint width/height must be in 1..=256".to_string());
    }
    let cfg = TeleaInpaintConfig {
        epsilon_radius: req.epsilon_radius, mask_threshold: req.mask_threshold, mask_dilate_px: req.mask_dilate_px,
    };
    let rgba = req.rgba8.unwrap_or_else(|| make_gradient_rgba8(req.width, req.height));
    let mask = req.mask.unwrap_or_else(|| {
        let mut m = vec![0.0_f32; (req.width as usize) * (req.height as usize)];
        let (cx, cy) = (req.width / 2, req.height / 2);
        for y in cy.saturating_sub(2)..(cy + 2).min(req.height) {
            for x in cx.saturating_sub(2)..(cx + 2).min(req.width) { m[(y * req.width + x) as usize] = 1.0; }
        }
        m
    });
    let res = inpaint_telea_rgba8(&rgba, req.width, req.height, &mask, &cfg).map_err(|e| e.to_string())?;
    let preserved = check_unmasked_preserved(&rgba, &res.rgba, res.width, res.height, &mask, cfg.mask_threshold, cfg.mask_dilate_px);
    let roi_pixels = (res.metrics.roi_width as usize) * (res.metrics.roi_height as usize);
    Ok(json!({
        "ok": true,
        "data": {
            "width": res.width, "height": res.height, "masked_pixels": res.metrics.masked_pixels,
            "roi_pixels": roi_pixels, "epsilon_radius": cfg.epsilon_radius,
            "output_bytes": res.rgba.len(), "unmasked_preserved": preserved,
        }
    }).to_string())
}

fn handle_audio_restore(request_json: &str) -> Result<String, String> {
    let req: AudioRestoreReq = parse_req(request_json, "audio restore")?;
    if req.channels == 0 || req.channels > 16 { return Err("channels must be in 1..=16".to_string()); }
    let mut cfg = AudioRestorationConfig::default();
    if req.dehum_hz == 0.0 {
        cfg.dehum.enabled = false;
    } else {
        cfg.dehum.enabled = true;
        cfg.dehum.fundamental_hz = req.dehum_hz;
        cfg.dehum.harmonics = req.dehum_harmonics;
    }
    cfg.deplosive.enabled = req.deplosive_enabled;
    cfg.declick.enabled = req.declick_enabled;
    cfg.declip.enabled = req.declip_enabled;
    let samples = match req.samples {
        Some(s) => s,
        None => {
            let ch = usize::from(req.channels);
            let frames = (req.sample_rate_hz / 4).clamp(1, 96_000) as usize;
            let total = frames.checked_mul(ch).ok_or_else(|| "audio buffer size overflow".to_string())?;
            let sr = f64::from(req.sample_rate_hz.max(1));
            let mut buf = Vec::new();
            buf.try_reserve_exact(total).map_err(|_| "audio buffer allocation failed".to_string())?;
            for f in 0..frames {
                let t = f as f64 / sr;
                let click = if f == frames / 2 { 0.85 } else { 0.0 };
                let s = (0.25 * (TAU * 440.0 * t).sin() + 0.15 * (TAU * 50.0 * t).sin() + click) as f32;
                for _ in 0..ch { buf.push(s); }
            }
            buf
        }
    };
    let res = restore_audio_f32(&samples, u32::from(req.channels), req.sample_rate_hz, &cfg).map_err(|e| e.to_string())?;
    let r = res.report;
    Ok(json!({
        "ok": true,
        "data": {
            "sample_rate_hz": r.sample_rate_hz, "channels": req.channels,
            "samples_processed": res.samples.len(), "clicks_repaired": r.clicks_detected,
            "clipped_runs_repaired": r.clipped_regions_detected,
            "dehum_applied": cfg.dehum.enabled && r.notches_applied > 0,
            "deplosive_applied": cfg.deplosive.enabled, "peak_abs": r.peak_out_abs,
        }
    }).to_string())
}

fn sec_to_rational(sec: f64, label: &str) -> Result<RationalTime, String> {
    if !sec.is_finite() || sec < 0.0 { return Err(format!("{label} must be finite and >= 0.0")); }
    RationalTime::new((sec * 1_000_000.0).round() as i64, 1_000_000).map_err(|e| e.to_string())
}

fn handle_tempo_map_eval(request_json: &str) -> Result<String, String> {
    let req: TempoMapEvalReq = parse_req(request_json, "tempo map eval")?;
    if !req.base_bpm.is_finite() || !req.target_bpm.is_finite() || req.base_bpm <= 0.0 || req.target_bpm <= 0.0 {
        return Err("base_bpm and target_bpm must be finite and > 0.0".to_string());
    }
    if !req.ramp_end_sec.is_finite() || req.ramp_end_sec <= 0.0 {
        return Err("ramp_end_sec must be finite and > 0.0".to_string());
    }
    let curve = match req.curve.to_ascii_lowercase().as_str() {
        "step" => TempoCurve::Step, "linear" => TempoCurve::Linear, "exponential" => TempoCurve::Exponential,
        other => return Err(format!("unsupported tempo curve '{other}'")),
    };
    let div = match req.grid_division.to_ascii_lowercase().as_str() {
        "quarter" => GridDivision::Quarter, "eighth" => GridDivision::Eighth,
        "sixteenth" => GridDivision::Sixteenth, "eighth_triplet" => GridDivision::TripletEighth,
        other => return Err(format!("unsupported grid_division '{other}'")),
    };
    let fps_num = i64::try_from(req.fps_num).map_err(|_| "fps_num overflow".to_string())?;
    let fps_den = i64::try_from(req.fps_den).map_err(|_| "fps_den overflow".to_string())?;
    let (ramp_end, query_time) = (sec_to_rational(req.ramp_end_sec, "ramp_end_sec")?, sec_to_rational(req.query_sec, "query_sec")?);
    let map = TempoMap {
        nodes: vec![
            TempoNode { time: RationalTime::ZERO, bpm_micro: (req.base_bpm * 1_000_000.0).round() as u64, curve },
            TempoNode { time: ramp_end, bpm_micro: (req.target_bpm * 1_000_000.0).round() as u64, curve: TempoCurve::Step },
        ],
        time_signatures: vec![TimeSignature { bar: 1, numerator: req.time_sig_num, denominator: req.time_sig_den }],
    };
    validate_tempo_map(&map).map_err(|e| e.to_string())?;
    let _fq = quantize_time_to_frame(query_time, fps_num, fps_den, SnapMode::Nearest).map_err(|e| e.to_string())?;
    let tick = map.time_to_ticks(query_time).map_err(|e| e.to_string())?;
    let pos = map.ticks_to_musical_pos(tick).map_err(|e| e.to_string())?;
    let bpm_at_query = map.bpm_at_time(query_time).map_err(|e| e.to_string())?;
    let snapped = snap_time_to_grid(&map, query_time, div, SnapMode::Nearest).map_err(|e| e.to_string())?;
    let rt_tick = map.time_to_ticks(map.ticks_to_time(tick).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    Ok(json!({
        "ok": true,
        "data": {
            "ppqn": PPQN as u64, "query_sec": req.query_sec, "tick": tick, "bar": pos.bar,
            "beat": pos.beat, "beat_tick": u32::from(pos.tick), "bpm_at_query": bpm_at_query,
            "snapped_sec": snapped.to_display_seconds(), "roundtrip_tick_error": (rt_tick - tick).abs(),
        }
    }).to_string())
}

type DefaultImfPackage = (String, String, String, BTreeMap<String, Vec<u8>>);

fn build_default_imf_xmls(alg: ImfHashAlgorithm) -> Result<DefaultImfPackage, String> {
    let payload = b"CAPSTUDIO_M26_IMF_PAYLOAD_V1".to_vec();
    let digest_b64 = match alg {
        ImfHashAlgorithm::Sha1 => base64_encode(&sha1_digest(&payload)),
        ImfHashAlgorithm::Sha256 => base64_encode(&sha256_digest(&payload)),
    };
    let aid = "urn:uuid:11111111-2222-3333-4444-555555555555".to_string();
    let am = ImfAssetMap {
        id: "urn:uuid:aaaaaaaa-0000-0000-0000-000000000001".into(), creator: "CapStudio".into(),
        volume_count: 1, issue_date: "2026-12-24T00:00:00Z".into(), issuer: "CapStudio".into(),
        assets: vec![ImfAssetEntry { id: aid.clone(), packing_list: false, path: "media/video_01.mxf".into(), offset: 0, length: Some(payload.len() as u64) }],
    };
    let pkl = ImfPackingList {
        id: "urn:uuid:bbbbbbbb-0000-0000-0000-000000000001".into(), annotation: Some("M26 default PKL".into()),
        issue_date: "2026-12-24T00:00:00Z".into(), issuer: "CapStudio".into(), creator: "CapStudio".into(),
        assets: vec![ImfPklAsset { id: aid.clone(), annotation: Some("Main video".into()), hash_algorithm: alg, hash_base64: digest_b64, size: payload.len() as u64, mime_type: "application/mxf".into(), original_file_name: Some("video_01.mxf".into()) }],
    };
    let cpl = ImfCompositionPlaylist {
        id: "urn:uuid:cccccccc-0000-0000-0000-000000000001".into(), annotation: Some("M26 default CPL".into()),
        issue_date: "2026-12-24T00:00:00Z".into(), issuer: "CapStudio".into(), creator: "CapStudio".into(),
        content_title: "CapStudio M26 Test".into(), edit_rate: ImfEditRate { num: 24, den: 1 },
        segments: vec![ImfSegment {
            id: "urn:uuid:dddddddd-0000-0000-0000-000000000001".into(),
            sequences: vec![ImfSequence {
                id: "urn:uuid:eeeeeeee-0000-0000-0000-000000000001".into(),
                track_id: "urn:uuid:ffffffff-0000-0000-0000-000000000001".into(),
                kind: ImfSequenceKind::MainImage,
                resources: vec![ImfResource { id: "urn:uuid:99999999-0000-0000-0000-000000000001".into(), track_file_id: Some(aid.clone()), edit_rate: ImfEditRate { num: 24, den: 1 }, intrinsic_duration: 48, entry_point: 0, source_duration: 48, repeat_count: 1, source_encoding: None }],
                markers: vec![],
            }],
        }],
    };
    let mut payloads = BTreeMap::new();
    payloads.insert(aid, payload);
    Ok((emit_asset_map_xml(&am).map_err(|e| e.to_string())?, emit_pkl_xml(&pkl).map_err(|e| e.to_string())?, emit_cpl_xml(&cpl).map_err(|e| e.to_string())?, payloads))
}

fn handle_imf_package_validate(request_json: &str) -> Result<String, String> {
    let req: ImfValidateReq = parse_req(request_json, "IMF package validate")?;
    let alg_name = req.hash_algorithm.to_ascii_lowercase();
    let alg = match alg_name.as_str() {
        "sha1" => ImfHashAlgorithm::Sha1, "sha256" => ImfHashAlgorithm::Sha256,
        other => return Err(format!("unsupported hash_algorithm '{other}'")),
    };
    let (am_xml, pkl_xml, cpl_xml, mut payloads_opt) =
        if req.asset_map_xml.is_none() && req.pkl_xml.is_none() && req.cpl_xml.is_none() {
            let (am, pkl, cpl, p) = build_default_imf_xmls(alg)?;
            (am, pkl, cpl, Some(p))
        } else {
            let am = req.asset_map_xml.ok_or_else(|| "asset_map_xml is required when supplying custom XML".to_string())?;
            let pkl = req.pkl_xml.ok_or_else(|| "pkl_xml is required when supplying custom XML".to_string())?;
            let cpl = req.cpl_xml.ok_or_else(|| "cpl_xml is required when supplying custom XML".to_string())?;
            (am, pkl, cpl, None)
        };
    if req.tamper_test && let Some(ref mut map) = payloads_opt {
        for bytes in map.values_mut() { if let Some(first) = bytes.first_mut() { *first ^= 0xFF; } }
    }
    let am = parse_asset_map_xml(&am_xml).map_err(|e| e.to_string())?;
    let pkl = parse_pkl_xml(&pkl_xml).map_err(|e| e.to_string())?;
    let cpl = parse_cpl_xml(&cpl_xml).map_err(|e| e.to_string())?;
    let rep = validate_imf_package(&am, &pkl, &cpl, payloads_opt.as_ref());
    let error_count = rep.issues.iter().filter(|i| i.severity == ImfValidationSeverity::Error).count();
    let warning_count = rep.issues.iter().filter(|i| i.severity == ImfValidationSeverity::Warning).count();
    let issue_codes: Vec<String> = rep.issues.into_iter().map(|i| i.code).collect();
    Ok(json!({
        "ok": true,
        "data": {
            "valid": rep.valid, "error_count": error_count, "warning_count": warning_count,
            "asset_count": rep.asset_count, "segment_count": rep.segment_count,
            "hash_algorithm": alg_name, "issue_codes": issue_codes,
        }
    }).to_string())
}

fn invoke_m26_json_ffi(symbol: &str, req_json: *const c_char, handler: fn(&str) -> Result<String, String>) -> *mut c_char {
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
pub unsafe extern "C" fn capstudio_color_wheels_grade_json(req_json: *const c_char) -> *mut c_char {
    invoke_m26_json_ffi("capstudio_color_wheels_grade_json", req_json, handle_color_wheels_grade)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_telea_inpaint_json(req_json: *const c_char) -> *mut c_char {
    invoke_m26_json_ffi("capstudio_telea_inpaint_json", req_json, handle_telea_inpaint)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_audio_restore_json(req_json: *const c_char) -> *mut c_char {
    invoke_m26_json_ffi("capstudio_audio_restore_json", req_json, handle_audio_restore)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_tempo_map_eval_json(req_json: *const c_char) -> *mut c_char {
    invoke_m26_json_ffi("capstudio_tempo_map_eval_json", req_json, handle_tempo_map_eval)
}

/// # Safety
/// `req_json` must be a valid NUL-terminated UTF-8 C string or null; free result with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_imf_package_validate_json(req_json: *const c_char) -> *mut c_char {
    invoke_m26_json_ffi("capstudio_imf_package_validate_json", req_json, handle_imf_package_validate)
}
