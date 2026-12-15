// SPDX-License-Identifier: Apache-2.0

//! Linear-light WGSL GPU transitions and deterministic CPU reference evaluators.

use std::f32::consts::PI;

use serde::{Deserialize, Serialize};

use crate::error::{ShaderError, ShaderResult};
use crate::registry::validate_wgsl_source;

const CROSSFADE_WGSL: &str = include_str!("wgsl/transition_crossfade.wgsl");
const DIRECTIONAL_WIPE_WGSL: &str = include_str!("wgsl/transition_directional_wipe.wgsl");
const ZOOM_BLUR_WGSL: &str = include_str!("wgsl/transition_zoom_blur.wgsl");
const WHIP_PAN_WGSL: &str = include_str!("wgsl/transition_whip_pan.wgsl");

/// Supported linear-light GPU transition passes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransitionKind {
    /// Linear-light crossfade dissolve between frame A and frame B.
    Crossfade,
    /// Feathered directional wipe along an arbitrary 2D direction vector.
    DirectionalWipe,
    /// Radial zoom-blur transition centered on the frame midpoint.
    ZoomBlur,
    /// High-speed directional whip-pan with linear-light motion blur.
    WhipPan,
}

impl TransitionKind {
    /// All supported GPU transition variants in canonical order.
    #[must_use]
    pub const fn all() -> [Self; 4] {
        [
            Self::Crossfade,
            Self::DirectionalWipe,
            Self::ZoomBlur,
            Self::WhipPan,
        ]
    }

    /// Stable snake_case identifier for this transition pass.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Crossfade => "transition_crossfade",
            Self::DirectionalWipe => "transition_directional_wipe",
            Self::ZoomBlur => "transition_zoom_blur",
            Self::WhipPan => "transition_whip_pan",
        }
    }

    /// Embedded WGSL compute shader source for this transition.
    #[must_use]
    pub const fn wgsl_source(self) -> &'static str {
        match self {
            Self::Crossfade => CROSSFADE_WGSL,
            Self::DirectionalWipe => DIRECTIONAL_WIPE_WGSL,
            Self::ZoomBlur => ZOOM_BLUR_WGSL,
            Self::WhipPan => WHIP_PAN_WGSL,
        }
    }

    /// Parses and validates this transition's WGSL source via `naga`.
    pub fn validate_wgsl(self) -> ShaderResult<()> {
        validate_wgsl_source(self.as_str(), self.wgsl_source())
    }
}

/// Validates all 4 built-in linear-light transition WGSL shaders via `naga`.
pub fn validate_all_transition_wgsl() -> ShaderResult<()> {
    for kind in TransitionKind::all() {
        kind.validate_wgsl()?;
    }
    Ok(())
}

/// GPU uniform layout shared by all 4 linear-light transition compute shaders.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TransitionUniforms {
    /// Normalized transition progress in `[0.0, 1.0]`.
    pub progress: f32,
    /// Direction vector `[dx, dy]` used by directional wipe and whip pan.
    pub direction: [f32; 2],
    /// Effect intensity multiplier (`>= 0.0`, finite).
    pub intensity: f32,
    /// Wipe edge feather softness (`>= 0.0`, finite).
    pub feather: f32,
    /// Frame aspect ratio `width / height` (strictly `> 0.0`, finite).
    pub aspect: f32,
}

impl Default for TransitionUniforms {
    fn default() -> Self {
        Self {
            progress: 0.5,
            direction: [1.0, 0.0],
            intensity: 1.0,
            feather: 0.08,
            aspect: 16.0 / 9.0,
        }
    }
}

impl TransitionUniforms {
    /// Strictly validates that `progress` is in `[0.0, 1.0]`, all fields are finite,
    /// `intensity` and `feather` are non-negative, and `aspect` is strictly positive.
    pub fn validate(&self) -> ShaderResult<()> {
        if !self.progress.is_finite() || !(0.0..=1.0).contains(&self.progress) {
            return Err(ShaderError::InvalidUniform {
                field: "progress",
                reason: format!("value {} must be finite and within [0.0, 1.0]", self.progress),
            });
        }
        if !self.direction[0].is_finite() || !self.direction[1].is_finite() {
            return Err(ShaderError::InvalidUniform {
                field: "direction",
                reason: "direction components must be finite".to_string(),
            });
        }
        if !self.intensity.is_finite() || self.intensity < 0.0 {
            return Err(ShaderError::InvalidUniform {
                field: "intensity",
                reason: format!("value {} must be finite and >= 0.0", self.intensity),
            });
        }
        if !self.feather.is_finite() || self.feather < 0.0 {
            return Err(ShaderError::InvalidUniform {
                field: "feather",
                reason: format!("value {} must be finite and >= 0.0", self.feather),
            });
        }
        if !self.aspect.is_finite() || self.aspect <= 0.0 {
            return Err(ShaderError::InvalidUniform {
                field: "aspect",
                reason: format!("value {} must be finite and > 0.0", self.aspect),
            });
        }
        Ok(())
    }
}

/// Deterministic CPU reference evaluator for all 4 linear-light GPU transitions.
///
/// Expects tightly packed `width * height * 4` RGBA8 byte slices for `frame_a` and `frame_b`.
/// Guarantees exact endpoint identity: `progress == 0.0` returns `frame_a` verbatim,
/// and `progress == 1.0` returns `frame_b` verbatim.
pub fn eval_transition_rgba8(
    kind: TransitionKind,
    frame_a: &[u8],
    frame_b: &[u8],
    width: u32,
    height: u32,
    uniforms: &TransitionUniforms,
) -> ShaderResult<Vec<u8>> {
    uniforms.validate()?;
    if width == 0 || height == 0 {
        return Err(ShaderError::InvalidBuffer {
            reason: format!("frame dimensions {width}x{height} must be non-zero"),
        });
    }
    let expected_len = (width as usize)
        .checked_mul(height as usize)
        .and_then(|px| px.checked_mul(4))
        .ok_or_else(|| ShaderError::InvalidBuffer {
            reason: "frame dimensions overflow byte length".to_string(),
        })?;
    if frame_a.len() != expected_len || frame_b.len() != expected_len {
        return Err(ShaderError::InvalidBuffer {
            reason: format!(
                "expected {expected_len} RGBA8 bytes for {width}x{height}, got A={} and B={}",
                frame_a.len(),
                frame_b.len()
            ),
        });
    }

    if uniforms.progress == 0.0 {
        return Ok(frame_a.to_vec());
    }
    if uniforms.progress == 1.0 {
        return Ok(frame_b.to_vec());
    }

    let mut out = vec![0_u8; expected_len];
    let w_f = width as f32;
    let h_f = height as f32;

    for y in 0..height {
        for x in 0..width {
            let idx = ((y as usize) * (width as usize) + (x as usize)) * 4;
            let uv = [(x as f32 + 0.5) / w_f, (y as f32 + 0.5) / h_f];
            let rgba = match kind {
                TransitionKind::Crossfade => {
                    let a = load_srgb_rgba(frame_a, idx);
                    let b = load_srgb_rgba(frame_b, idx);
                    mix_linear_srgb(a, b, uniforms.progress)
                }
                TransitionKind::DirectionalWipe => {
                    let a = load_srgb_rgba(frame_a, idx);
                    let b = load_srgb_rgba(frame_b, idx);
                    let dir = safe_direction(uniforms.direction);
                    let cx = uv[0] - 0.5;
                    let cy = uv[1] - 0.5;
                    let max_proj = (0.5 * (dir[0].abs() + dir[1].abs())).max(1e-5);
                    let proj = ((cx * dir[0] + cy * dir[1]) / max_proj) * 0.5 + 0.5;
                    let f = uniforms.feather.max(1e-4);
                    let edge = uniforms.progress * (1.0 + f) - 0.5 * f;
                    let mask = 1.0 - smoothstep(edge - 0.5 * f, edge + 0.5 * f, proj);
                    mix_linear_srgb(a, b, mask)
                }
                TransitionKind::ZoomBlur => {
                    let delta = [uv[0] - 0.5, uv[1] - 0.5];
                    let env = (uniforms.progress * PI).sin();
                    let strength = uniforms.intensity.clamp(0.0, 2.0) * 0.15 * env;
                    let mut acc_a = [0.0_f32; 4];
                    let mut acc_b = [0.0_f32; 4];
                    for i in 0..9 {
                        let k = (i as f32) / 8.0;
                        let uv_a = [uv[0] - delta[0] * k * strength, uv[1] - delta[1] * k * strength];
                        let uv_b = [uv[0] + delta[0] * k * strength, uv[1] + delta[1] * k * strength];
                        let sa = sample_linear_bilinear(frame_a, width, height, uv_a);
                        let sb = sample_linear_bilinear(frame_b, width, height, uv_b);
                        for c in 0..4 {
                            acc_a[c] += sa[c];
                            acc_b[c] += sb[c];
                        }
                    }
                    let blend = smoothstep(0.0, 1.0, uniforms.progress);
                    let mixed = [
                        lerp(acc_a[0] / 9.0, acc_b[0] / 9.0, blend),
                        lerp(acc_a[1] / 9.0, acc_b[1] / 9.0, blend),
                        lerp(acc_a[2] / 9.0, acc_b[2] / 9.0, blend),
                        lerp(acc_a[3] / 9.0, acc_b[3] / 9.0, blend),
                    ];
                    [
                        linear_to_srgb_channel(mixed[0]),
                        linear_to_srgb_channel(mixed[1]),
                        linear_to_srgb_channel(mixed[2]),
                        mixed[3].clamp(0.0, 1.0),
                    ]
                }
                TransitionKind::WhipPan => {
                    let dir = safe_direction(uniforms.direction);
                    let t = uniforms.progress;
                    let env = (t * PI).sin();
                    let blur_span = uniforms.intensity.clamp(0.0, 2.0) * 0.08 * env;
                    let mut acc_a = [0.0_f32; 4];
                    let mut acc_b = [0.0_f32; 4];
                    for i in 0..9 {
                        let tap = (i as f32) / 8.0 - 0.5;
                        let ox = dir[0] * tap * blur_span;
                        let oy = dir[1] * tap * blur_span;
                        let uv_a = [uv[0] + dir[0] * t + ox, uv[1] + dir[1] * t + oy];
                        let uv_b = [
                            uv[0] - dir[0] * (1.0 - t) + ox,
                            uv[1] - dir[1] * (1.0 - t) + oy,
                        ];
                        let sa = sample_linear_bilinear(frame_a, width, height, uv_a);
                        let sb = sample_linear_bilinear(frame_b, width, height, uv_b);
                        for c in 0..4 {
                            acc_a[c] += sa[c];
                            acc_b[c] += sb[c];
                        }
                    }
                    let blend = smoothstep(0.0, 1.0, t);
                    let mixed = [
                        lerp(acc_a[0] / 9.0, acc_b[0] / 9.0, blend),
                        lerp(acc_a[1] / 9.0, acc_b[1] / 9.0, blend),
                        lerp(acc_a[2] / 9.0, acc_b[2] / 9.0, blend),
                        lerp(acc_a[3] / 9.0, acc_b[3] / 9.0, blend),
                    ];
                    [
                        linear_to_srgb_channel(mixed[0]),
                        linear_to_srgb_channel(mixed[1]),
                        linear_to_srgb_channel(mixed[2]),
                        mixed[3].clamp(0.0, 1.0),
                    ]
                }
            };

            for c in 0..4 {
                out[idx + c] = (rgba[c].clamp(0.0, 1.0) * 255.0).round() as u8;
            }
        }
    }

    Ok(out)
}

#[inline]
fn srgb_to_linear_channel(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

#[inline]
fn linear_to_srgb_channel(c: f32) -> f32 {
    let x = c.clamp(0.0, 1.0);
    if x <= 0.003_130_8 {
        x * 12.92
    } else {
        1.055 * x.powf(1.0 / 2.4) - 0.055
    }
}

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn safe_direction(dir: [f32; 2]) -> [f32; 2] {
    let len = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt();
    if len <= 1e-6 {
        [1.0, 0.0]
    } else {
        [dir[0] / len, dir[1] / len]
    }
}

#[inline]
fn load_srgb_rgba(buf: &[u8], idx: usize) -> [f32; 4] {
    [
        f32::from(buf[idx]) / 255.0,
        f32::from(buf[idx + 1]) / 255.0,
        f32::from(buf[idx + 2]) / 255.0,
        f32::from(buf[idx + 3]) / 255.0,
    ]
}

#[inline]
fn load_linear_rgba(buf: &[u8], width: u32, x: u32, y: u32) -> [f32; 4] {
    let idx = ((y as usize) * (width as usize) + (x as usize)) * 4;
    let s = load_srgb_rgba(buf, idx);
    [
        srgb_to_linear_channel(s[0]),
        srgb_to_linear_channel(s[1]),
        srgb_to_linear_channel(s[2]),
        s[3],
    ]
}

#[inline]
fn mix_linear_srgb(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    let r = lerp(srgb_to_linear_channel(a[0]), srgb_to_linear_channel(b[0]), t);
    let g = lerp(srgb_to_linear_channel(a[1]), srgb_to_linear_channel(b[1]), t);
    let bl = lerp(srgb_to_linear_channel(a[2]), srgb_to_linear_channel(b[2]), t);
    [
        linear_to_srgb_channel(r),
        linear_to_srgb_channel(g),
        linear_to_srgb_channel(bl),
        lerp(a[3], b[3], t).clamp(0.0, 1.0),
    ]
}

fn sample_linear_bilinear(buf: &[u8], width: u32, height: u32, uv: [f32; 2]) -> [f32; 4] {
    let u = uv[0].clamp(0.0, 1.0);
    let v = uv[1].clamp(0.0, 1.0);
    let fx = u * (width as f32) - 0.5;
    let fy = v * (height as f32) - 0.5;
    let max_x = (width as i32) - 1;
    let max_y = (height as i32) - 1;

    let x0 = (fx.floor() as i32).clamp(0, max_x) as u32;
    let y0 = (fy.floor() as i32).clamp(0, max_y) as u32;
    let x1 = ((x0 as i32) + 1).clamp(0, max_x) as u32;
    let y1 = ((y0 as i32) + 1).clamp(0, max_y) as u32;

    let tx = (fx - fx.floor()).clamp(0.0, 1.0);
    let ty = (fy - fy.floor()).clamp(0.0, 1.0);

    let l00 = load_linear_rgba(buf, width, x0, y0);
    let l10 = load_linear_rgba(buf, width, x1, y0);
    let l01 = load_linear_rgba(buf, width, x0, y1);
    let l11 = load_linear_rgba(buf, width, x1, y1);

    let mut out = [0.0_f32; 4];
    for c in 0..4 {
        let top = lerp(l00[c], l10[c], tx);
        let bot = lerp(l01[c], l11[c], tx);
        out[c] = lerp(top, bot, ty);
    }
    out
}
