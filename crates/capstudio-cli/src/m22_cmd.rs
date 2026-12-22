// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — M22 Headless Parity Probe & CMX 3600 EDL Subcommands
// Module:      crates/capstudio-cli/src/m22_cmd.rs
// Purpose:     Implements headless deterministic M22 subcommands:
//              `m22-probe`, `edl-export <out.edl>`, and `edl-verify <in.edl>`.
// =============================================================================

use std::f32::consts::TAU;
use std::fs;
use std::path::{Component, PathBuf};
use std::process::ExitCode;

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
use serde_json::{Value, json};

const PROBE_SCHEMA_VERSION: u32 = 1;

fn validate_flags(cmd: &str, args: &[String]) -> Result<(), String> {
    for arg in args {
        if arg != "--json" {
            return Err(format!("unknown {cmd} flag '{arg}'. expected: [--json]"));
        }
    }
    Ok(())
}

fn validate_edl_path(raw: &str, require_edl_ext: bool) -> Result<PathBuf, String> {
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
    if require_edl_ext {
        let is_edl = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("edl"))
            .unwrap_or(false);
        if !is_edl {
            return Err("path must end with .edl".to_string());
        }
    }
    Ok(path)
}

fn build_sample_edl() -> Cmx3600Edl {
    Cmx3600Edl {
        title: "CAPSTUDIO_M22_CLI".to_string(),
        drop_frame: false,
        timebase: Timebase::FPS_24,
        events: vec![
            EdlEvent {
                event_number: 1,
                reel: "A001".to_string(),
                track: "V".to_string(),
                transition: EdlTransition::Cut,
                src_in: "01:00:00:00".to_string(),
                src_out: "01:00:04:00".to_string(),
                rec_in: "01:00:00:00".to_string(),
                rec_out: "01:00:04:00".to_string(),
                clip_name: Some("SHOT_01".to_string()),
                asc_cdl: Some(EdlAscCdl {
                    slope: [1.1, 1.0, 0.95],
                    offset: [0.01, 0.0, -0.01],
                    power: [1.0, 1.02, 0.98],
                    saturation: Some(1.08),
                }),
                m2_speed: None,
            },
            EdlEvent {
                event_number: 2,
                reel: "B002".to_string(),
                track: "V".to_string(),
                transition: EdlTransition::Dissolve {
                    duration_frames: 12,
                },
                src_in: "01:00:10:00".to_string(),
                src_out: "01:00:16:00".to_string(),
                rec_in: "01:00:04:00".to_string(),
                rec_out: "01:00:10:00".to_string(),
                clip_name: Some("SHOT_02".to_string()),
                asc_cdl: None,
                m2_speed: Some(EdlM2Speed {
                    reel: "B002".to_string(),
                    fps: 48.0,
                    source_in_tc: "01:00:10:00".to_string(),
                }),
            },
        ],
    }
}

fn build_m22_probe() -> Result<Value, String> {
    // 1. M22.1 ASC CDL v1.2 + ACES RGC
    validate_asc_cdl_rgc_wgsl().map_err(|e| e.to_string())?;
    let mut rgba = vec![0_u8; 8 * 8 * 4];
    for (idx, px) in rgba.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        px[0] = ((idx * 17) % 256) as u8;
        px[1] = ((idx * 31) % 256) as u8;
        px[2] = ((idx * 47) % 256) as u8;
        px[3] = 255;
    }
    let cdl_cfg = AscCdlRgcConfig {
        cdl: AscCdlParams::default(),
        rgc: AcesRgcParams {
            enabled: true,
            direction: RgcDirection::Forward,
            ..AcesRgcParams::default()
        },
    };
    let (_, cdl_rep) = apply_asc_cdl_rgc_rgba8(&rgba, 8, 8, &cdl_cfg).map_err(|e| e.to_string())?;

    // 2. M22.2 8-DoF Planar Homography DLT + RANSAC
    let pts = [
        (0.0, 0.0),
        (100.0, 0.0),
        (100.0, 80.0),
        (0.0, 80.0),
        (50.0, 40.0),
        (25.0, 60.0),
    ];
    let mut corrs: Vec<PointCorrespondence> = pts
        .iter()
        .map(|&(x, y)| PointCorrespondence {
            src: Point2D { x, y },
            dst: Point2D {
                x: x * 1.15 + 12.0,
                y: y * 0.92 + 7.5,
            },
        })
        .collect();
    corrs.push(PointCorrespondence {
        src: Point2D { x: 10.0, y: 10.0 },
        dst: Point2D { x: 420.0, y: 390.0 },
    });
    corrs.push(PointCorrespondence {
        src: Point2D { x: 80.0, y: 20.0 },
        dst: Point2D { x: -180.0, y: 300.0 },
    });
    let hom_rep = estimate_planar_homography_ransac(&corrs, &PlanarHomographyConfig::default())
        .map_err(|e| e.to_string())?;

    // 3. M22.3 First-Order Ambisonics (AmbiX ACN/SN3D)
    let mono: Vec<f32> = (0..256_usize)
        .map(|i| 0.35 * (TAU * 440.0 * (i as f32) / 48_000.0).sin())
        .collect();
    let foa = encode_mono_to_foa_ambix(
        &mono,
        &FoaSourceConfig {
            azimuth_deg: 45.0,
            elevation_deg: 10.0,
            distance_m: 1.5,
            sample_rate: 48_000,
        },
    )
    .map_err(|e| e.to_string())?;
    let e_before = foa.total_energy();
    let rotated = rotate_foa_so3(
        &foa,
        &FoaRotationDeg {
            yaw_deg: 30.0,
            pitch_deg: -10.0,
            roll_deg: 5.0,
        },
    )
    .map_err(|e| e.to_string())?;
    let e_after = rotated.total_energy();
    let stereo = decode_foa_to_stereo_binaural(&rotated).map_err(|e| e.to_string())?;

    // 4. M22.4 Bilingual Script-to-Timeline Aligner (English + Hindi Devanagari)
    let tok = |w: &str, s: u64, e: u64| TranscriptToken {
        text: w.to_string(),
        start_ms: s,
        end_ms: e,
    };
    let lines = vec![
        ScriptLine {
            line_id: "l1".to_string(),
            text: "Hello welcome back".to_string(),
        },
        ScriptLine {
            line_id: "l2".to_string(),
            text: "नमस्ते आज हम शुरू करते हैं".to_string(),
        },
    ];
    let takes = vec![
        TakeTranscript {
            take_id: "take_a".to_string(),
            tokens: vec![
                tok("Hello", 200, 500),
                tok("welcome", 520, 820),
                tok("back", 850, 1_100),
            ],
        },
        TakeTranscript {
            take_id: "take_b".to_string(),
            tokens: vec![
                tok("नमस्ते", 300, 650),
                tok("आज", 680, 900),
                tok("हम", 920, 1_100),
                tok("शुरू", 1_120, 1_400),
                tok("करते", 1_420, 1_700),
                tok("हैं", 1_720, 1_900),
            ],
        },
    ];
    let align_plan =
        align_script_to_timeline(&lines, &takes, &ScriptAlignConfig::default()).map_err(|e| e.to_string())?;

    // 5. M22.5 CMX 3600 EDL + FCPXML 1.14 + HDR10+ ST 2094-40
    let edl = build_sample_edl();
    let edl_text = emit_cmx3600_edl(&edl).map_err(|e| e.to_string())?;
    let reparsed = parse_cmx3600_edl(&edl_text, Timebase::FPS_24).map_err(|e| e.to_string())?;
    let fcpxml = edl_to_fcpxml_114_metadata_note(&reparsed).map_err(|e| e.to_string())?;
    let hdr_meta = Hdr10PlusMetadata {
        target_display_max_luminance_nits: 1_000.0,
        max_rgb_nits: [900.0, 850.0, 800.0],
        percentile_values_nits: vec![10.0, 100.0, 500.0],
        knee_point_x: 1_024,
        knee_point_y: 1_536,
        bezier_curve_anchors: vec![512, 1_024, 2_048, 3_072],
    };
    let t35 = hdr_meta.to_t35_bytes().map_err(|e| e.to_string())?;
    let hdr_back = Hdr10PlusMetadata::from_t35_bytes(&t35).map_err(|e| e.to_string())?;

    Ok(json!({
        "schema_version": PROBE_SCHEMA_VERSION,
        "milestone": "M22",
        "asc_cdl_rgc": {
            "wgsl_validated": true,
            "compressed_pixels": cdl_rep.compressed_pixels,
            "max_channel_out": cdl_rep.max_channel_out,
        },
        "planar_homography": {
            "inlier_count": hom_rep.inlier_count,
            "total_points": corrs.len(),
            "mean_reprojection_error_px": hom_rep.mean_reprojection_error_px,
        },
        "ambisonics_foa": {
            "channels": FOA_CHANNEL_COUNT,
            "energy_delta": (e_after - e_before).abs(),
            "stereo_samples": stereo.left.len() + stereo.right.len(),
        },
        "script_to_timeline": {
            "segment_count": align_plan.segments.len(),
            "unmatched_count": align_plan.unmatched_line_ids.len(),
            "mean_coverage": align_plan.mean_coverage,
        },
        "edl_hdr10plus": {
            "event_count": reparsed.events.len(),
            "edl_roundtrip_ok": reparsed == edl,
            "fcpxml_114_valid": fcpxml.contains("version=\"1.14\"") && fcpxml.contains("</fcpxml>"),
            "t35_bytes_len": t35.len(),
            "t35_roundtrip_ok": hdr_back == hdr_meta,
        }
    }))
}

pub fn run_m22_probe(args: &[String]) -> ExitCode {
    if let Err(msg) = validate_flags("m22-probe", args) {
        eprintln!("m22-probe argument error: {msg}");
        return ExitCode::FAILURE;
    }
    match build_m22_probe() {
        Ok(val) => match serde_json::to_string_pretty(&val) {
            Ok(rendered) => {
                println!("{rendered}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("m22-probe serialization error: {e}");
                ExitCode::FAILURE
            }
        },
        Err(e) => {
            eprintln!("m22-probe failed: {e}");
            ExitCode::FAILURE
        }
    }
}

pub fn run_edl_export(raw_out: &str) -> Result<Value, String> {
    let out_path = validate_edl_path(raw_out, true)?;
    let edl = build_sample_edl();
    let edl_text = emit_cmx3600_edl(&edl).map_err(|e| e.to_string())?;
    let fcpxml = edl_to_fcpxml_114_metadata_note(&edl).map_err(|e| e.to_string())?;
    fs::write(&out_path, edl_text.as_bytes())
        .map_err(|e| format!("failed to write {}: {e}", out_path.display()))?;
    Ok(json!({
        "output_path": out_path.to_string_lossy(),
        "bytes_written": edl_text.len(),
        "title": edl.title,
        "event_count": edl.events.len(),
        "fcpxml_114_valid": fcpxml.contains("version=\"1.14\"") && fcpxml.contains("</fcpxml>"),
    }))
}

pub fn run_edl_verify(raw_in: &str) -> Result<Value, String> {
    let in_path = validate_edl_path(raw_in, false)?;
    let raw_text = fs::read_to_string(&in_path)
        .map_err(|e| format!("failed to read {}: {e}", in_path.display()))?;
    let parsed = parse_cmx3600_edl(&raw_text, Timebase::FPS_24).map_err(|e| e.to_string())?;
    let emitted = emit_cmx3600_edl(&parsed).map_err(|e| e.to_string())?;
    let reparsed = parse_cmx3600_edl(&emitted, Timebase::FPS_24).map_err(|e| e.to_string())?;
    let fcpxml = edl_to_fcpxml_114_metadata_note(&reparsed).map_err(|e| e.to_string())?;
    Ok(json!({
        "input_path": in_path.to_string_lossy(),
        "title": reparsed.title,
        "drop_frame": reparsed.drop_frame,
        "event_count": reparsed.events.len(),
        "edl_roundtrip_ok": reparsed == parsed,
        "fcpxml_114_valid": fcpxml.contains("version=\"1.14\"") && fcpxml.contains("</fcpxml>"),
    }))
}
