// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — M23 Headless Parity Probe, LUT Verify & Caption Audit CLI
// Module:      crates/capstudio-cli/src/m23_cmd.rs
// Purpose:     Implements headless deterministic M23 subcommands:
//              `m23-probe`, `lut-verify`, and `caption-audit`.
// =============================================================================

use std::f64::consts::TAU;
use std::fs;
use std::path::{Component, PathBuf};
use std::process::ExitCode;

use capstudio_audio::dynamic_eq_isolate::{
    DialogueIsolateConfig, DynamicEqBandConfig, DynamicEqIsolateRequest, SplitDeEsserConfig,
    process_dynamic_eq_isolate,
};
use capstudio_audio::multicam_sync::{
    MulticamSyncConfig, MulticamSyncRequest, sync_multicam_audio,
};
use capstudio_interchange::caption_compliance::{
    BIDI_FSI, BIDI_PDI, CaptionComplianceRequest, CaptionCue, CaptionStandard,
    isolate_arabic_bidi, segment_grapheme_clusters, validate_and_fix_captions,
    wrap_lines_grapheme_safe,
};
use capstudio_shaders::lut_cube_cie::{
    CIE_HIST_DIM, CubeLutKind, LutCubeCieRequest, run_lut_cube_cie,
    validate_lut_tetrahedral_cie_wgsl,
};
use capstudio_vfx::gyro_stabilize::{
    GyroSample, GyroSmootherKind, GyroStabilizeConfig, run_gyro_stabilize,
};
use serde_json::{Value, json};

const PROBE_SCHEMA_VERSION: u32 = 1;
const SAMPLE_RATE: u32 = 48_000;

const DEFAULT_CUBE_3D: &str = "\
TITLE \"CapStudio M23 Identity 3D\"
LUT_3D_SIZE 3
DOMAIN_MIN 0.0 0.0 0.0
DOMAIN_MAX 1.0 1.0 1.0
0.0 0.0 0.0
0.5 0.0 0.0
1.0 0.0 0.0
0.0 0.5 0.0
0.5 0.5 0.0
1.0 0.5 0.0
0.0 1.0 0.0
0.5 1.0 0.0
1.0 1.0 0.0
0.0 0.0 0.5
0.5 0.0 0.5
1.0 0.0 0.5
0.0 0.5 0.5
0.5 0.5 0.5
1.0 0.5 0.5
0.0 1.0 0.5
0.5 1.0 0.5
1.0 1.0 0.5
0.0 0.0 1.0
0.5 0.0 1.0
1.0 0.0 1.0
0.0 0.5 1.0
0.5 0.5 1.0
1.0 0.5 1.0
0.0 1.0 1.0
0.5 1.0 1.0
1.0 1.0 1.0
";

fn validate_flags(cmd: &str, args: &[String]) -> Result<(), String> {
    for arg in args {
        if arg != "--json" {
            return Err(format!("unknown {cmd} flag '{arg}'. expected: [--json]"));
        }
    }
    Ok(())
}

fn validate_cube_path(raw: &str) -> Result<PathBuf, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("path must not be empty".to_string());
    }
    if trimmed.contains('\0') {
        return Err("path must not contain NUL bytes".to_string());
    }
    let path = PathBuf::from(trimmed);
    for comp in path.components() {
        if matches!(comp, Component::ParentDir) {
            return Err("path traversal ('..') is forbidden".to_string());
        }
    }
    Ok(path)
}

fn parse_caption_standard(raw: &str) -> Result<CaptionStandard, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "cea608" | "cea-608" => Ok(CaptionStandard::Cea608),
        "cea708" | "cea-708" => Ok(CaptionStandard::Cea708),
        "ebu_tt_d" | "ebu-tt-d" | "ebuttd" => Ok(CaptionStandard::EbuTtD),
        "netflix_timed_text" | "netflix-timed-text" | "netflix" => {
            Ok(CaptionStandard::NetflixTimedText)
        }
        other => Err(format!(
            "unknown caption standard '{other}'. expected: cea608 | cea708 | ebu_tt_d | netflix_timed_text"
        )),
    }
}

fn standard_label(std: CaptionStandard) -> &'static str {
    match std {
        CaptionStandard::Cea608 => "cea608",
        CaptionStandard::Cea708 => "cea708",
        CaptionStandard::EbuTtD => "ebu_tt_d",
        CaptionStandard::NetflixTimedText => "netflix_timed_text",
    }
}

fn print_json(label: &str, res: Result<Value, String>) -> ExitCode {
    match res {
        Ok(val) => match serde_json::to_string_pretty(&val) {
            Ok(rendered) => {
                println!("{rendered}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("{label} serialization error: {e}");
                ExitCode::FAILURE
            }
        },
        Err(e) => {
            eprintln!("{label} failed: {e}");
            ExitCode::FAILURE
        }
    }
}

fn synthesize_multicam_pair(len: usize, delay_samples: f64) -> (Vec<f32>, Vec<f32>) {
    let mut reference = vec![0.0_f32; len];
    let mut target = vec![0.0_f32; len];
    let sig = |t: f64| -> f64 {
        let env = if (200.0..=(len as f64 - 200.0)).contains(&t) {
            1.0
        } else {
            0.0
        };
        let mut s = 0.0_f64;
        for h in 0..18_u32 {
            let freq = 350.0 + h as f64 * 230.0;
            let phase = h as f64 * 1.17;
            s += (TAU * freq * t / SAMPLE_RATE as f64 + phase).sin();
        }
        // Broadband deterministic transient spikes for sharp GCC-PHAT peak.
        let lcg = ((t.floor() as i64).wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1)) as u64;
        let pseudo = ((lcg >> 33) as f64 / (1_u64 << 31) as f64) * 2.0 - 1.0;
        env * (0.04 * s + 0.35 * pseudo)
    };
    for i in 0..len {
        let t = i as f64;
        reference[i] = sig(t) as f32;
        let td = t - delay_samples;
        if td >= 0.0 {
            let i0 = td.floor() as usize;
            let frac = td - i0 as f64;
            let y0 = sig(i0 as f64);
            let y1 = sig((i0 + 1) as f64);
            target[i] = (y0 * (1.0 - frac) + y1 * frac) as f32;
        }
    }
    (reference, target)
}

fn default_lut_samples() -> Vec<[f32; 3]> {
    vec![
        [0.0, 0.0, 0.0],
        [0.25, 0.5, 0.75],
        [0.5, 0.5, 0.5],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [1.0, 1.0, 1.0],
        [1.2, -0.1, 0.05],
    ]
}

fn run_lut_verify_inner(cube_text: &str, source: &str, path_label: Option<&str>) -> Result<Value, String> {
    validate_lut_tetrahedral_cie_wgsl().map_err(|e| e.to_string())?;
    let req = LutCubeCieRequest {
        cube_text: cube_text.to_string(),
        samples: default_lut_samples(),
        input_is_srgb: false,
    };
    let rep = run_lut_cube_cie(&req).map_err(|e| e.to_string())?;
    let kind_str = match rep.kind {
        CubeLutKind::Lut1D => "lut1d",
        CubeLutKind::Lut3D => "lut3d",
    };
    Ok(json!({
        "status": "ok",
        "source": source,
        "file_path": path_label,
        "title": rep.title,
        "kind": kind_str,
        "size": rep.size,
        "wgsl_validated": true,
        "histogram_dim": CIE_HIST_DIM,
        "total_samples": rep.histogram.total_samples,
        "rec709_violations": rep.histogram.rec709_violations,
        "display_p3_violations": rep.histogram.display_p3_violations,
        "rec2020_violations": rep.histogram.rec2020_violations,
    }))
}

fn build_sample_captions() -> Vec<CaptionCue> {
    vec![
        CaptionCue {
            index: 1,
            start_ms: 0.0,
            end_ms: 400.0,
            text: "Short cue needing Netflix minimum duration fix".to_string(),
        },
        CaptionCue {
            index: 2,
            start_ms: 1_500.0,
            end_ms: 3_500.0,
            text: "क्षत्रिय ज्ञान और प्रतीक्षा ज़रूरी है".to_string(),
        },
        CaptionCue {
            index: 3,
            start_ms: 3_750.0,
            end_ms: 5_800.0,
            text: "مرحبا CapStudio 2026".to_string(),
        },
    ]
}

fn run_caption_audit_inner(standard: CaptionStandard) -> Result<Value, String> {
    let cues = build_sample_captions();
    let devanagari_sample = "क्षत्रिय ज्ञान और प्रतीक्षा ज़रूरी है";
    let clusters = segment_grapheme_clusters(devanagari_sample);
    let wrapped = wrap_lines_grapheme_safe(devanagari_sample, 16);
    let virama_intact = clusters.iter().any(|c| c.contains('\u{094D}') && c.chars().count() >= 3)
        && wrapped.iter().all(|l| !l.starts_with('\u{094D}') && !l.ends_with('\u{094D}'));

    let isolated = isolate_arabic_bidi("مرحبا CapStudio 2026");
    let bidi_ok = isolated.contains(BIDI_FSI) && isolated.contains(BIDI_PDI);

    let req = CaptionComplianceRequest {
        standard,
        fps: 24.0,
        cues,
        shot_changes_ms: vec![1_600.0],
        cps_latin_override: None,
        cps_cjk_indic_override: None,
        auto_fix: true,
    };
    let report = validate_and_fix_captions(&req).map_err(|e| e.to_string())?;
    let fixed_arabic_ok = report
        .fixed_cues
        .iter()
        .find(|c| c.index == 3)
        .map(|c| c.text.contains(BIDI_FSI) && c.text.contains(BIDI_PDI))
        .unwrap_or(false);

    Ok(json!({
        "status": "ok",
        "standard": standard_label(report.standard),
        "compliant": report.compliant,
        "total_cues": report.total_cues,
        "error_count": report.error_count,
        "warning_count": report.warning_count,
        "info_count": report.info_count,
        "fixed_cue_count": report.fixed_cues.len(),
        "devanagari_cluster_count": clusters.len(),
        "devanagari_virama_intact": virama_intact,
        "arabic_bidi_isolated": bidi_ok && fixed_arabic_ok,
        "summary": report.summary,
    }))
}

fn build_m23_probe() -> Result<Value, String> {
    // 1. M23.1 Multicam GCC-PHAT sync
    let (ref_pcm, tgt_pcm) = synthesize_multicam_pair(4_096, 24.25);
    let sync_rep = sync_multicam_audio(&MulticamSyncRequest {
        reference: ref_pcm,
        target: tgt_pcm,
        config: MulticamSyncConfig {
            sample_rate: SAMPLE_RATE,
            ..MulticamSyncConfig::default()
        },
    })
    .map_err(|e| e.to_string())?;

    // 2. M23.2 .cube tetrahedral LUT + CIE + WGSL validation
    let lut_val = run_lut_verify_inner(DEFAULT_CUBE_3D, "inline", None)?;

    // 3. M23.3 Gyro quaternion stabilize + auto-zoom
    let gyro_samples: Vec<GyroSample> = (0..40_usize)
        .map(|i| {
            let t = i as f64 / 30.0;
            GyroSample {
                wx: 0.04 + 0.35 * (TAU * 5.0 * t).sin(),
                wy: 0.15 * (TAU * 3.5 * t).cos(),
                wz: 0.08 * (TAU * 4.0 * t).sin(),
                dt_sec: 1.0 / 30.0,
            }
        })
        .collect();
    let gyro_cfg = GyroStabilizeConfig {
        smoother: GyroSmootherKind::SavitzkyGolay2,
        ..GyroStabilizeConfig::default()
    };
    let gyro_rep = run_gyro_stabilize(&gyro_samples, &gyro_cfg).map_err(|e| e.to_string())?;

    // 4. M23.4 Dynamic EQ + Split-Band De-Esser + STFT Dialogue Isolate
    let audio_len = 4_096_usize;
    let noisy_speech: Vec<f32> = (0..audio_len)
        .map(|i| {
            let t = i as f64 / SAMPLE_RATE as f64;
            let noise = 0.025 * (TAU * 220.0 * t).sin();
            let speech = if (1_024..3_072).contains(&i) {
                0.35 * (TAU * 1_000.0 * t).sin() + 0.30 * (TAU * 6_500.0 * t).sin()
            } else {
                0.0
            };
            (noise + speech) as f32
        })
        .collect();
    let dyn_rep = process_dynamic_eq_isolate(&DynamicEqIsolateRequest {
        samples: noisy_speech,
        sample_rate: SAMPLE_RATE,
        eq_bands: vec![DynamicEqBandConfig::default()],
        deesser: SplitDeEsserConfig::default(),
        isolate: DialogueIsolateConfig::default(),
    })
    .map_err(|e| e.to_string())?;

    // 5. M23.5 Broadcast caption compliance
    let cap_val = run_caption_audit_inner(CaptionStandard::NetflixTimedText)?;

    Ok(json!({
        "schema_version": PROBE_SCHEMA_VERSION,
        "milestone": "M23",
        "status": "ok",
        "multicam_sync": {
            "accepted": sync_rep.accepted,
            "status": sync_rep.status.as_str(),
            "offset_samples": sync_rep.offset_samples,
            "offset_ms": sync_rep.offset_ms,
            "drift_ppm": sync_rep.drift_ppm,
            "psr": sync_rep.psr,
            "window_count": sync_rep.window_count,
            "inlier_count": sync_rep.inlier_count,
        },
        "lut_cube_cie": lut_val,
        "gyro_stabilize": {
            "frame_count": gyro_rep.frames.len(),
            "auto_zoom": gyro_rep.auto_zoom,
            "max_zoom": gyro_cfg.max_zoom,
            "clamped_to_max_zoom": gyro_rep.clamped_to_max_zoom,
            "scanline_count": gyro_cfg.scanline_count,
        },
        "dynamic_eq_isolate": {
            "eq_max_reduction_db": dyn_rep.eq_max_reduction_db,
            "deesser_max_reduction_db": dyn_rep.deesser_max_reduction_db,
            "effective_spectral_floor_beta": dyn_rep.effective_spectral_floor_beta,
            "stft_frames_processed": dyn_rep.stft_frames_processed,
            "peak_abs": dyn_rep.peak_abs,
        },
        "caption_compliance": cap_val,
    }))
}

/// Runs the `m23-probe [--json]` subcommand.
pub fn run_m23_probe(args: &[String]) -> ExitCode {
    if let Err(msg) = validate_flags("m23-probe", args) {
        eprintln!("m23-probe argument error: {msg}");
        return ExitCode::FAILURE;
    }
    print_json("m23-probe", build_m23_probe())
}

/// Runs the `lut-verify [--json] [--file <path>]` subcommand.
pub fn run_lut_verify(args: &[String]) -> ExitCode {
    let mut file_path: Option<&str> = None;
    let mut i = 0_usize;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => i += 1,
            "--file" => match args.get(i + 1) {
                Some(p) => {
                    file_path = Some(p.as_str());
                    i += 2;
                }
                None => {
                    eprintln!("lut-verify --file requires a path argument");
                    return ExitCode::FAILURE;
                }
            },
            other => {
                eprintln!("unknown lut-verify flag '{other}'. expected: [--json] [--file <path>]");
                return ExitCode::FAILURE;
            }
        }
    }
    let res = match file_path {
        Some(raw) => validate_cube_path(raw).and_then(|p| {
            let text = fs::read_to_string(&p)
                .map_err(|e| format!("failed to read {}: {e}", p.display()))?;
            run_lut_verify_inner(&text, "file", Some(&p.to_string_lossy()))
        }),
        None => run_lut_verify_inner(DEFAULT_CUBE_3D, "inline", None),
    };
    print_json("lut-verify", res)
}

/// Runs the `caption-audit [--json] [--standard <std>]` subcommand.
pub fn run_caption_audit(args: &[String]) -> ExitCode {
    let mut standard = CaptionStandard::NetflixTimedText;
    let mut i = 0_usize;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => i += 1,
            "--standard" => match args.get(i + 1) {
                Some(raw) => match parse_caption_standard(raw) {
                    Ok(s) => {
                        standard = s;
                        i += 2;
                    }
                    Err(msg) => {
                        eprintln!("caption-audit argument error: {msg}");
                        return ExitCode::FAILURE;
                    }
                },
                None => {
                    eprintln!("caption-audit --standard requires a standard name");
                    return ExitCode::FAILURE;
                }
            },
            other => {
                eprintln!(
                    "unknown caption-audit flag '{other}'. expected: [--json] [--standard <cea608|cea708|ebu_tt_d|netflix_timed_text>]"
                );
                return ExitCode::FAILURE;
            }
        }
    }
    print_json("caption-audit", run_caption_audit_inner(standard))
}
