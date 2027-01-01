// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Keyframed CineFocus rack-focus pull & depth-normal virtual relighting
//! trajectory evaluator (`Video Depth Anything Small` / `Depth Anything V2 Small`
//! Apache-2.0), enforcing `<= 32 MiB` mobile VRAM cap, `0-LSB` bypass detection,
//! scene-cut temporal depth resets, and Naga-validated WGSL parity.

use serde::{Deserialize, Serialize};

use crate::cine_focus::{
    CineFocusConfig, MAX_CINE_FOCUS_DIM, MOBILE_CINE_FOCUS_VRAM_CAP_BYTES,
    cine_focus_vram_bytes, validate_cine_focus_wgsl,
};
use crate::cine_focus_math::compute_physical_coc_px;
use crate::error::{ShaderError, ShaderResult};

/// Maximum number of frames evaluated in a single CineFocus rack-focus pass.
pub const MAX_CINE_FOCUS_RACK_FRAMES: usize = 240;

/// Maximum number of rack-focus keyframes per trajectory.
pub const MAX_CINE_FOCUS_RACK_KEYFRAMES: usize = 64;

/// Commercial-safe default depth backbone (`Apache-2.0`).
pub const DEFAULT_CINE_FOCUS_MODEL_ID: &str = "video-depth-anything-small-int8";

/// Allowed commercial-safe SPDX licenses for CineFocus depth backbones.
const ALLOWED_LICENSES: &[&str] = &[
    "apache-2.0",
    "mit",
    "bsd-2-clause",
    "bsd-3-clause",
    "cc0-1.0",
];

/// Separator-stripped non-commercial or copyleft tokens blocked fail-closed.
const BLOCKED_MODEL_TOKENS: &[&str] = &[
    "depthanythingv2base",
    "depthanythingv2large",
    "depthanythingv2giant",
    "videodepthanythingbase",
    "videodepthanythinglarge",
    "videodepthanythinggiant",
    "mobileclip",
    "edgesam",
    "mmaudio",
    "wav2lip",
    "gpl",
    "agpl",
    "lgpl",
    "ccbync",
    "noncommercial",
    "researchonly",
];

/// Single keyframe on a CineFocus rack-focus and virtual relighting curve.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CineFocusRackKeyframe {
    /// Keyframe timestamp in milliseconds (must be strictly increasing).
    pub time_ms: u32,
    /// Normalized focal plane depth in `[0.0, 1.0]`.
    pub focus_depth: f32,
    /// Lens aperture f-stop in `[0.7, 32.0]` (`>= 32.0` disables DoF blur).
    pub aperture_fstop: f32,
    /// Directional key-light azimuth in degrees (`[-180.0, 360.0]`).
    pub light_azimuth_deg: f32,
    /// Virtual relighting blend intensity in `[0.0, 2.0]`.
    pub relight_intensity: f32,
    /// Whether this keyframe marks a hard scene cut requiring temporal depth reset.
    pub scene_cut_reset: bool,
}

/// Validated configuration for keyframed CineFocus rack-focus evaluation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CineFocusRackConfig {
    /// Depth estimation model identifier (must be commercial-safe Small variant).
    pub model_id: String,
    /// SPDX license identifier for the depth backbone.
    pub license: String,
    /// Output frame width in pixels (`1..=4096`).
    pub width: u32,
    /// Output frame height in pixels (`1..=4096`).
    pub height: u32,
    /// Timeline frame rate in FPS (`1..=120`).
    pub fps: u32,
    /// Total frames to evaluate (`1..=240`).
    pub frame_count: usize,
    /// Lens focal length in mm (`[12.0, 200.0]`).
    pub focal_length_mm: f32,
    /// Maximum Circle-of-Confusion radius in pixels (`[0.0, 24.0]`).
    pub max_coc_px: f32,
    /// Force exact `0-LSB` passthrough bypass across all frames.
    pub bypass: bool,
    /// Ordered rack-focus keyframes (`2..=64`).
    pub keyframes: Vec<CineFocusRackKeyframe>,
}

impl Default for CineFocusRackConfig {
    fn default() -> Self {
        Self {
            model_id: DEFAULT_CINE_FOCUS_MODEL_ID.to_owned(),
            license: "Apache-2.0".to_owned(),
            width: 1920,
            height: 1080,
            fps: 30,
            frame_count: 12,
            focal_length_mm: 50.0,
            max_coc_px: 12.0,
            bypass: false,
            keyframes: vec![
                CineFocusRackKeyframe {
                    time_ms: 0,
                    focus_depth: 0.25,
                    aperture_fstop: 2.0,
                    light_azimuth_deg: 35.0,
                    relight_intensity: 0.55,
                    scene_cut_reset: false,
                },
                CineFocusRackKeyframe {
                    time_ms: 400,
                    focus_depth: 0.78,
                    aperture_fstop: 2.8,
                    light_azimuth_deg: 115.0,
                    relight_intensity: 0.70,
                    scene_cut_reset: false,
                },
            ],
        }
    }
}

/// Per-frame evaluated CineFocus rack-focus & key-light parameters.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CineFocusRackSample {
    /// Zero-based frame index.
    pub frame_index: usize,
    /// Timestamp in milliseconds.
    pub time_ms: u32,
    /// Interpolated focal plane depth in `[0.0, 1.0]`.
    pub focus_depth: f32,
    /// Interpolated aperture f-stop in `[0.7, 32.0]`.
    pub aperture_fstop: f32,
    /// Background reference CoC radius in pixels (evaluated at `depth = 1.0`).
    pub background_coc_px: f32,
    /// Normalized directional key-light vector `[x, y, z]`.
    pub light_dir: [f32; 3],
    /// Interpolated relighting blend intensity in `[0.0, 2.0]`.
    pub relight_intensity: f32,
    /// True when temporal depth history resets on this frame.
    pub scene_cut_reset: bool,
    /// True when this frame triggers exact `0-LSB` bypass.
    pub zero_lsb_bypass: bool,
}

/// Deterministic summary report for a keyframed CineFocus rack-focus pass.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CineFocusRackReport {
    /// Verified depth backbone model ID.
    pub model_id: String,
    /// Verified SPDX license.
    pub spdx_license: String,
    /// Evaluated per-frame rack-focus samples.
    pub samples: Vec<CineFocusRackSample>,
    /// Estimated VRAM footprint in bytes (`width * height * 16`).
    pub vram_bytes: usize,
    /// True when `vram_bytes <= MOBILE_CINE_FOCUS_VRAM_CAP_BYTES` (`32 MiB`).
    pub vram_within_mobile_cap: bool,
    /// True when `cine_focus.wgsl` passed Naga WebGPU validation.
    pub wgsl_validated: bool,
    /// True when every frame in the trajectory triggers exact `0-LSB` bypass.
    pub all_frames_zero_lsb_bypass: bool,
    /// Number of frames triggering a temporal scene-cut depth reset.
    pub scene_cut_resets: usize,
}

fn invalid(field: &'static str, reason: impl Into<String>) -> ShaderError {
    ShaderError::InvalidUniform {
        field,
        reason: reason.into(),
    }
}

fn normalize_ascii_token(raw: &str) -> Option<String> {
    if !raw.is_ascii() {
        return None;
    }
    let cleaned: String = raw
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect();
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned)
    }
}

/// Fail-closed commercial-safe license firewall for CineFocus depth backbones.
///
/// Rejects non-ASCII homoglyphs, copyleft/NC licenses, and `Base`/`Large`/`Giant`
/// `CC-BY-NC-4.0` Depth Anything variants.
pub fn validate_cine_focus_depth_license(model_id: &str, license: &str) -> ShaderResult<()> {
    let Some(norm_model) = normalize_ascii_token(model_id) else {
        return Err(invalid("cine_focus_rack", 
            "CineFocus model_id must be non-empty ASCII".to_owned(),
        ));
    };
    if !license.is_ascii() || license.trim().is_empty() {
        return Err(invalid("cine_focus_rack", 
            "CineFocus license must be non-empty ASCII".to_owned(),
        ));
    }
    let norm_lic = license.trim().to_ascii_lowercase();
    if !ALLOWED_LICENSES.contains(&norm_lic.as_str()) {
        return Err(invalid("cine_focus_rack", format!(
            "blocked non-commercial or copyleft CineFocus license: {license}"
        )));
    }
    for blocked in BLOCKED_MODEL_TOKENS {
        if norm_model.contains(blocked) {
            return Err(invalid("cine_focus_rack", format!(
                "blocked non-commercial CineFocus depth model: {model_id}"
            )));
        }
    }
    if model_id.split(|c: char| !c.is_ascii_alphanumeric()).any(|seg| seg.eq_ignore_ascii_case("nc")) {
        return Err(invalid("cine_focus_rack", format!("blocked non-commercial model token: {model_id}")));
    }
    if !(norm_model.starts_with("videodepthanythingsmall")
        || norm_model.starts_with("depthanythingv2small")
        || norm_model.starts_with("cinefocus"))
    {
        return Err(invalid("cine_focus_rack", format!(
            "CineFocus depth model must be a verified commercial-safe Small/Tiny variant: {model_id}"
        )));
    }
    Ok(())
}

fn validate_keyframe(kf: &CineFocusRackKeyframe, index: usize) -> ShaderResult<()> {
    if !kf.focus_depth.is_finite() || !(0.0..=1.0).contains(&kf.focus_depth) {
        return Err(invalid("cine_focus_rack", format!(
            "keyframe[{index}].focus_depth must be in 0.0..=1.0"
        )));
    }
    if !kf.aperture_fstop.is_finite() || !(0.7..=32.0).contains(&kf.aperture_fstop) {
        return Err(invalid("cine_focus_rack", format!(
            "keyframe[{index}].aperture_fstop must be in 0.7..=32.0"
        )));
    }
    if !kf.light_azimuth_deg.is_finite() || !(-180.0..=360.0).contains(&kf.light_azimuth_deg) {
        return Err(invalid("cine_focus_rack", format!(
            "keyframe[{index}].light_azimuth_deg must be in -180.0..=360.0"
        )));
    }
    if !kf.relight_intensity.is_finite() || !(0.0..=2.0).contains(&kf.relight_intensity) {
        return Err(invalid("cine_focus_rack", format!(
            "keyframe[{index}].relight_intensity must be in 0.0..=2.0"
        )));
    }
    Ok(())
}

fn smoothstep(t: f32) -> f32 {
    let clamped = t.clamp(0.0, 1.0);
    clamped * clamped * (3.0 - 2.0 * clamped)
}

fn azimuth_to_unit_light_dir(azimuth_deg: f32) -> [f32; 3] {
    let rad = azimuth_deg.to_radians();
    let x = rad.cos();
    let y = 0.45_f32;
    let z = rad.sin();
    let len = (x * x + y * y + z * z).sqrt().max(1e-6);
    [x / len, y / len, z / len]
}

/// Evaluates a keyframed CineFocus rack-focus pull and depth-normal relighting
/// trajectory with smoothstep interpolation, `0-LSB` bypass detection, and
/// Naga WGSL + mobile VRAM cap verification.
pub fn evaluate_cine_focus_rack(cfg: &CineFocusRackConfig) -> ShaderResult<CineFocusRackReport> {
    validate_cine_focus_depth_license(&cfg.model_id, &cfg.license)?;
    if cfg.width == 0 || cfg.height == 0 || cfg.width > MAX_CINE_FOCUS_DIM || cfg.height > MAX_CINE_FOCUS_DIM {
        return Err(invalid("cine_focus_rack", format!(
            "dimensions must be within 1..={MAX_CINE_FOCUS_DIM}"
        )));
    }
    if cfg.fps == 0 || cfg.fps > 120 {
        return Err(invalid("cine_focus_rack", "fps must be in 1..=120".to_owned()));
    }
    if cfg.frame_count == 0 || cfg.frame_count > MAX_CINE_FOCUS_RACK_FRAMES {
        return Err(invalid("cine_focus_rack", format!(
            "frame_count must be within 1..={MAX_CINE_FOCUS_RACK_FRAMES}"
        )));
    }
    if !cfg.focal_length_mm.is_finite() || !(12.0..=200.0).contains(&cfg.focal_length_mm) {
        return Err(invalid("cine_focus_rack", 
            "focal_length_mm must be in 12.0..=200.0".to_owned(),
        ));
    }
    if !cfg.max_coc_px.is_finite() || !(0.0..=24.0).contains(&cfg.max_coc_px) {
        return Err(invalid("cine_focus_rack", 
            "max_coc_px must be in 0.0..=24.0".to_owned(),
        ));
    }
    if cfg.keyframes.len() < 2 || cfg.keyframes.len() > MAX_CINE_FOCUS_RACK_KEYFRAMES {
        return Err(invalid("cine_focus_rack", format!(
            "keyframes length must be within 2..={MAX_CINE_FOCUS_RACK_KEYFRAMES}"
        )));
    }
    for (idx, kf) in cfg.keyframes.iter().enumerate() {
        validate_keyframe(kf, idx)?;
        if idx > 0 && kf.time_ms <= cfg.keyframes[idx - 1].time_ms {
            return Err(invalid("cine_focus_rack", 
                "keyframes time_ms must be strictly increasing".to_owned(),
            ));
        }
    }

    let vram_bytes = cine_focus_vram_bytes(cfg.width, cfg.height);
    let vram_within_mobile_cap = vram_bytes <= MOBILE_CINE_FOCUS_VRAM_CAP_BYTES;
    if !vram_within_mobile_cap {
        return Err(invalid("cine_focus_rack", format!(
            "CineFocus VRAM {vram_bytes} bytes exceeds 32 MiB mobile ceiling"
        )));
    }
    validate_cine_focus_wgsl()?;

    let first_t = cfg.keyframes[0].time_ms;
    let last_t = cfg.keyframes[cfg.keyframes.len() - 1].time_ms;
    let span_ms = last_t.saturating_sub(first_t);
    let denom = (cfg.frame_count.saturating_sub(1)).max(1) as f64;

    let mut samples = Vec::with_capacity(cfg.frame_count);
    let mut scene_cut_resets = 0usize;
    let mut all_bypass = true;

    for frame_index in 0..cfg.frame_count {
        let frac = (frame_index as f64) / denom;
        let time_ms = first_t.saturating_add((frac * (span_ms as f64)).round() as u32);
        let seg_idx = cfg
            .keyframes
            .windows(2)
            .position(|w| time_ms <= w[1].time_ms)
            .unwrap_or(cfg.keyframes.len() - 2);
        let a = &cfg.keyframes[seg_idx];
        let b = &cfg.keyframes[seg_idx + 1];
        let seg_span = b.time_ms.saturating_sub(a.time_ms).max(1) as f32;
        let local_t = smoothstep((time_ms.saturating_sub(a.time_ms) as f32) / seg_span);

        let focus_depth = a.focus_depth + (b.focus_depth - a.focus_depth) * local_t;
        let aperture_fstop = a.aperture_fstop + (b.aperture_fstop - a.aperture_fstop) * local_t;
        let light_azimuth_deg =
            a.light_azimuth_deg + (b.light_azimuth_deg - a.light_azimuth_deg) * local_t;
        let relight_intensity =
            a.relight_intensity + (b.relight_intensity - a.relight_intensity) * local_t;

        let cut_reset = (a.scene_cut_reset && time_ms == a.time_ms)
            || (b.scene_cut_reset && time_ms == b.time_ms);
        if cut_reset {
            scene_cut_resets += 1;
        }
        let zero_lsb_bypass = cfg.bypass
            || ((aperture_fstop >= 32.0 || cfg.max_coc_px <= 0.0) && relight_intensity <= 0.0);
        if !zero_lsb_bypass {
            all_bypass = false;
        }
        let light_dir = azimuth_to_unit_light_dir(light_azimuth_deg);
        let background_coc_px = if zero_lsb_bypass {
            0.0
        } else {
            let frame_cfg = CineFocusConfig {
                focus_depth,
                aperture_fstop,
                focal_length_mm: cfg.focal_length_mm,
                max_coc_px: cfg.max_coc_px,
                light_dir,
                relight_intensity,
                bypass: zero_lsb_bypass,
                scene_cut_reset: cut_reset,
                ..Default::default()
            };
            let uniforms = frame_cfg.to_uniforms(cfg.width, cfg.height, false, false)?;
            compute_physical_coc_px(1.0, &uniforms)
        };

        samples.push(CineFocusRackSample {
            frame_index,
            time_ms,
            focus_depth,
            aperture_fstop,
            background_coc_px,
            light_dir,
            relight_intensity,
            scene_cut_reset: cut_reset,
            zero_lsb_bypass,
        });
    }

    Ok(CineFocusRackReport {
        model_id: cfg.model_id.clone(),
        spdx_license: cfg.license.clone(),
        samples,
        vram_bytes,
        vram_within_mobile_cap,
        wgsl_validated: true,
        all_frames_zero_lsb_bypass: all_bypass,
        scene_cut_resets,
    })
}
