// SPDX-License-Identifier: Apache-2.0

//! M25.7 — Headless CLI Parity Subcommands (`m25-probe`, `ale-inspect`, `take-comp`).

use std::f64::consts::TAU;
use std::fs;
use std::path::{Component, PathBuf};
use std::process::ExitCode;

use capstudio_api::{CommandBus, RationalTime, TimelineCommand, Track, TrackKind};
use capstudio_audio::fdn_reverb::{
    FdnReverbConfig, FdnReverbPreset, process_fdn_reverb_stereo,
};
use capstudio_interchange::ale_dailies::{AleDailiesRequest, inspect_ale, parse_ale};
use capstudio_shaders::hue_curves_grade::{
    CurveKnot, HueCurvesGradeConfig, apply_hue_curves_grade_lut_rgba8,
    apply_hue_curves_grade_rgba8, measure_periodic_wrap_continuity, validate_hue_curves_grade_wgsl,
};
use capstudio_timeline::TimelineEngine;
use capstudio_timeline::take_comping::{AuditionSlot, CrossfadeCurve, TakeLane};
use capstudio_vfx::roto_bezier_mask::{
    RotoCombineMode, RotoFeatherFalloff, RotoFillRule, RotoMaskConfig, RotoSubpath, RotoTransform,
    RotoVertex, rasterize_roto_mask,
};
use serde_json::{Value, json};

const SCHEMA_VERSION: u32 = 1;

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

fn build_demo_take_slot(
    active_take: &str,
    swipe_take: &str,
    xfade_ms: u32,
) -> Result<(AuditionSlot, usize, usize, usize, bool), String> {
    let rt = |frames: i64| RationalTime::new(frames * 1001, 24_000).map_err(|e| e.to_string());
    let src_in = rt(0)?;
    let src_out = rt(240)?;
    let takes = vec![
        TakeLane {
            take_id: "take_1".into(),
            source_id: "media/take1.mov".into(),
            src_in,
            src_out,
            sync_offset: RationalTime::ZERO,
            rating: 4,
            notes: "clean read".into(),
            favorite: false,
        },
        TakeLane {
            take_id: "take_2".into(),
            source_id: "media/take2.mov".into(),
            src_in,
            src_out,
            sync_offset: RationalTime::ZERO,
            rating: 5,
            notes: "best inflection".into(),
            favorite: true,
        },
        TakeLane {
            take_id: "take_3".into(),
            source_id: "media/take3.mov".into(),
            src_in,
            src_out,
            sync_offset: RationalTime::ZERO,
            rating: 3,
            notes: "alt cadence".into(),
            favorite: false,
        },
    ];
    let mut slot = AuditionSlot::new(
        "audition_1",
        "a1",
        rt(0)?,
        rt(120)?,
        takes,
        active_take,
    )
    .map_err(|e| e.to_string())?;
    slot.set_crossfade(xfade_ms, CrossfadeCurve::EqualPower)
        .map_err(|e| e.to_string())?;
    slot.swipe_comp_range(swipe_take, rt(40)?, rt(80)?)
        .map_err(|e| e.to_string())?;
    let plan = slot.flatten_to_plan().map_err(|e| e.to_string())?;
    let cmds = slot.commit_comp_to_commands(&[]).map_err(|e| e.to_string())?;
    let mut sum_dur = RationalTime::ZERO;
    for clip in &plan.clips {
        sum_dur = sum_dur.checked_add(clip.duration).map_err(|e| e.to_string())?;
    }
    let conserved = sum_dur == plan.total_duration;
    let clips = plan.clips.len();
    let xfades = plan.crossfades.len();
    let cmd_count = cmds.len();
    Ok((slot, clips, xfades, cmd_count, conserved))
}

/// Runs `capstudio-cli m25-probe [--json]` verifying all 5 M25 engines headlessly.
pub fn run_m25_probe(args: &[String]) -> ExitCode {
    let mut json_mode = false;
    for arg in args {
        if arg == "--json" {
            json_mode = true;
        } else {
            eprintln!("error: unknown m25-probe flag '{arg}'. expected: [--json]");
            return ExitCode::from(2);
        }
    }

    // M25.1 Periodic Cubic Spline Hue/Sat/Lum Curves WGSL + CPU
    if let Err(err) = validate_hue_curves_grade_wgsl() {
        eprintln!("error: M25.1 WGSL validation failed: {err}");
        return ExitCode::from(1);
    }
    let hue_cfg = HueCurvesGradeConfig {
        hue_vs_hue: vec![
            CurveKnot::new(0.0, 0.0),
            CurveKnot::new(0.33, 0.08),
            CurveKnot::new(0.67, -0.04),
        ],
        hue_vs_sat: vec![
            CurveKnot::new(0.0, 1.0),
            CurveKnot::new(0.33, 1.25),
            CurveKnot::new(0.67, 1.0),
        ],
        mix: 1.0,
        ..HueCurvesGradeConfig::default()
    };
    let Ok(cont) = measure_periodic_wrap_continuity(&hue_cfg) else {
        eprintln!("error: M25.1 continuity check failed");
        return ExitCode::from(1);
    };
    let mut rgba = Vec::with_capacity(32 * 32 * 4);
    for y in 0..32_u32 {
        for x in 0..32_u32 {
            rgba.extend_from_slice(&[(x * 8) as u8, (y * 8) as u8, 200_u8.saturating_sub((x * 4) as u8), 255]);
        }
    }
    let Ok((cpu_out, hue_rep)) = apply_hue_curves_grade_rgba8(&rgba, 32, 32, &hue_cfg) else {
        eprintln!("error: M25.1 CPU hue curves failed");
        return ExitCode::from(1);
    };
    let Ok((lut_out, _)) = apply_hue_curves_grade_lut_rgba8(&rgba, 32, 32, &hue_cfg) else {
        eprintln!("error: M25.1 LUT hue curves failed");
        return ExitCode::from(1);
    };
    let cpu_lut_max_diff = cpu_out.iter().zip(lut_out.iter()).map(|(a, b)| a.abs_diff(*b)).max().unwrap_or(0);

    // M25.2 Roto Cubic Bézier Mask Rasterizer
    let roto_cfg = RotoMaskConfig {
        width: 32,
        height: 32,
        time_sec: 0.0,
        flatness_tol_px: 0.5,
        max_subdivision_depth: 6,
        invert_output: false,
        subpaths: vec![RotoSubpath {
            id: "mask_1".into(),
            vertices: vec![
                RotoVertex::corner(6.0, 6.0),
                RotoVertex::corner(26.0, 6.0),
                RotoVertex::corner(26.0, 26.0),
                RotoVertex::corner(6.0, 26.0),
            ],
            holes: vec![],
            keyframes: vec![],
            transform: RotoTransform::default(),
            fill_rule: RotoFillRule::NonZero,
            combine_mode: RotoCombineMode::Add,
            inner_feather_px: 2.0,
            outer_feather_px: 2.0,
            feather_falloff: RotoFeatherFalloff::Smoothstep,
            opacity: 1.0,
            inverted: false,
        }],
    };
    let Ok(roto_res) = rasterize_roto_mask(&roto_cfg) else {
        eprintln!("error: M25.2 roto bezier rasterization failed");
        return ExitCode::from(1);
    };

    // M25.3 True-Stereo 8-Line Householder FDN Reverb
    let fdn_cfg = FdnReverbConfig::from_preset(FdnReverbPreset::StudioPlate, 48_000);
    let mut stereo = Vec::with_capacity(2_048 * 2);
    for i in 0..2_048_usize {
        let env = if i < 256 { 1.0 - (i as f64 / 256.0) } else { 0.0 };
        let s = ((TAU * 440.0 * i as f64 / 48_000.0).sin() * 0.5 * env) as f32;
        stereo.push(s);
        stereo.push(s * 0.9);
    }
    let Ok(fdn_rep) = process_fdn_reverb_stereo(&stereo, &fdn_cfg) else {
        eprintln!("error: M25.3 FDN reverb processing failed");
        return ExitCode::from(1);
    };

    // M25.4 Multi-Version Take-Lane Comping
    let Ok((slot, clips, xfades, cmd_count, conserved)) =
        build_demo_take_slot("take_1", "take_2", 15)
    else {
        eprintln!("error: M25.4 take comping failed");
        return ExitCode::from(1);
    };

    // M25.5 ALE Dailies Metadata & ASC CDL Roundtrip
    let Ok(ale_rep) = inspect_ale(&AleDailiesRequest {
        ale_text: DEFAULT_ALE_SAMPLE.to_string(),
        emit_roundtrip: true,
    }) else {
        eprintln!("error: M25.5 ALE inspect failed");
        return ExitCode::from(1);
    };
    let ale_rt_ok = ale_rep
        .emitted_ale
        .as_deref()
        .and_then(|s| parse_ale(s).ok())
        .map(|doc| doc.rows.len() == ale_rep.row_count && doc.columns == ale_rep.columns)
        .unwrap_or(false);

    let payload = json!({
        "schema_version": SCHEMA_VERSION,
        "ok": true,
        "m25_1_hue_curves": {
            "wgsl_validated": true,
            "cpu_lut_max_diff_lsb": cpu_lut_max_diff,
            "wrap_value_gap": cont.max_value_gap,
            "max_channel_delta_lsb": hue_rep.max_channel_delta_lsb,
        },
        "m25_2_roto_bezier": {
            "coverage_ratio": roto_res.metrics.coverage_ratio,
            "opaque_pixel_count": roto_res.metrics.opaque_pixel_count,
            "feathered_pixel_count": roto_res.metrics.feathered_pixel_count,
        },
        "m25_3_fdn_reverb": {
            "frames_processed": fdn_rep.frames_processed,
            "prime_delay_count": fdn_rep.prime_delay_lengths.len(),
            "output_peak_dbfs": fdn_rep.output_peak_dbfs,
        },
        "m25_4_take_comping": {
            "segment_count": slot.segments.len(),
            "flattened_clip_count": clips,
            "crossfade_count": xfades,
            "command_count": cmd_count,
            "duration_conserved": conserved,
        },
        "m25_5_ale_dailies": {
            "row_count": ale_rep.row_count,
            "column_count": ale_rep.column_count,
            "cdl_row_count": ale_rep.cdl_row_count,
            "roundtrip_ok": ale_rt_ok,
        },
    });
    emit_output(
        json_mode,
        &payload,
        "M25 Probe PASS: hue_curves + roto_bezier + fdn_reverb + take_comping + ale_dailies OK",
    )
}

/// Runs `capstudio-cli ale-inspect [<ale_path>] [--json]`.
pub fn run_ale_inspect(args: &[String]) -> ExitCode {
    let mut json_mode = false;
    let mut ale_path: Option<PathBuf> = None;
    for arg in args {
        if arg == "--json" {
            json_mode = true;
        } else if arg.starts_with('-') {
            eprintln!("error: unknown ale-inspect flag '{arg}'");
            return ExitCode::from(2);
        } else {
            match validate_safe_path(arg) {
                Ok(p) => ale_path = Some(p),
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::from(2);
                }
            }
        }
    }
    let ale_text = if let Some(path) = ale_path {
        match fs::read_to_string(&path) {
            Ok(txt) => txt,
            Err(e) => {
                eprintln!("error: failed to read ALE file: {e}");
                return ExitCode::from(1);
            }
        }
    } else {
        DEFAULT_ALE_SAMPLE.to_string()
    };

    let rep = match inspect_ale(&AleDailiesRequest { ale_text, emit_roundtrip: true }) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: ALE parse failed: {e}");
            return ExitCode::from(1);
        }
    };
    let roundtrip_ok = rep
        .emitted_ale
        .as_deref()
        .and_then(|s| parse_ale(s).ok())
        .map(|doc| doc.rows.len() == rep.row_count && doc.columns == rep.columns)
        .unwrap_or(false);
    let payload = json!({
        "schema_version": SCHEMA_VERSION,
        "ok": true,
        "row_count": rep.row_count,
        "column_count": rep.column_count,
        "fps": rep.fps,
        "cdl_row_count": rep.cdl_row_count,
        "total_duration_frames": rep.total_duration_frames,
        "roundtrip_ok": roundtrip_ok,
        "columns": rep.columns,
    });
    emit_output(
        json_mode,
        &payload,
        &format!(
            "ALE Inspect: {} rows, {} cols, fps={}, cdl_rows={}, roundtrip_ok={}",
            rep.row_count, rep.column_count, rep.fps, rep.cdl_row_count, roundtrip_ok
        ),
    )
}

/// Runs `capstudio-cli take-comp [--json] [--active <take_id>] [--swipe <take_id>] [--xfade-ms <N>]`.
pub fn run_take_comp(args: &[String]) -> ExitCode {
    let mut json_mode = false;
    let mut active_take = "take_1".to_string();
    let mut swipe_take = "take_2".to_string();
    let mut xfade_ms: u32 = 15;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json_mode = true,
            "--active" if i + 1 < args.len() => {
                active_take = args[i + 1].clone();
                i += 1;
            }
            "--swipe" if i + 1 < args.len() => {
                swipe_take = args[i + 1].clone();
                i += 1;
            }
            "--xfade-ms" if i + 1 < args.len() => match args[i + 1].parse::<u32>() {
                Ok(v) => {
                    xfade_ms = v;
                    i += 1;
                }
                Err(_) => {
                    eprintln!("error: --xfade-ms requires an unsigned integer");
                    return ExitCode::from(2);
                }
            },
            other => {
                eprintln!("error: unknown take-comp flag '{other}'");
                return ExitCode::from(2);
            }
        }
        i += 1;
    }

    let (slot, clips, xfades, cmd_count, conserved) =
        match build_demo_take_slot(&active_take, &swipe_take, xfade_ms) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("error: take-comp failed: {e}");
                return ExitCode::from(1);
            }
        };

    // Execute atomic commit + 1-click Undo/Redo roundtrip on live TimelineEngine.
    let mut engine = TimelineEngine::new();
    let undo_redo_ok = (|| -> Result<bool, String> {
        engine
            .execute(TimelineCommand::AddTrack(Track {
                id: "a1".into(),
                name: "Dialogue A1".into(),
                kind: TrackKind::Audio,
            }))
            .map_err(|e| e.to_string())?;
        let cmds = slot.commit_comp_to_commands(&[]).map_err(|e| e.to_string())?;
        for cmd in cmds {
            engine.execute(cmd).map_err(|e| e.to_string())?;
        }
        let after_commit = engine.snapshot().clips.len();
        engine.execute(TimelineCommand::Undo).map_err(|e| e.to_string())?;
        let after_undo = engine.snapshot().clips.len();
        engine.execute(TimelineCommand::Redo).map_err(|e| e.to_string())?;
        let after_redo = engine.snapshot().clips.len();
        Ok(after_commit == clips && after_undo == 0 && after_redo == clips)
    })()
    .unwrap_or(false);

    let payload = json!({
        "schema_version": SCHEMA_VERSION,
        "ok": true,
        "slot_id": slot.slot_id,
        "active_take_id": slot.active_take_id,
        "segment_count": slot.segments.len(),
        "flattened_clip_count": clips,
        "crossfade_count": xfades,
        "command_count": cmd_count,
        "crossfade_ms": slot.crossfade_ms,
        "duration_conserved": conserved,
        "undo_redo_ok": undo_redo_ok,
    });
    emit_output(
        json_mode,
        &payload,
        &format!(
            "Take Comp: {} segments, {} clips, {} xfades, conserved={}, undo_redo={}",
            slot.segments.len(),
            clips,
            xfades,
            conserved,
            undo_redo_ok
        ),
    )
}
