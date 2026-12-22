// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — M19 & M20 Headless Parity Probe Subcommands
// Module:      crates/capstudio-cli/src/m20_cmd.rs
// Purpose:     Implements `m19-probe` and `m20-probe` executing real Rust
//              M19/M20 engines and emitting deterministic JSON telemetry.
// =============================================================================

use std::process::ExitCode;

use capstudio_api::{Clip, RationalTime, Track, TrackKind};
use capstudio_audio::{
    BinauralPanConfig, MultibandDynamicsConfig, analyze_stereo_field,
    apply_binaural_pan_mono_to_stereo, process_multiband_dynamics_mono,
};
use capstudio_render::{
    AssistOverlayMode, CacheSegmentSpec, FocusPeakingConfig, ParallaxCamera25D, ParallaxLayerSpec,
    ZebraConfig, composite_parallax_25d_rgba8, plan_smart_render_cache,
    render_assist_overlay_rgba8, validate_parallax_25d_wgsl,
};
use capstudio_shaders::camera_idt_lut::{
    CameraLogProfile, apply_camera_idt_lut_rgba8, validate_camera_idt_lut_wgsl,
};
use capstudio_shaders::{
    CubeLut3D, FilmEmulationUniforms, apply_film_emulation_rgba8, validate_film_emulation_wgsl,
};
use capstudio_timeline::{ChildCompoundRef, CompoundClipDef, CompoundRegistry};
use capstudio_vfx::{SceneCutConfig, SceneCutKind, detect_scene_cuts_luma_rgba8};
use serde_json::{Value, json};

const PROBE_SCHEMA_VERSION: u32 = 1;
const FRAME_DIM: u32 = 16;

fn validate_probe_flags(cmd: &str, args: &[String]) -> Result<(), String> {
    for arg in args {
        if arg != "--json" {
            return Err(format!("unknown {cmd} flag '{arg}'. expected: [--json]"));
        }
    }
    Ok(())
}

fn emit_json(cmd: &str, res: Result<Value, String>) -> ExitCode {
    match res {
        Ok(val) => match serde_json::to_string_pretty(&val) {
            Ok(rendered) => {
                println!("{rendered}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("{cmd} serialization error: {e}");
                ExitCode::FAILURE
            }
        },
        Err(e) => {
            eprintln!("{cmd} failed: {e}");
            ExitCode::FAILURE
        }
    }
}

fn build_gradient_rgba8(w: u32, h: u32) -> Vec<u8> {
    let mut buf = Vec::with_capacity((w * h * 4) as usize);
    let max_x = w.saturating_sub(1).max(1) as f32;
    let max_y = h.saturating_sub(1).max(1) as f32;
    for y in 0..h {
        for x in 0..w {
            let r = ((x as f32 / max_x) * 255.0).round() as u8;
            let g = ((y as f32 / max_y) * 255.0).round() as u8;
            let b = 255u8.saturating_sub((r / 2).saturating_add(g / 2));
            buf.extend_from_slice(&[r, g, b, 255]);
        }
    }
    buf
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

fn build_sine_mono(sr: u32, freq_hz: f32, amp: f32, frames: usize) -> Vec<f32> {
    let tau = std::f32::consts::TAU;
    (0..frames)
        .map(|i| amp * (tau * freq_hz * (i as f32) / (sr as f32)).sin())
        .collect()
}

/// Runs the deterministic M19 headless parity probe and emits JSON to stdout.
pub fn run_m19_probe(args: &[String]) -> ExitCode {
    if let Err(msg) = validate_probe_flags("m19-probe", args) {
        eprintln!("m19-probe argument error: {msg}");
        return ExitCode::FAILURE;
    }
    emit_json("m19-probe", execute_m19_probe())
}

fn execute_m19_probe() -> Result<Value, String> {
    let frame = build_gradient_rgba8(FRAME_DIM, FRAME_DIM);

    // 1. Film Emulation (capstudio-shaders)
    validate_film_emulation_wgsl().map_err(|e| format!("film WGSL error: {e}"))?;
    let film_uniforms = FilmEmulationUniforms::default();
    let film_out = apply_film_emulation_rgba8(FRAME_DIM, FRAME_DIM, &frame, &film_uniforms)
        .map_err(|e| format!("film emulation error: {e}"))?;
    let film_checksum = format!("{:016x}", fnv1a_64(&film_out));

    // 2. Assist Overlay (capstudio-render)
    let zebra = ZebraConfig::default();
    let peaking = FocusPeakingConfig::default();
    let (overlay_out, overlay_stats) = render_assist_overlay_rgba8(
        FRAME_DIM,
        FRAME_DIM,
        &frame,
        AssistOverlayMode::FalseColor,
        &zebra,
        &peaking,
    )
    .map_err(|e| format!("assist overlay error: {e}"))?;

    // 3. Smart Cache Plan (capstudio-render)
    let existing = vec![
        CacheSegmentSpec {
            segment_id: "seg-a".into(),
            start_frame: 0,
            end_frame: 60,
            content_fingerprint: "fp-a-v1".into(),
            estimated_bytes: 1_000,
            priority: 10,
        },
        CacheSegmentSpec {
            segment_id: "seg-stale".into(),
            start_frame: 60,
            end_frame: 120,
            content_fingerprint: "fp-stale-v1".into(),
            estimated_bytes: 1_000,
            priority: 1,
        },
    ];
    let desired = vec![
        existing[0].clone(),
        CacheSegmentSpec {
            segment_id: "seg-b".into(),
            start_frame: 60,
            end_frame: 120,
            content_fingerprint: "fp-b-v2".into(),
            estimated_bytes: 1_500,
            priority: 5,
        },
    ];
    let cache_plan = plan_smart_render_cache(&existing, &desired, 3_000)
        .map_err(|e| format!("smart cache plan error: {e}"))?;

    // 4. Multiband Dynamics (capstudio-audio)
    let dyn_cfg = MultibandDynamicsConfig::default();
    let mono = build_sine_mono(dyn_cfg.sample_rate, 440.0, 0.5, 4_800);
    let (_dyn_out, dyn_report) = process_multiband_dynamics_mono(&mono, &dyn_cfg)
        .map_err(|e| format!("multiband dynamics error: {e}"))?;

    Ok(json!({
        "schema_version": PROBE_SCHEMA_VERSION,
        "milestone": "M19",
        "all_passed": true,
        "film_emulation": {
            "wgsl_validated": true,
            "output_bytes": film_out.len(),
            "checksum": film_checksum,
        },
        "assist_overlay": {
            "mode": "false_color",
            "output_bytes": overlay_out.len(),
            "mean_ire": overlay_stats.mean_ire,
            "clipped_high_pct": overlay_stats.clipped_high_pct,
            "crushed_low_pct": overlay_stats.crushed_low_pct,
            "focus_edge_pct": overlay_stats.focus_edge_pct,
        },
        "smart_cache_plan": {
            "cache_hits": cache_plan.cache_hits,
            "dirty_segments": cache_plan.dirty_segments,
            "evicted_segments": cache_plan.evicted_segments,
            "projected_bytes": cache_plan.projected_bytes,
            "hit_ratio": cache_plan.hit_ratio,
        },
        "multiband_dynamics": {
            "sample_rate": dyn_report.sample_rate,
            "frames": dyn_report.frames,
            "max_gain_reduction_db": dyn_report.max_gain_reduction_db,
            "peak_out_dbfs": dyn_report.peak_out_dbfs,
        },
    }))
}

/// Runs the deterministic M20 headless parity probe and emits JSON to stdout.
pub fn run_m20_probe(args: &[String]) -> ExitCode {
    if let Err(msg) = validate_probe_flags("m20-probe", args) {
        eprintln!("m20-probe argument error: {msg}");
        return ExitCode::FAILURE;
    }
    emit_json("m20-probe", execute_m20_probe())
}

fn execute_m20_probe() -> Result<Value, String> {
    // 1. Camera IDT + Tetrahedral LUT (capstudio-shaders)
    validate_camera_idt_lut_wgsl().map_err(|e| format!("camera IDT WGSL error: {e}"))?;
    let mut idt_pixels = build_gradient_rgba8(FRAME_DIM, FRAME_DIM);
    let identity_lut = CubeLut3D::identity(5).map_err(|e| format!("identity LUT error: {e}"))?;
    apply_camera_idt_lut_rgba8(
        &mut idt_pixels,
        CameraLogProfile::SonySLog3,
        None,
        Some(&identity_lut),
        0.0,
        1.0,
    )
    .map_err(|e| format!("camera IDT apply error: {e}"))?;
    let idt_checksum = format!("{:016x}", fnv1a_64(&idt_pixels));

    // 2. Nested Compound Clips (capstudio-timeline)
    let mut registry = CompoundRegistry::new();
    let dur_2s = RationalTime::new(2, 1).map_err(|e| e.to_string())?;
    let dur_1s = RationalTime::new(1, 1).map_err(|e| e.to_string())?;
    let track_v1 = Track {
        id: "v1".into(),
        name: "Video 1".into(),
        kind: TrackKind::Video,
    };
    registry
        .register(CompoundClipDef {
            id: "inner".into(),
            label: "Inner".into(),
            internal_tracks: vec![track_v1.clone()],
            internal_clips: vec![Clip {
                id: "leaf-1".into(),
                track_id: "v1".into(),
                asset_ref: "media://a.mp4".into(),
                start: RationalTime::ZERO,
                duration: dur_2s,
                source_in: RationalTime::ZERO,
            }],
            child_compound_refs: Vec::new(),
        })
        .map_err(|e| e.to_string())?;
    registry
        .register(CompoundClipDef {
            id: "outer".into(),
            label: "Outer".into(),
            internal_tracks: vec![track_v1],
            internal_clips: Vec::new(),
            child_compound_refs: vec![ChildCompoundRef {
                id: "ref-inner".into(),
                compound_id: "inner".into(),
                track_id: "v1".into(),
                start: RationalTime::ZERO,
                source_in: RationalTime::ZERO,
                duration: dur_1s,
            }],
        })
        .map_err(|e| e.to_string())?;
    let compound_dur = registry
        .compute_compound_duration("outer")
        .map_err(|e| e.to_string())?;
    let flattened = registry
        .flatten_compound_instance("outer", RationalTime::ZERO, RationalTime::ZERO, dur_1s)
        .map_err(|e| e.to_string())?;

    // 3. Spatial Binaural Audio (capstudio-audio)
    let pan_cfg = BinauralPanConfig {
        azimuth_deg: 45.0,
        elevation_deg: 0.0,
        distance_m: 1.5,
        ..BinauralPanConfig::default()
    };
    let mono = build_sine_mono(pan_cfg.sample_rate, 600.0, 0.4, 2_400);
    let stereo = apply_binaural_pan_mono_to_stereo(&mono, &pan_cfg)
        .map_err(|e| format!("binaural pan error: {e}"))?;
    let field = analyze_stereo_field(&stereo, pan_cfg.sample_rate)
        .map_err(|e| format!("stereo field analysis error: {e}"))?;

    // 4. Auto Scene-Cut Detector (capstudio-vfx)
    let dark_frame = vec![20u8; (FRAME_DIM * FRAME_DIM * 4) as usize];
    let bright_frame = vec![235u8; (FRAME_DIM * FRAME_DIM * 4) as usize];
    let seq: Vec<&[u8]> = vec![
        &dark_frame,
        &dark_frame,
        &dark_frame,
        &bright_frame,
        &bright_frame,
        &bright_frame,
    ];
    let cuts = detect_scene_cuts_luma_rgba8(&seq, FRAME_DIM, FRAME_DIM, &SceneCutConfig::default())
        .map_err(|e| format!("scene cut detector error: {e}"))?;
    let hard_cut_frames: Vec<u32> = cuts
        .iter()
        .filter(|e| e.kind == SceneCutKind::HardCut)
        .map(|e| e.frame_index)
        .collect();

    // 5. 2.5D Parallax (capstudio-render)
    validate_parallax_25d_wgsl().map_err(|e| format!("parallax WGSL error: {e}"))?;
    let bg_spec = ParallaxLayerSpec {
        layer_id: "bg".into(),
        z_depth: 4.0,
        opacity: 1.0,
        width: FRAME_DIM,
        height: FRAME_DIM,
    };
    let fg_spec = ParallaxLayerSpec {
        layer_id: "fg".into(),
        z_depth: 1.5,
        opacity: 0.9,
        width: FRAME_DIM,
        height: FRAME_DIM,
    };
    let bg_px = build_gradient_rgba8(FRAME_DIM, FRAME_DIM);
    let fg_px = vec![200u8; (FRAME_DIM * FRAME_DIM * 4) as usize];
    let cam = ParallaxCamera25D {
        offset_x: 0.15,
        aperture_strength: 0.5,
        ..ParallaxCamera25D::default()
    };
    let (parallax_out, parallax_report) =
        composite_parallax_25d_rgba8(&[(&bg_spec, &bg_px), (&fg_spec, &fg_px)], FRAME_DIM, FRAME_DIM, &cam)
            .map_err(|e| format!("parallax composite error: {e}"))?;

    Ok(json!({
        "schema_version": PROBE_SCHEMA_VERSION,
        "milestone": "M20",
        "all_passed": true,
        "camera_idt_lut": {
            "wgsl_validated": true,
            "profile": "sony_slog3",
            "output_bytes": idt_pixels.len(),
            "checksum": idt_checksum,
        },
        "compound_clips": {
            "outer_duration_secs": compound_dur.to_display_seconds(),
            "flattened_clip_count": flattened.len(),
        },
        "spatial_binaural": {
            "stereo_samples": stereo.len(),
            "correlation_full": field.correlation_full,
            "side_to_mid_ratio": field.side_to_mid_ratio,
            "mono_compatible": field.mono_compatible,
        },
        "scene_cut_detector": {
            "event_count": cuts.len(),
            "hard_cut_frames": hard_cut_frames,
        },
        "parallax_25d": {
            "wgsl_validated": true,
            "output_bytes": parallax_out.len(),
            "layers_composited": parallax_report.layers_composited,
            "max_blur_radius_px": parallax_report.max_blur_radius_px,
            "pixel_checksum": format!("{:016x}", parallax_report.pixel_checksum),
        },
    }))
}
