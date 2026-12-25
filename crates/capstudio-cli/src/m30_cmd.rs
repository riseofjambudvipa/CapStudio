// SPDX-License-Identifier: Apache-2.0
//! Milestone 30.5 — CLI `m30-probe` Subcommand for Transitions, Speed-Ramp, V-Roll & S-Roll.

use capstudio_api::RationalTime;
use capstudio_audio::{
    SRollFoleyConfig, SRollFoleyEvent, SRollFoleyEventKind, VoiceFxConfig, VoiceFxPreset,
    apply_voice_fx_mono, render_sroll_foley_mono,
};
use capstudio_shaders::{
    ProTransitionKind, ProTransitionUniforms, eval_pro_transition_rgba8,
    validate_pro_transitions_wgsl,
};
use capstudio_templates::{
    NormalizedRect, clamp_rect_to_vroll_safe_zone, is_within_vroll_safe_zone,
};
use capstudio_timeline::{ShutterBlurConfig, SpeedRampEngine, SpeedRampPreset};
use serde_json::json;

/// Runs a deterministic end-to-end probe of all M30.1–M30.4 engines and returns JSON.
pub fn run_m30_probe() -> Result<String, String> {
    validate_pro_transitions_wgsl().map_err(|e| e.to_string())?;
    let a = vec![200u8; 8 * 8 * 4];
    let b = vec![40u8; 8 * 8 * 4];
    let u = ProTransitionUniforms::default();
    let out = eval_pro_transition_rgba8(ProTransitionKind::ZoomThrough, &a, &b, 8, 8, &u)
        .map_err(|e| e.to_string())?;

    let dur = RationalTime::new(3000, 1000).map_err(|e| e.to_string())?;
    let ramp = SpeedRampEngine::from_preset(
        SpeedRampPreset::HeroTime,
        dur,
        ShutterBlurConfig::default(),
    )
    .map_err(|e| e.to_string())?;
    let curve = ramp.sample_curve(17).map_err(|e| e.to_string())?;

    let legacy_caption = NormalizedRect { x: 0.08, y: 0.72, w: 0.84, h: 0.16 };
    let safe_caption = clamp_rect_to_vroll_safe_zone(legacy_caption);

    let probe_pcm: Vec<f32> = (0..1200)
        .map(|i| (0.3 * (2.0 * std::f64::consts::PI * 220.0 * i as f64 / 48_000.0).sin()) as f32)
        .collect();
    let fx = apply_voice_fx_mono(&probe_pcm, VoiceFxConfig { preset: VoiceFxPreset::PodcastWarm, ..Default::default() })
        .map_err(|e| e.to_string())?;

    let foley = render_sroll_foley_mono(
        &[SRollFoleyEvent { timestamp_ms: 100, kind: SRollFoleyEventKind::Whoosh, duration_ms: 200, gain_offset_db: 0.0 }],
        &SRollFoleyConfig { duration_ms: 500, ..Default::default() },
    )
    .map_err(|e| e.to_string())?;

    let report = json!({
        "milestone": "M30",
        "pro_transitions_count": ProTransitionKind::all().len(),
        "pro_transition_bytes": out.len(),
        "speed_ramp_presets": SpeedRampPreset::all().len(),
        "speed_ramp_samples": curve.len(),
        "vroll_safe_zone_ok": is_within_vroll_safe_zone(safe_caption),
        "voice_fx_presets": VoiceFxPreset::all().len(),
        "voice_fx_peak_db": fx.peak_out_dbfs,
        "sroll_foley_peak_db": foley.mix_peak_dbfs,
        "sroll_foley_samples": foley.samples.len()
    });
    serde_json::to_string_pretty(&report).map_err(|e| e.to_string())
}

/// Dispatches M30 CLI subcommands if `cmd` matches.
pub fn try_run_m30_command(cmd: &str, _args: &[String]) -> Option<Result<(), String>> {
    if cmd == "m30-probe" {
        return Some(run_m30_probe().map(|json_out| println!("{json_out}")));
    }
    None
}
