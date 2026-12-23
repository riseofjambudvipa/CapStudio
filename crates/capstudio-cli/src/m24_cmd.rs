// SPDX-License-Identifier: Apache-2.0

//! M24.7 — Headless CLI Parity Subcommands (`m24-probe`, `reconform-diff`, `bwf-inspect`).

use std::f64::consts::TAU;
use std::fs;
use std::path::{Component, PathBuf};
use std::process::ExitCode;

use capstudio_audio::phase_vocoder_stretch::{
    PhaseVocoderConfig, PhaseVocoderRequest, process_phase_vocoder_stretch,
};
use capstudio_interchange::bwf_ixml_meta::{
    BextV2Metadata, IxmlMetadata, IxmlTrack, emit_bwf_wav_bytes, parse_bwf_wav_bytes,
};
use capstudio_shaders::lens_distortion::{
    LensDistortionParams, apply_lens_distortion_rgba8, validate_lens_distortion_wgsl,
};
use capstudio_timeline::reconform_diff::{
    ReconformClip, ReconformConfig, ReconformDeltaKind, compute_reconform_diff,
};
use capstudio_vfx::guided_filter_matte::{GuidedMatteConfig, refine_matte_rgba8};
use serde_json::{Value, json};

const SCHEMA_VERSION: u32 = 1;

fn validate_safe_path(raw: &str) -> Result<PathBuf, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.contains('\0') {
        return Err("path must be non-empty and free of NUL bytes".to_string());
    }
    let path = PathBuf::from(trimmed);
    for comp in path.components() {
        if matches!(comp, Component::ParentDir) {
            return Err("path traversal ('..') is forbidden".to_string());
        }
    }
    Ok(path)
}

fn emit_output(json_mode: bool, payload: &Value, human_summary: &str) -> ExitCode {
    if json_mode {
        println!("{payload}");
    } else {
        println!("{human_summary}");
    }
    ExitCode::SUCCESS
}

/// Runs `capstudio-cli m24-probe [--json]` verifying all 5 M24 engines headlessly.
pub fn run_m24_probe(args: &[String]) -> ExitCode {
    let mut json_mode = false;
    for arg in args {
        if arg == "--json" {
            json_mode = true;
        } else {
            eprintln!("error: unknown m24-probe flag '{arg}'. expected: [--json]");
            return ExitCode::from(2);
        }
    }

    // M24.1 Lens Distortion WGSL + CPU
    if let Err(err) = validate_lens_distortion_wgsl() {
        eprintln!("error: M24.1 WGSL validation failed: {err}");
        return ExitCode::from(1);
    }
    let lens_rgba = vec![128u8; 32 * 32 * 4];
    let lens_params = LensDistortionParams {
        k1: -0.2,
        auto_crop_black_borders: true,
        ..LensDistortionParams::default()
    };
    let Ok((_, lens_rep)) = apply_lens_distortion_rgba8(&lens_rgba, 32, 32, &lens_params) else {
        eprintln!("error: M24.1 lens distortion execution failed");
        return ExitCode::from(1);
    };

    // M24.2 Guided Image Filter Matte Refiner
    let coarse = vec![0.5_f32; 32 * 32];
    let Ok(matte_res) =
        refine_matte_rgba8(&lens_rgba, &coarse, 32, 32, &GuidedMatteConfig::default())
    else {
        eprintln!("error: M24.2 guided matte refinement failed");
        return ExitCode::from(1);
    };

    // M24.3 Phase Vocoder Time-Stretch
    let sine: Vec<f32> = (0..4_096)
        .map(|i| ((TAU * 440.0 * i as f64 / 48_000.0).sin() * 0.5) as f32)
        .collect();
    let Ok(pvoc_rep) = process_phase_vocoder_stretch(&PhaseVocoderRequest {
        samples: sine,
        sample_rate: 48_000,
        config: PhaseVocoderConfig {
            stretch_ratio: 1.5,
            ..PhaseVocoderConfig::default()
        },
    }) else {
        eprintln!("error: M24.3 phase vocoder execution failed");
        return ExitCode::from(1);
    };

    // M24.4 Myers Reconform Diff
    let old = vec![ReconformClip {
        clip_id: "c1".into(), source_id: "A001".into(), track: "V1".into(),
        src_in: 0, src_out: 100, timeline_in: 0, timeline_out: 100, speed_ratio: 1.0,
    }];
    let new = vec![ReconformClip {
        clip_id: "c1".into(), source_id: "A001".into(), track: "V1".into(),
        src_in: 0, src_out: 120, timeline_in: 0, timeline_out: 120, speed_ratio: 1.0,
    }];
    let Ok(diff_rep) = compute_reconform_diff(&old, &new, &ReconformConfig::default()) else {
        eprintln!("error: M24.4 reconform diff failed");
        return ExitCode::from(1);
    };

    // M24.5 BWF bext v2 + iXML roundtrip
    let bext = BextV2Metadata {
        description: "M24 Probe".into(),
        time_reference: 4_800_000_000,
        loudness_value: -2300,
        ..BextV2Metadata::default()
    };
    let ixml = IxmlMetadata {
        project: "CapStudio".into(),
        scene: "1A".into(),
        take: "1".into(),
        timecode_rate: "24000/1001".into(),
        timecode_flag: "NDF".into(),
        tracks: vec![IxmlTrack {
            channel_index: 1, interleave_index: 1, name: "Boom".into(), function: "Boom".into(),
        }],
        ..IxmlMetadata::default()
    };
    let Ok(wav) = emit_bwf_wav_bytes(Some(&bext), Some(&ixml), 48_000, 1, &[0, 0, 0, 0]) else {
        eprintln!("error: M24.5 BWF emit failed");
        return ExitCode::from(1);
    };
    let Ok(bwf_rep) = parse_bwf_wav_bytes(&wav) else {
        eprintln!("error: M24.5 BWF parse failed");
        return ExitCode::from(1);
    };

    let payload = json!({
        "schema_version": SCHEMA_VERSION,
        "ok": true,
        "m24_1_lens_distortion": {
            "wgsl_validated": true,
            "effective_zoom": lens_rep.effective_zoom,
            "out_of_bounds_pixels": lens_rep.out_of_bounds_pixels,
        },
        "m24_2_guided_matte": {
            "mean_alpha_after": matte_res.metrics.mean_alpha_after,
            "radius": matte_res.metrics.radius,
        },
        "m24_3_phase_vocoder": {
            "input_len": pvoc_rep.input_len,
            "output_len": pvoc_rep.output_len,
            "peak_clamped": pvoc_rep.peak_clamped,
        },
        "m24_4_reconform_diff": {
            "myers_distance": diff_rep.myers_distance,
            "net_frame_delta": diff_rep.net_frame_delta,
            "frame_conservation_ok": diff_rep.frame_conservation_ok,
        },
        "m24_5_bwf_ixml": {
            "bext_version": bwf_rep.bext.as_ref().map_or(0, |b| b.version),
            "scene": bwf_rep.ixml.as_ref().map_or("", |x| x.scene.as_str()),
            "chunk_count": bwf_rep.chunk_ids.len(),
        },
    });
    emit_output(
        json_mode,
        &payload,
        "M24 Probe PASS: lens_distortion + guided_matte + phase_vocoder + reconform_diff + bwf_ixml OK",
    )
}

/// Runs `capstudio-cli reconform-diff [--json]` (or `--old <file> --new <file>`).
pub fn run_reconform_diff(args: &[String]) -> ExitCode {
    let mut json_mode = false;
    let mut old_path: Option<PathBuf> = None;
    let mut new_path: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json_mode = true,
            "--old" if i + 1 < args.len() => {
                match validate_safe_path(&args[i + 1]) {
                    Ok(p) => old_path = Some(p),
                    Err(e) => { eprintln!("error: {e}"); return ExitCode::from(2); }
                }
                i += 1;
            }
            "--new" if i + 1 < args.len() => {
                match validate_safe_path(&args[i + 1]) {
                    Ok(p) => new_path = Some(p),
                    Err(e) => { eprintln!("error: {e}"); return ExitCode::from(2); }
                }
                i += 1;
            }
            other => {
                eprintln!("error: unknown reconform-diff flag '{other}'");
                return ExitCode::from(2);
            }
        }
        i += 1;
    }

    let (old_clips, new_clips) = match (old_path, new_path) {
        (Some(op), Some(np)) => {
            let Ok(o_txt) = fs::read_to_string(&op) else {
                eprintln!("error: unable to read old timeline JSON");
                return ExitCode::from(1);
            };
            let Ok(n_txt) = fs::read_to_string(&np) else {
                eprintln!("error: unable to read new timeline JSON");
                return ExitCode::from(1);
            };
            let (Ok(o), Ok(n)) = (
                serde_json::from_str::<Vec<ReconformClip>>(&o_txt),
                serde_json::from_str::<Vec<ReconformClip>>(&n_txt),
            ) else {
                eprintln!("error: invalid ReconformClip JSON array");
                return ExitCode::from(2);
            };
            (o, n)
        }
        (None, None) => (
            vec![ReconformClip {
                clip_id: "c1".into(), source_id: "A001".into(), track: "V1".into(),
                src_in: 0, src_out: 100, timeline_in: 0, timeline_out: 100, speed_ratio: 1.0,
            }],
            vec![ReconformClip {
                clip_id: "c1".into(), source_id: "A001".into(), track: "V1".into(),
                src_in: 0, src_out: 124, timeline_in: 0, timeline_out: 124, speed_ratio: 1.0,
            }],
        ),
        _ => {
            eprintln!("error: provide both --old and --new, or neither for built-in demo");
            return ExitCode::from(2);
        }
    };

    let rep = match compute_reconform_diff(&old_clips, &new_clips, &ReconformConfig::default()) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: reconform diff failed: {e}");
            return ExitCode::from(1);
        }
    };
    let changed = rep
        .events
        .iter()
        .filter(|e| e.kind != ReconformDeltaKind::Unchanged)
        .count();
    let payload = json!({
        "schema_version": SCHEMA_VERSION,
        "ok": true,
        "myers_distance": rep.myers_distance,
        "old_duration": rep.old_duration,
        "new_duration": rep.new_duration,
        "net_frame_delta": rep.net_frame_delta,
        "frame_conservation_ok": rep.frame_conservation_ok,
        "changed_events": changed,
        "events": rep.events,
    });
    emit_output(
        json_mode,
        &payload,
        &format!(
            "Reconform Diff: D={}, old={}, new={}, delta={}, conserved={}",
            rep.myers_distance,
            rep.old_duration,
            rep.new_duration,
            rep.net_frame_delta,
            rep.frame_conservation_ok
        ),
    )
}

/// Runs `capstudio-cli bwf-inspect [<wav_path>] [--json]`.
pub fn run_bwf_inspect(args: &[String]) -> ExitCode {
    let mut json_mode = false;
    let mut wav_path: Option<PathBuf> = None;
    for arg in args {
        if arg == "--json" {
            json_mode = true;
        } else if arg.starts_with('-') {
            eprintln!("error: unknown bwf-inspect flag '{arg}'");
            return ExitCode::from(2);
        } else {
            match validate_safe_path(arg) {
                Ok(p) => wav_path = Some(p),
                Err(e) => { eprintln!("error: {e}"); return ExitCode::from(2); }
            }
        }
    }

    let bytes = if let Some(path) = wav_path {
        match fs::read(&path) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("error: failed to read WAV: {e}");
                return ExitCode::from(1);
            }
        }
    } else {
        let bext = BextV2Metadata {
            description: "Synthetic BWF Demo".into(),
            time_reference: 172_800_000,
            loudness_value: -2300,
            ..BextV2Metadata::default()
        };
        let ixml = IxmlMetadata {
            project: "CapStudio Demo".into(),
            scene: "10A".into(),
            take: "2".into(),
            timecode_rate: "24000/1001".into(),
            timecode_flag: "NDF".into(),
            ..IxmlMetadata::default()
        };
        match emit_bwf_wav_bytes(Some(&bext), Some(&ixml), 48_000, 1, &[0, 0, 0, 0]) {
            Ok(b) => b,
            Err(e) => { eprintln!("error: synthetic BWF emit failed: {e}"); return ExitCode::from(1); }
        }
    };

    let parsed = match parse_bwf_wav_bytes(&bytes) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("error: BWF parse failed: {e}");
            return ExitCode::from(1);
        }
    };
    let payload = json!({
        "schema_version": SCHEMA_VERSION,
        "ok": true,
        "total_bytes": parsed.total_bytes,
        "chunk_ids": parsed.chunk_ids,
        "bext": parsed.bext,
        "ixml": parsed.ixml,
    });
    emit_output(
        json_mode,
        &payload,
        &format!(
            "BWF Inspect: {} bytes, chunks={:?}, bext={}, ixml={}",
            parsed.total_bytes,
            parsed.chunk_ids,
            parsed.bext.is_some(),
            parsed.ixml.is_some()
        ),
    )
}
