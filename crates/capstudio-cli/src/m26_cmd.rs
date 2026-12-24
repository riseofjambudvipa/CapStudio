// SPDX-License-Identifier: Apache-2.0

//! M26.7 — Headless CLI Parity Subcommands (`color-wheels`, `telea-inpaint`,
//! `audio-restore`, `tempo-map`, `imf-validate`).

use std::collections::BTreeMap;
use std::f64::consts::TAU;
use std::fs;
use std::path::{Component, PathBuf};
use std::process::ExitCode;

use capstudio_api::RationalTime;
use capstudio_audio::audio_restoration::{AudioRestorationConfig, DehumConfig, restore_audio_f32};
use capstudio_interchange::imf_package::{
    ImfAssetEntry, ImfAssetMap, ImfCompositionPlaylist, ImfEditRate, ImfHashAlgorithm,
    ImfPackingList, ImfPklAsset, ImfResource, ImfSegment, ImfSequence, ImfSequenceKind,
    validate_imf_package,
};
use capstudio_interchange::imf_xml::{
    base64_encode, emit_asset_map_xml, emit_cpl_xml, emit_pkl_xml, parse_asset_map_xml,
    parse_cpl_xml, parse_pkl_xml, sha256_digest,
};
use capstudio_shaders::color_wheels_grade::{
    AdaptationMethod, ColorWheelsConfig, apply_color_wheels_rgba8, validate_color_wheels_wgsl,
};
use capstudio_timeline::tempo_map::{
    GridDivision, SnapMode, TempoCurve, TempoMap, TempoNode, TimeSignature,
};
use capstudio_timeline::tempo_map_ops::snap_time_to_grid;
use capstudio_vfx::telea_inpaint::{TeleaInpaintConfig, inpaint_telea_rgba8};
use serde_json::{Value, json};

const SCHEMA_VERSION: u32 = 1;

fn validate_safe_path(raw: &str) -> Result<PathBuf, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.contains('\0') {
        return Err("path must be non-empty and free of NUL bytes".to_string());
    }
    let path = PathBuf::from(trimmed);
    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err("path traversal ('..') is forbidden".to_string());
    }
    Ok(path)
}

fn emit_output(json_mode: bool, payload: &Value, human_summary: &str) -> ExitCode {
    if json_mode { println!("{payload}"); } else { println!("{human_summary}"); }
    ExitCode::SUCCESS
}

/// Runs `capstudio-cli color-wheels [--json] [--kelvin K] [--tint T] [--method bradford|cat16] [--contrast C] [--saturation S] [--mix M]`.
pub fn run_color_wheels(args: &[String]) -> ExitCode {
    let (mut json_mode, mut cfg, mut i) = (false, ColorWheelsConfig::default(), 0);
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json_mode = true,
            "--kelvin" if i + 1 < args.len() => match args[i + 1].parse::<f64>() {
                Ok(v) => { cfg.white_balance.kelvin = v; i += 1; }
                Err(_) => { eprintln!("error: --kelvin requires a number"); return ExitCode::from(2); }
            },
            "--tint" if i + 1 < args.len() => match args[i + 1].parse::<f64>() {
                Ok(v) => { cfg.white_balance.tint_duv = v; i += 1; }
                Err(_) => { eprintln!("error: --tint requires a number"); return ExitCode::from(2); }
            },
            "--method" if i + 1 < args.len() => {
                match args[i + 1].to_ascii_lowercase().as_str() {
                    "bradford" => cfg.white_balance.method = AdaptationMethod::Bradford,
                    "cat16" => cfg.white_balance.method = AdaptationMethod::Cat16,
                    other => { eprintln!("error: unknown --method '{other}'"); return ExitCode::from(2); }
                }
                i += 1;
            }
            "--contrast" if i + 1 < args.len() => match args[i + 1].parse::<f32>() {
                Ok(v) => { cfg.contrast = v; i += 1; }
                Err(_) => { eprintln!("error: --contrast requires a number"); return ExitCode::from(2); }
            },
            "--saturation" if i + 1 < args.len() => match args[i + 1].parse::<f32>() {
                Ok(v) => { cfg.saturation = v; i += 1; }
                Err(_) => { eprintln!("error: --saturation requires a number"); return ExitCode::from(2); }
            },
            "--mix" if i + 1 < args.len() => match args[i + 1].parse::<f32>() {
                Ok(v) => { cfg.mix = v; i += 1; }
                Err(_) => { eprintln!("error: --mix requires a number"); return ExitCode::from(2); }
            },
            other => { eprintln!("error: unknown color-wheels flag '{other}'"); return ExitCode::from(2); }
        }
        i += 1;
    }
    if let Err(err) = validate_color_wheels_wgsl() {
        eprintln!("error: color_wheels_grade.wgsl validation failed: {err}");
        return ExitCode::from(1);
    }
    let mut rgba = Vec::with_capacity(32 * 32 * 4);
    for y in 0..32_u32 {
        for x in 0..32_u32 {
            rgba.extend_from_slice(&[(x * 8) as u8, (y * 8) as u8, 220_u8.saturating_sub((x * 5) as u8), 255]);
        }
    }
    let Ok((_, report)) = apply_color_wheels_rgba8(&rgba, 32, 32, &cfg) else {
        eprintln!("error: color-wheels failed validation or execution");
        return ExitCode::from(1);
    };
    let wb_method = match cfg.white_balance.method {
        AdaptationMethod::Bradford => "bradford",
        AdaptationMethod::Cat16 => "cat16",
    };
    let payload = json!({
        "schema_version": SCHEMA_VERSION, "ok": true, "wgsl_validated": true,
        "method": wb_method, "kelvin": cfg.white_balance.kelvin,
        "is_identity": report.is_identity, "pixel_count": report.pixel_count,
        "max_channel_delta_lsb": report.max_channel_delta_lsb, "mean_abs_delta_lsb": report.mean_abs_delta_lsb,
    });
    emit_output(json_mode, &payload, &format!("Color Wheels OK: method={wb_method}, K={}, delta={} LSB", cfg.white_balance.kelvin, report.max_channel_delta_lsb))
}

/// Runs `capstudio-cli telea-inpaint [--json] [--radius R] [--dilate D] [--threshold T]`.
pub fn run_telea_inpaint(args: &[String]) -> ExitCode {
    let (mut json_mode, mut cfg, mut i) = (false, TeleaInpaintConfig::default(), 0);
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json_mode = true,
            "--radius" if i + 1 < args.len() => match args[i + 1].parse::<u32>() {
                Ok(v) => { cfg.epsilon_radius = v; i += 1; }
                Err(_) => { eprintln!("error: --radius requires u32"); return ExitCode::from(2); }
            },
            "--dilate" if i + 1 < args.len() => match args[i + 1].parse::<u32>() {
                Ok(v) => { cfg.mask_dilate_px = v; i += 1; }
                Err(_) => { eprintln!("error: --dilate requires u32"); return ExitCode::from(2); }
            },
            "--threshold" if i + 1 < args.len() => match args[i + 1].parse::<f32>() {
                Ok(v) => { cfg.mask_threshold = v; i += 1; }
                Err(_) => { eprintln!("error: --threshold requires f32"); return ExitCode::from(2); }
            },
            other => { eprintln!("error: unknown telea-inpaint flag '{other}'"); return ExitCode::from(2); }
        }
        i += 1;
    }
    let (w, h) = (32_u32, 32_u32);
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    let mut mask = vec![0.0_f32; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let v = (x * 6 + y * 2).min(255) as u8;
            rgba.extend_from_slice(&[v, v, v, 255]);
            if (14..18).contains(&x) && (14..18).contains(&y) { mask[(y * w + x) as usize] = 1.0; }
        }
    }
    let res = match inpaint_telea_rgba8(&rgba, w, h, &mask, &cfg) {
        Ok(r) => r,
        Err(err) => { eprintln!("error: telea-inpaint failed: {err}"); return ExitCode::from(1); }
    };
    let unmasked_exact = (0..(w * h) as usize).all(|idx| {
        mask[idx] > cfg.mask_threshold || cfg.mask_dilate_px > 0 || res.rgba[idx * 4..idx * 4 + 4] == rgba[idx * 4..idx * 4 + 4]
    });
    let payload = json!({
        "schema_version": SCHEMA_VERSION, "ok": true, "width": res.width, "height": res.height,
        "masked_pixels": res.metrics.masked_pixels, "dilated_masked_pixels": res.metrics.dilated_masked_pixels,
        "inpainted_pixels": res.metrics.inpainted_pixels, "max_distance_t": res.metrics.max_distance_t,
        "unmasked_bit_exact": unmasked_exact,
    });
    emit_output(json_mode, &payload, &format!("Telea Inpaint OK: inpainted={} px, exact={unmasked_exact}", res.metrics.inpainted_pixels))
}

/// Runs `capstudio-cli audio-restore [--json] [--hum-hz F] [--harmonics N] [--sr HZ]`.
pub fn run_audio_restore(args: &[String]) -> ExitCode {
    let (mut json_mode, mut sr, mut i) = (false, 48_000_u32, 0);
    let mut cfg = AudioRestorationConfig {
        dehum: DehumConfig { enabled: true, fundamental_hz: 50.0, harmonics: 4, q: 12.0 },
        ..AudioRestorationConfig::default()
    };
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json_mode = true,
            "--hum-hz" if i + 1 < args.len() => match args[i + 1].parse::<f64>() {
                Ok(v) => { cfg.dehum.fundamental_hz = v; i += 1; }
                Err(_) => { eprintln!("error: --hum-hz requires f64"); return ExitCode::from(2); }
            },
            "--harmonics" if i + 1 < args.len() => match args[i + 1].parse::<usize>() {
                Ok(v) => { cfg.dehum.harmonics = v; i += 1; }
                Err(_) => { eprintln!("error: --harmonics requires usize"); return ExitCode::from(2); }
            },
            "--sr" if i + 1 < args.len() => match args[i + 1].parse::<u32>() {
                Ok(v) => { sr = v; i += 1; }
                Err(_) => { eprintln!("error: --sr requires u32"); return ExitCode::from(2); }
            },
            other => { eprintln!("error: unknown audio-restore flag '{other}'"); return ExitCode::from(2); }
        }
        i += 1;
    }
    let samples: Vec<f32> = (0..2_048_usize).map(|n| {
        let t = n as f64 / f64::from(sr);
        let s = (0.25 * (TAU * 440.0 * t).sin() + 0.2 * (TAU * cfg.dehum.fundamental_hz * t).sin()) as f32;
        if n == 900 { 0.95 } else { s }
    }).collect();
    let res = match restore_audio_f32(&samples, 1, sr, &cfg) {
        Ok(r) => r,
        Err(err) => { eprintln!("error: audio-restore failed: {err}"); return ExitCode::from(1); }
    };
    let all_finite = res.samples.iter().all(|s| s.is_finite());
    let payload = json!({
        "schema_version": SCHEMA_VERSION, "ok": true, "sample_rate_hz": res.report.sample_rate_hz,
        "frames": res.report.frames, "notches_applied": res.report.notches_applied,
        "clicks_detected": res.report.clicks_detected, "clicks_repaired_samples": res.report.clicks_repaired_samples,
        "peak_out_abs": res.report.peak_out_abs, "all_finite": all_finite,
    });
    emit_output(json_mode, &payload, &format!("Audio Restore OK: sr={sr}, notches={}, finite={all_finite}", res.report.notches_applied))
}

/// Runs `capstudio-cli tempo-map [--json] [--bpm F] [--curve step|linear|exp] [--division bar|beat|quarter|eighth|sixteenth]`.
pub fn run_tempo_map(args: &[String]) -> ExitCode {
    let (mut json_mode, mut bpm, mut curve, mut division, mut i) = (false, 120.0_f64, TempoCurve::Step, GridDivision::Beat, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json_mode = true,
            "--bpm" if i + 1 < args.len() => match args[i + 1].parse::<f64>() {
                Ok(v) if v.is_finite() && (10.0..=999.0).contains(&v) => { bpm = v; i += 1; }
                _ => { eprintln!("error: --bpm requires finite number in [10, 999]"); return ExitCode::from(2); }
            },
            "--curve" if i + 1 < args.len() => {
                curve = match args[i + 1].to_ascii_lowercase().as_str() {
                    "step" => TempoCurve::Step, "linear" => TempoCurve::Linear, "exp" | "exponential" => TempoCurve::Exponential,
                    other => { eprintln!("error: unknown --curve '{other}'"); return ExitCode::from(2); }
                };
                i += 1;
            }
            "--division" if i + 1 < args.len() => {
                division = match args[i + 1].to_ascii_lowercase().as_str() {
                    "bar" => GridDivision::Bar, "beat" => GridDivision::Beat, "quarter" => GridDivision::Quarter,
                    "eighth" => GridDivision::Eighth, "sixteenth" => GridDivision::Sixteenth,
                    other => { eprintln!("error: unknown --division '{other}'"); return ExitCode::from(2); }
                };
                i += 1;
            }
            other => { eprintln!("error: unknown tempo-map flag '{other}'"); return ExitCode::from(2); }
        }
        i += 1;
    }
    let (Ok(end_t), Ok(probe_t)) = (RationalTime::new(10, 1), RationalTime::new(12_345, 1_000)) else {
        return ExitCode::from(1);
    };
    let bpm_micro = (bpm * 1_000_000.0).round() as u64;
    let map = TempoMap {
        nodes: vec![
            TempoNode { time: RationalTime::ZERO, bpm_micro, curve },
            TempoNode { time: end_t, bpm_micro: (bpm_micro + 20_000_000).min(999_000_000), curve: TempoCurve::Step },
        ],
        time_signatures: vec![TimeSignature { bar: 1, numerator: 4, denominator: 4 }],
    };
    let (Ok(ticks), Ok(snapped)) = (map.time_to_ticks(probe_t), snap_time_to_grid(&map, probe_t, division, SnapMode::Nearest)) else {
        eprintln!("error: tempo-map calculation failed"); return ExitCode::from(1);
    };
    let Ok(pos) = map.ticks_to_musical_pos(ticks) else { return ExitCode::from(1); };
    let payload = json!({
        "schema_version": SCHEMA_VERSION, "ok": true, "bpm": bpm, "ticks": ticks,
        "musical_pos": { "bar": pos.bar, "beat": pos.beat, "tick": pos.tick },
        "snapped_seconds": snapped.to_display_seconds(),
    });
    emit_output(json_mode, &payload, &format!("Tempo Map OK: bpm={bpm}, ticks={ticks}, pos={}:{}:{}", pos.bar, pos.beat, pos.tick))
}

type DemoImfBundle = (String, String, String, BTreeMap<String, Vec<u8>>);

fn build_demo_imf_xml() -> Result<DemoImfBundle, String> {
    let media = b"CAPSTUDIO_DEMO_MXF_ESSENCE".to_vec();
    let (aid, pid) = ("urn:uuid:00000000-0000-4000-8000-000000000001".to_string(), "urn:uuid:00000000-0000-4000-8000-000000000002".to_string());
    let am = ImfAssetMap {
        id: "urn:uuid:00000000-0000-4000-8000-000000000010".into(), creator: "CapStudio CLI".into(), volume_count: 1,
        issue_date: "2026-01-01T00:00:00Z".into(), issuer: "CapStudio".into(),
        assets: vec![
            ImfAssetEntry { id: pid.clone(), packing_list: true, path: "PKL.xml".into(), offset: 0, length: None },
            ImfAssetEntry { id: aid.clone(), packing_list: false, path: "video.mxf".into(), offset: 0, length: Some(media.len() as u64) },
        ],
    };
    let pkl = ImfPackingList {
        id: pid, annotation: None, issue_date: "2026-01-01T00:00:00Z".into(), issuer: "CapStudio".into(), creator: "CapStudio CLI".into(),
        assets: vec![ImfPklAsset {
            id: aid.clone(), annotation: None, hash_algorithm: ImfHashAlgorithm::Sha256,
            hash_base64: base64_encode(&sha256_digest(&media)), size: media.len() as u64, mime_type: "application/mxf".into(), original_file_name: Some("video.mxf".into()),
        }],
    };
    let cpl = ImfCompositionPlaylist {
        id: "urn:uuid:00000000-0000-4000-8000-000000000003".into(), annotation: None, issue_date: "2026-01-01T00:00:00Z".into(),
        issuer: "CapStudio".into(), creator: "CapStudio CLI".into(), content_title: "Demo".into(), edit_rate: ImfEditRate { num: 24, den: 1 },
        segments: vec![ImfSegment { id: "urn:uuid:00000000-0000-4000-8000-000000000020".into(), sequences: vec![ImfSequence {
            id: "urn:uuid:00000000-0000-4000-8000-000000000021".into(), track_id: "urn:uuid:00000000-0000-4000-8000-000000000022".into(),
            kind: ImfSequenceKind::MainImage, markers: vec![],
            resources: vec![ImfResource {
                id: "urn:uuid:00000000-0000-4000-8000-000000000023".into(), track_file_id: Some(aid.clone()), edit_rate: ImfEditRate { num: 24, den: 1 },
                intrinsic_duration: 48, entry_point: 0, source_duration: 48, repeat_count: 1, source_encoding: None,
            }],
        }] }],
    };
    let mut payloads = BTreeMap::new();
    payloads.insert(aid, media);
    Ok((emit_asset_map_xml(&am).map_err(|e| e.to_string())?, emit_pkl_xml(&pkl).map_err(|e| e.to_string())?, emit_cpl_xml(&cpl).map_err(|e| e.to_string())?, payloads))
}

/// Runs `capstudio-cli imf-validate [--json] [--assetmap P --pkl P --cpl P]`.
pub fn run_imf_validate(args: &[String]) -> ExitCode {
    let (mut json_mode, mut am_p, mut pkl_p, mut cpl_p, mut i) = (false, None, None, None, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json_mode = true,
            "--assetmap" if i + 1 < args.len() => match validate_safe_path(&args[i + 1]) { Ok(p) => { am_p = Some(p); i += 1; } Err(e) => { eprintln!("error: {e}"); return ExitCode::from(2); } },
            "--pkl" if i + 1 < args.len() => match validate_safe_path(&args[i + 1]) { Ok(p) => { pkl_p = Some(p); i += 1; } Err(e) => { eprintln!("error: {e}"); return ExitCode::from(2); } },
            "--cpl" if i + 1 < args.len() => match validate_safe_path(&args[i + 1]) { Ok(p) => { cpl_p = Some(p); i += 1; } Err(e) => { eprintln!("error: {e}"); return ExitCode::from(2); } },
            other => { eprintln!("error: unknown imf-validate flag '{other}'"); return ExitCode::from(2); }
        }
        i += 1;
    }
    let (am_xml, pkl_xml, cpl_xml, payloads) = match (am_p, pkl_p, cpl_p) {
        (Some(ap), Some(pp), Some(cp)) => match (fs::read_to_string(ap), fs::read_to_string(pp), fs::read_to_string(cp)) {
            (Ok(a), Ok(p), Ok(c)) => (a, p, c, None),
            _ => { eprintln!("error: failed to read IMF XML document(s)"); return ExitCode::from(1); }
        },
        (None, None, None) => match build_demo_imf_xml() { Ok(v) => (v.0, v.1, v.2, Some(v.3)), Err(e) => { eprintln!("error: {e}"); return ExitCode::from(1); } },
        _ => { eprintln!("error: provide all three of --assetmap, --pkl, --cpl or none"); return ExitCode::from(2); }
    };
    let (Ok(am), Ok(pkl), Ok(cpl)) = (parse_asset_map_xml(&am_xml), parse_pkl_xml(&pkl_xml), parse_cpl_xml(&cpl_xml)) else {
        eprintln!("error: IMF XML parse/security validation failed"); return ExitCode::from(1);
    };
    let rep = validate_imf_package(&am, &pkl, &cpl, payloads.as_ref());
    let payload = json!({
        "schema_version": SCHEMA_VERSION, "ok": rep.valid, "valid": rep.valid,
        "asset_count": rep.asset_count, "pkl_asset_count": rep.pkl_asset_count,
        "segment_count": rep.segment_count, "issue_count": rep.issues.len(),
        "total_duration_num": rep.total_duration_num, "total_duration_den": rep.total_duration_den,
    });
    if !rep.valid {
        if json_mode { println!("{payload}"); } else { eprintln!("error: IMF package invalid ({} issues)", rep.issues.len()); }
        return ExitCode::from(1);
    }
    emit_output(json_mode, &payload, &format!("IMF Validate OK: valid=true, assets={}, segments={}", rep.asset_count, rep.segment_count))
}
