// SPDX-License-Identifier: Apache-2.0

//! Milestone 33.4 — Temporal Luma Deflicker & Rounded-Border PiP Drop-Shadow WGSL + CPU Oracle.
//!
//! Provides EMA temporal luminance stabilization (with scene-cut jump reset, `[0.7, 1.4]`
//! gain clamp, and `0.85` soft-knee highlight roll-off) plus 2D rounded-box SDF PiP
//! compositing with Abramowitz & Stegun `erf` analytical Gaussian soft drop shadow.

use serde::{Deserialize, Serialize};

use crate::error::{ShaderError, ShaderResult};

/// Embedded WGSL source for Milestone 33.4 deflicker + PiP drop shadow.
pub const DEFLICKER_PIP_WGSL: &str = include_str!("wgsl/deflicker_pip.wgsl");

/// Maximum dimension accepted by CPU oracle probes.
pub const MAX_DEFLICKER_PIP_DIM: u32 = 4096;

/// 96-byte, 16-byte-aligned uniform layout matching `PipShadowParams` in WGSL.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PipShadowUniforms {
    /// `(center_x, center_y, half_w, half_h)` in pixels.
    pub rect: [f32; 4],
    /// `(corner_radius, border_width, shadow_sigma, shadow_alpha)`.
    pub style: [f32; 4],
    /// `(shadow_offset_x, shadow_offset_y, aa_width, enabled)`.
    pub shadow_cfg: [f32; 4],
    /// Linear RGBA border color.
    pub border_color: [f32; 4],
    /// Linear RGBA shadow color.
    pub shadow_color: [f32; 4],
    /// `(deflicker_gain, highlight_knee, rolloff_enabled, _pad)`.
    pub deflicker: [f32; 4],
}

/// Configuration for temporal deflicker + rounded PiP compositor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeflickerPipConfig {
    /// Master enable (`false` triggers exact 0-LSB bypass).
    pub enabled: bool,
    /// EMA smoothing factor in `[0.5, 0.99]`.
    pub ema_alpha: f32,
    /// Relative luma jump threshold for scene-cut reset (default `0.25`).
    pub scene_cut_threshold: f32,
    /// Highlight roll-off knee in `(0.5, 0.99]` (default `0.85`).
    pub highlight_knee: f32,
    /// PiP center `(x, y)` in pixels.
    pub pip_center: [f32; 2],
    /// PiP half-extents `(half_w, half_h)` in pixels.
    pub pip_half_size: [f32; 2],
    /// Rounded corner radius in pixels.
    pub corner_radius: f32,
    /// Border stroke width in pixels.
    pub border_width: f32,
    /// Gaussian drop-shadow sigma in pixels.
    pub shadow_sigma: f32,
    /// Drop-shadow opacity in `[0.0, 1.0]`.
    pub shadow_alpha: f32,
    /// Drop-shadow offset `(dx, dy)` in pixels.
    pub shadow_offset: [f32; 2],
}

impl Default for DeflickerPipConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            ema_alpha: 0.90,
            scene_cut_threshold: 0.25,
            highlight_knee: 0.85,
            pip_center: [24.0, 24.0],
            pip_half_size: [10.0, 8.0],
            corner_radius: 4.0,
            border_width: 1.5,
            shadow_sigma: 3.0,
            shadow_alpha: 0.55,
            shadow_offset: [2.0, 3.0],
        }
    }
}

/// Output summary of the M33.4 CPU oracle.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeflickerPipReport {
    /// Whether `deflicker_pip.wgsl` validated cleanly in `naga`.
    pub wgsl_valid: bool,
    /// Effective clamped deflicker gain applied.
    pub applied_gain: f32,
    /// True if a scene-cut reset was triggered in the luma sequence.
    pub scene_cut_reset: bool,
    /// Number of output RGBA8 bytes.
    pub output_bytes: usize,
    /// Output RGBA8 frame buffer.
    pub rgba8: Vec<u8>,
}

/// Validates `deflicker_pip.wgsl` using `naga` (strict WGSL parse + validate).
pub fn validate_deflicker_pip_wgsl() -> ShaderResult<()> {
    let module = naga::front::wgsl::parse_str(DEFLICKER_PIP_WGSL)
        .map_err(|e| ShaderError::WgslParse { shader: "deflicker_pip".to_owned(), message: e.to_string() })?;
    let mut validator = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    );
    validator
        .validate(&module)
        .map_err(|e| ShaderError::WgslValidation { shader: "deflicker_pip".to_owned(), message: e.to_string() })?;
    Ok(())
}

/// 2D signed distance field for a rounded rectangle.
pub fn sd_rounded_box(px: f32, py: f32, bx: f32, by: f32, r_in: f32) -> f32 {
    let r = r_in.clamp(0.0, bx.min(by).max(0.0));
    let qx = px.abs() - bx + r;
    let qy = py.abs() - by + r;
    let out_len = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    let in_dist = qx.max(qy).min(0.0);
    out_len + in_dist - r
}

/// Abramowitz & Stegun `erf` approximation matching the WGSL kernel (`max abs error < 5e-4`).
pub fn approx_erf(x: f32) -> f32 {
    let s = x.signum();
    let a = x.abs();
    let mut t = 1.0 + (0.278_393 + (0.230_389 + 0.078_108 * (a * a)) * a) * a;
    t *= t;
    s - s / (t * t)
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0).max(1e-6)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn rounded_box_shadow_alpha(px: f32, py: f32, hx: f32, hy: f32, corner: f32, sigma: f32) -> f32 {
    if sigma <= 1e-4 {
        let d = sd_rounded_box(px, py, hx, hy, corner);
        return 1.0 - smoothstep(-0.5, 0.5, d);
    }
    let r = corner.clamp(0.0, hx.min(hy).max(0.0));
    let dy = (py.abs() - (hy - r)).max(0.0);
    let x_half = (hx - r) + (r * r - dy * dy).max(0.0).sqrt();
    let inv_s = 1.0 / (sigma * std::f32::consts::SQRT_2);
    let cov_x = 0.5 * (approx_erf((px + x_half) * inv_s) - approx_erf((px - x_half) * inv_s));
    let cov_y = 0.5 * (approx_erf((py + hy) * inv_s) - approx_erf((py - hy) * inv_s));
    (cov_x * cov_y).clamp(0.0, 1.0)
}

fn soft_knee_rolloff(v: f32, knee: f32) -> f32 {
    if v <= knee {
        return v;
    }
    let span = (1.0 - knee).max(1e-4);
    knee + span * ((v - knee) / span).tanh()
}

/// Computes per-frame clamped deflicker gains (`[0.7, 1.4]`) over a temporal mean-luma sequence.
pub fn compute_deflicker_gains(
    frame_lumas: &[f32],
    ema_alpha: f32,
    scene_cut_threshold: f32,
) -> ShaderResult<(Vec<f32>, bool)> {
    if frame_lumas.is_empty() {
        return Err(ShaderError::InvalidBuffer { reason:             "frame_lumas must be non-empty".to_owned() });
    }
    if !ema_alpha.is_finite()
        || !(0.5..=0.99).contains(&ema_alpha)
        || !scene_cut_threshold.is_finite()
        || scene_cut_threshold <= 0.0
    {
        return Err(ShaderError::InvalidBuffer { reason:             "invalid deflicker ema_alpha or scene_cut_threshold".to_owned() });
    }
    let mut gains = Vec::with_capacity(frame_lumas.len());
    let mut ema = frame_lumas[0];
    let mut prev = frame_lumas[0];
    let mut cut_reset = false;
    for (i, &y) in frame_lumas.iter().enumerate() {
        if !y.is_finite() || y < 0.0 {
            return Err(ShaderError::InvalidBuffer { reason:                 "frame luma must be finite and >= 0.0".to_owned() });
        }
        if i == 0 {
            gains.push(1.0);
            continue;
        }
        let rel_jump = (y - prev).abs() / prev.max(1e-4);
        if rel_jump > scene_cut_threshold {
            ema = y;
            cut_reset = true;
        } else {
            ema = ema_alpha * ema + (1.0 - ema_alpha) * y;
        }
        prev = y;
        let g = (ema / y.max(1e-4)).clamp(0.7, 1.4);
        gains.push(g);
    }
    Ok((gains, cut_reset))
}

/// Applies temporal deflicker + rounded-border PiP drop shadow on CPU with exact 0-LSB bypass.
pub fn apply_deflicker_pip_rgba8(
    bg_rgba: &[u8],
    pip_rgba: &[u8],
    width: u32,
    height: u32,
    frame_lumas: &[f32],
    cfg: &DeflickerPipConfig,
) -> ShaderResult<DeflickerPipReport> {
    if width == 0 || height == 0 || width > MAX_DEFLICKER_PIP_DIM || height > MAX_DEFLICKER_PIP_DIM
    {
        return Err(ShaderError::InvalidBuffer { reason:             "deflicker_pip dimensions out of bounds".to_owned() });
    }
    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(4))
        .ok_or_else(|| ShaderError::InvalidBuffer { reason: "buffer size overflow".to_owned() })?;
    if bg_rgba.len() != expected || pip_rgba.len() != expected {
        return Err(ShaderError::InvalidBuffer { reason:             "bg_rgba or pip_rgba length mismatch".to_owned() });
    }
    if !cfg.highlight_knee.is_finite() || !(0.5..=0.99).contains(&cfg.highlight_knee) {
        return Err(ShaderError::InvalidBuffer { reason:             "highlight_knee must be in [0.5, 0.99]".to_owned() });
    }
    if !cfg.shadow_alpha.is_finite()
        || !(0.0..=1.0).contains(&cfg.shadow_alpha)
        || !cfg.corner_radius.is_finite()
        || cfg.corner_radius < 0.0
        || !cfg.border_width.is_finite()
        || cfg.border_width < 0.0
        || !cfg.shadow_sigma.is_finite()
        || cfg.shadow_sigma < 0.0
    {
        return Err(ShaderError::InvalidBuffer { reason:             "invalid PiP style parameters".to_owned() });
    }

    validate_deflicker_pip_wgsl()?;

    // Exact 0-LSB bypass invariant
    if !cfg.enabled {
        return Ok(DeflickerPipReport {
            wgsl_valid: true,
            applied_gain: 1.0,
            scene_cut_reset: false,
            output_bytes: bg_rgba.len(),
            rgba8: bg_rgba.to_vec(),
        });
    }

    let (gains, cut_reset) =
        compute_deflicker_gains(frame_lumas, cfg.ema_alpha, cfg.scene_cut_threshold)?;
    let gain = *gains.last().unwrap_or(&1.0);
    let mut out = vec![0u8; expected];

    for y in 0..height {
        for x in 0..width {
            let idx = ((y as usize) * (width as usize) + (x as usize)) * 4;
            let mut rgb = [
                f32::from(bg_rgba[idx]) / 255.0,
                f32::from(bg_rgba[idx + 1]) / 255.0,
                f32::from(bg_rgba[idx + 2]) / 255.0,
            ];
            if (gain - 1.0).abs() >= 1e-6 {
                for c in &mut rgb {
                    *c *= gain;
                    if gain > 1.0 {
                        *c = soft_knee_rolloff(*c, cfg.highlight_knee);
                    }
                }
            }
            let px = (x as f32 + 0.5) - cfg.pip_center[0];
            let py = (y as f32 + 0.5) - cfg.pip_center[1];
            if cfg.shadow_alpha > 0.0 {
                let sh = rounded_box_shadow_alpha(
                    px - cfg.shadow_offset[0],
                    py - cfg.shadow_offset[1],
                    cfg.pip_half_size[0],
                    cfg.pip_half_size[1],
                    cfg.corner_radius,
                    cfg.shadow_sigma,
                ) * cfg.shadow_alpha;
                let a = sh.clamp(0.0, 1.0);
                for c in &mut rgb {
                    *c *= 1.0 - a;
                }
            }
            let d = sd_rounded_box(
                px,
                py,
                cfg.pip_half_size[0],
                cfg.pip_half_size[1],
                cfg.corner_radius,
            );
            let fill_alpha = 1.0 - smoothstep(-0.5, 0.5, d);
            if fill_alpha > 0.0 {
                let inner_alpha = 1.0 - smoothstep(-0.5, 0.5, d + cfg.border_width);
                let border_alpha = (fill_alpha - inner_alpha).clamp(0.0, 1.0);
                for ch in 0..3 {
                    let pip_c = f32::from(pip_rgba[idx + ch]) / 255.0;
                    rgb[ch] = rgb[ch] * (1.0 - inner_alpha) + pip_c * inner_alpha;
                    rgb[ch] = rgb[ch] * (1.0 - border_alpha) + 1.0 * border_alpha;
                }
            }
            for ch in 0..3 {
                out[idx + ch] = (rgb[ch].clamp(0.0, 1.0) * 255.0).round() as u8;
            }
            out[idx + 3] = bg_rgba[idx + 3];
        }
    }

    Ok(DeflickerPipReport {
        wgsl_valid: true,
        applied_gain: gain,
        scene_cut_reset: cut_reset,
        output_bytes: out.len(),
        rgba8: out,
    })
}
