// SPDX-License-Identifier: Apache-2.0

//! Milestone 29 CLI subcommands: Multi-Roll Director (`A/B/C/V/S-Roll` + `J/L-Cuts`),
//! Temporal Magic Erase probe, Viral Effects FX Pack probe, and unified `m29-probe`.

use capstudio_autopilot::{
    MultiRollRequest, RollPacingPreset, RollScriptBeat, plan_multi_roll,
};
use capstudio_shaders::{
    ViralFxPackConfig, ViralFxPreset, apply_viral_fx_pack_rgba8, validate_viral_fx_pack_wgsl,
};
use capstudio_vfx::{
    MagicEraseBox, MagicEraseConfig, TemporalNeighborFrame, run_temporal_magic_erase_rgba8,
};
use serde_json::json;

/// Runs the Multi-Roll Director CLI command.
pub fn run_multi_roll_plan(args: &[String]) -> Result<String, String> {
    let mut title = "CapStudio Multi-Roll Demo".to_string();
    let mut preset = RollPacingPreset::ViralShort;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--title" if i + 1 < args.len() => {
                title = args[i + 1].clone();
                i += 2;
            }
            "--preset" if i + 1 < args.len() => {
                preset = match args[i + 1].as_str() {
                    "viral_short" => RollPacingPreset::ViralShort,
                    "youtube_documentary" => RollPacingPreset::YouTubeDocumentary,
                    "podcast_multi_cam" => RollPacingPreset::PodcastMultiCam,
                    "faceless_explainer" => RollPacingPreset::FacelessExplainer,
                    other => return Err(format!("unsupported preset: {other}")),
                };
                i += 2;
            }
            _ => i += 1,
        }
    }
    let req = MultiRollRequest {
        title,
        preset,
        total_duration_ms: 16_000,
        cadence_ms: None,
        has_talking_head_a_roll: preset != RollPacingPreset::FacelessExplainer,
        enable_jl_cuts: true,
        enable_s_roll_sfx: true,
        beats: vec![
            RollScriptBeat {
                start_ms: 0,
                end_ms: 4_000,
                text: "Hook: 40% B-Roll lifts completion by 17.5 points".to_string(),
                speaker_id: "host".to_string(),
            },
            RollScriptBeat {
                start_ms: 4_000,
                end_ms: 8_000,
                text: "Close reaction cutaway on guest perspective".to_string(),
                speaker_id: "guest".to_string(),
            },
            RollScriptBeat {
                start_ms: 8_000,
                end_ms: 12_000,
                text: "Show studio timeline footage with J-Cut and L-Cut".to_string(),
                speaker_id: "host".to_string(),
            },
            RollScriptBeat {
                start_ms: 12_000,
                end_ms: 16_000,
                text: "Step 3: V-Roll stat callouts and S-Roll riser".to_string(),
                speaker_id: "host".to_string(),
            },
        ],
    };
    let plan = plan_multi_roll(&req).map_err(|e| e.to_string())?;
    serde_json::to_string_pretty(&plan).map_err(|e| e.to_string())
}

/// Runs a deterministic Temporal Magic Erase probe.
pub fn run_magic_erase_probe() -> Result<String, String> {
    let (w, h) = (32_u32, 32_u32);
    let mut target = vec![0_u8; (w * h * 4) as usize];
    let mut nb = vec![0_u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let off = ((y * w + x) * 4) as usize;
            nb[off..off + 4].copy_from_slice(&[75, 135, 195, 255]);
            if (12..20).contains(&x) && (12..20).contains(&y) {
                target[off..off + 4].copy_from_slice(&[245, 20, 20, 255]);
            } else {
                target[off..off + 4].copy_from_slice(&[80, 140, 200, 255]);
            }
        }
    }
    let nb_mask = vec![0.0_f32; (w * h) as usize];
    let neighbors = [TemporalNeighborFrame {
        frame_delta: -1,
        rgba: &nb,
        mask_alpha: &nb_mask,
    }];
    let cfg = MagicEraseConfig {
        boxes: vec![MagicEraseBox {
            x: 0.375,
            y: 0.375,
            width: 0.25,
            height: 0.25,
        }],
        ..MagicEraseConfig::default()
    };
    let res = run_temporal_magic_erase_rgba8(w, h, &target, None, &neighbors, &cfg)
        .map_err(|e| e.to_string())?;
    serde_json::to_string_pretty(&res.metrics).map_err(|e| e.to_string())
}

/// Runs a deterministic Viral Effects FX Pack probe (WGSL validation + preset pass).
pub fn run_viral_fx_probe() -> Result<String, String> {
    validate_viral_fx_pack_wgsl().map_err(|e| e.to_string())?;
    let (w, h) = (32_u32, 32_u32);
    let mut src = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let hi = ((x / 4) + (y / 4)) % 2 == 0;
            src.extend_from_slice(if hi { &[220, 180, 90, 255] } else { &[35, 55, 110, 255] });
        }
    }
    let cfg = ViralFxPackConfig::from_preset(ViralFxPreset::CyberGlitch, 1.0);
    let (_, report) = apply_viral_fx_pack_rgba8(w, h, &src, &cfg).map_err(|e| e.to_string())?;
    Ok(json!({ "ok": true, "wgsl_validated": true, "preset": "cyber_glitch", "report": report })
        .to_string())
}

/// Unified M29 parity probe covering Multi-Roll, Temporal Magic Erase, and Viral FX Pack.
pub fn run_m29_probe() -> Result<String, String> {
    let rolls: serde_json::Value =
        serde_json::from_str(&run_multi_roll_plan(&[])?).map_err(|e| e.to_string())?;
    let erase: serde_json::Value =
        serde_json::from_str(&run_magic_erase_probe()?).map_err(|e| e.to_string())?;
    let fx: serde_json::Value =
        serde_json::from_str(&run_viral_fx_probe()?).map_err(|e| e.to_string())?;
    serde_json::to_string_pretty(&json!({
        "milestone": "M29",
        "multi_roll_retention_score": rolls["stats"]["retention_score_0_100"],
        "magic_erase_temporal_filled_px": erase["temporal_filled_pixels"],
        "viral_fx_wgsl_validated": fx["wgsl_validated"],
        "viral_fx_active_count": fx["report"]["active_effect_count"],
    }))
    .map_err(|e| e.to_string())
}

/// Dispatches Milestone 29 subcommands (`multi-roll-plan`, `magic-erase-probe`, `viral-fx-probe`, `m29-probe`).
pub fn try_run_m29_command(cmd: &str, args: &[String]) -> Option<Result<(), String>> {
    let res = match cmd {
        "multi-roll-plan" => run_multi_roll_plan(args),
        "magic-erase-probe" => run_magic_erase_probe(),
        "viral-fx-probe" => run_viral_fx_probe(),
        "m29-probe" => run_m29_probe(),
        _ => return None,
    };
    Some(res.map(|out| println!("{out}")))
}
