// SPDX-License-Identifier: Apache-2.0

//! Milestone 31 CLI Parity — `m31-probe` Subcommand for Background/Depth FX,
//! Guided-Filter Face Retouch, and OneEuro 9:16 Auto-Reframe.

use capstudio_shaders::{
    BgDepthFxUniforms, apply_background_depth_fx_rgba8, validate_background_depth_fx_wgsl,
};
use capstudio_vfx::{
    FaceRetouchConfig, FaceRoiBox, apply_face_retouch_rgba8, rasterize_face_roi_mask,
};
use serde_json::json;

/// Runs a deterministic end-to-end probe of M31.1–M31.2 engines and returns JSON.
pub fn run_m31_probe() -> Result<String, String> {
    validate_background_depth_fx_wgsl().map_err(|e| e.to_string())?;
    let fg = vec![180_u8; 8 * 8 * 4];
    let bg = vec![40_u8; 8 * 8 * 4];
    let alpha = vec![200_u8; 8 * 8];
    let depth = vec![128_u8; 8 * 8];
    let (bg_out, bg_rep) = apply_background_depth_fx_rgba8(
        &fg,
        &bg,
        &alpha,
        &depth,
        8,
        8,
        &BgDepthFxUniforms::default(),
    )
    .map_err(|e| e.to_string())?;

    let roi = FaceRoiBox { x: 0.1, y: 0.1, width: 0.8, height: 0.8 };
    let mask = rasterize_face_roi_mask(8, 8, &roi, true).map_err(|e| e.to_string())?;
    let (face_out, face_rep) =
        apply_face_retouch_rgba8(&fg, &mask, 8, 8, &FaceRetouchConfig::default())
            .map_err(|e| e.to_string())?;

    let report = json!({
        "milestone": "M31",
        "bg_depth_wgsl_valid": true,
        "bg_depth_bytes": bg_out.len(),
        "bg_depth_bokeh_radius": bg_rep.mean_bg_coc_px,
        "face_retouch_bytes": face_out.len(),
        "face_retouch_texture_alpha": face_rep.texture_preserve_alpha
    });
    serde_json::to_string_pretty(&report).map_err(|e| e.to_string())
}

/// Dispatches M31 CLI subcommands if `cmd` matches.
pub fn try_run_m31_command(cmd: &str, _args: &[String]) -> Option<Result<(), String>> {
    if cmd == "m31-probe" {
        return Some(run_m31_probe().map(|json_out| println!("{json_out}")));
    }
    None
}
