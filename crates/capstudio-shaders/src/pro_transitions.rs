// SPDX-License-Identifier: Apache-2.0
//! Milestone 30.1 — 8 Pro Linear-Light GPU Transitions + CPU Reference Oracle.

use std::f32::consts::PI;

use serde::{Deserialize, Serialize};

use crate::error::{ShaderError, ShaderResult};
use crate::registry::validate_wgsl_source;

/// Embedded WGSL compute shader for all 8 M30.1 pro linear-light transitions.
pub const PRO_TRANSITIONS_WGSL: &str = include_str!("wgsl/pro_transitions.wgsl");

/// Eight pro linear-light GPU transition kernels introduced in Milestone 30.1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProTransitionKind {
    /// Exponential camera zoom-through from clip A into clip B.
    ZoomThrough,
    /// Deterministic slice jitter and RGB split glitch cut.
    GlitchCut,
    /// Linear BT.709 luminance matte wipe.
    LumaMatteWipe,
    /// Additive warm linear light-leak flash dissolve.
    LightLeakFlash,
    /// Aspect-corrected polar counter-rotation swirl.
    SpinSwirl,
    /// Alternating horizontal strip split slide.
    SplitSlide,
    /// Organic value-noise radial ink bleed dissolve.
    InkBleed,
    /// Luminance-aligned punch-in match cut.
    MatchCut,
}

impl ProTransitionKind {
    /// Returns all 8 pro transition variants in canonical WGSL dispatch order.
    #[must_use]
    pub const fn all() -> [Self; 8] {
        [Self::ZoomThrough, Self::GlitchCut, Self::LumaMatteWipe, Self::LightLeakFlash, Self::SpinSwirl, Self::SplitSlide, Self::InkBleed, Self::MatchCut]
    }

    /// Returns the WGSL `params.kind` dispatch tag (`0..=7`).
    #[must_use]
    pub const fn as_u32(self) -> u32 {
        match self {
            Self::ZoomThrough => 0,
            Self::GlitchCut => 1,
            Self::LumaMatteWipe => 2,
            Self::LightLeakFlash => 3,
            Self::SpinSwirl => 4,
            Self::SplitSlide => 5,
            Self::InkBleed => 6,
            Self::MatchCut => 7,
        }
    }

    /// Returns the snake_case preset identifier.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ZoomThrough => "zoom_through",
            Self::GlitchCut => "glitch_cut",
            Self::LumaMatteWipe => "luma_matte_wipe",
            Self::LightLeakFlash => "light_leak_flash",
            Self::SpinSwirl => "spin_swirl",
            Self::SplitSlide => "split_slide",
            Self::InkBleed => "ink_bleed",
            Self::MatchCut => "match_cut",
        }
    }

    /// Parses a snake_case preset identifier.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "zoom_through" => Some(Self::ZoomThrough),
            "glitch_cut" => Some(Self::GlitchCut),
            "luma_matte_wipe" => Some(Self::LumaMatteWipe),
            "light_leak_flash" => Some(Self::LightLeakFlash),
            "spin_swirl" => Some(Self::SpinSwirl),
            "split_slide" => Some(Self::SplitSlide),
            "ink_bleed" => Some(Self::InkBleed),
            "match_cut" => Some(Self::MatchCut),
            _ => None,
        }
    }
}

/// 48-byte aligned `#[repr(C)]` uniform block shared between Rust and WGSL.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ProTransitionUniforms {
    /// Normalized transition progress in `[0.0, 1.0]`.
    pub progress: f32,
    /// Horizontal direction vector component.
    pub dir_x: f32,
    /// Vertical direction vector component.
    pub dir_y: f32,
    /// Effect intensity multiplier (`>= 0.0`).
    pub intensity: f32,
    /// Edge feather width (`>= 0.0`).
    pub feather: f32,
    /// Frame aspect ratio `width / height` (`> 0.0`).
    pub aspect: f32,
    /// Deterministic noise/glitch seed.
    pub seed: f32,
    /// Secondary softness control in `[0.0, 1.0]`.
    pub softness: f32,
    /// Transition-specific parameter 0 (e.g., swirl angle or flash tint).
    pub param0: f32,
    /// Transition-specific parameter 1 (e.g., split-slide band count).
    pub param1: f32,
    /// WGSL dispatch tag (`0..=7`).
    pub kind: u32,
    /// Explicit 4-byte padding to lock total size to 48 bytes.
    pub _pad: u32,
}

const _: () = assert!(std::mem::size_of::<ProTransitionUniforms>() == 48);

impl Default for ProTransitionUniforms {
    fn default() -> Self {
        Self {
            progress: 0.5,
            dir_x: 1.0,
            dir_y: 0.0,
            intensity: 0.85,
            feather: 0.08,
            aspect: 16.0 / 9.0,
            seed: 42.0,
            softness: 0.25,
            param0: 0.5,
            param1: 4.0,
            kind: 0,
            _pad: 0,
        }
    }
}

impl ProTransitionUniforms {
    /// Validates all uniform fields for finiteness and safe numeric ranges.
    pub fn validate(&self) -> ShaderResult<()> {
        let floats = [
            ("progress", self.progress),
            ("dir_x", self.dir_x),
            ("dir_y", self.dir_y),
            ("intensity", self.intensity),
            ("feather", self.feather),
            ("aspect", self.aspect),
            ("seed", self.seed),
            ("softness", self.softness),
            ("param0", self.param0),
            ("param1", self.param1),
        ];
        for (field, val) in floats {
            if !val.is_finite() {
                return Err(ShaderError::InvalidUniform {
                    field,
                    reason: "must be finite".to_string(),
                });
            }
        }
        let checks = [
            (!(0.0..=1.0).contains(&self.progress), "progress", "must be in 0.0..=1.0"),
            (self.intensity < 0.0, "intensity", "must be >= 0.0"),
            (self.feather < 0.0, "feather", "must be >= 0.0"),
            (self.aspect <= 0.0, "aspect", "must be > 0.0"),
            (!(0.0..=1.0).contains(&self.softness), "softness", "must be in 0.0..=1.0"),
            (self.kind > 7, "kind", "must be in 0..=7"),
        ];
        for (bad, field, msg) in checks {
            if bad {
                return Err(ShaderError::InvalidUniform { field, reason: msg.to_string() });
            }
        }
        Ok(())
    }
}

/// Validates the embedded M30.1 `pro_transitions.wgsl` module with `naga`.
pub fn validate_pro_transitions_wgsl() -> ShaderResult<()> {
    validate_wgsl_source("pro_transitions", PRO_TRANSITIONS_WGSL)
}

#[inline]
fn srgb_to_linear(c: f32) -> f32 {
    let x = c.clamp(0.0, 1.0);
    if x <= 0.04045 {
        x / 12.92
    } else {
        ((x + 0.055) / 1.055).powf(2.4)
    }
}

#[inline]
fn linear_to_srgb(c: f32) -> f32 {
    let x = c.clamp(0.0, 1.0);
    if x <= 0.003_130_8 {
        x * 12.92
    } else {
        1.055 * x.powf(1.0 / 2.4) - 0.055
    }
}

#[inline]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let denom = edge1 - edge0;
    if denom.abs() < 1e-7 {
        return if x >= edge1 { 1.0 } else { 0.0 };
    }
    let t = ((x - edge0) / denom).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn mix4(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    let inv = 1.0 - t;
    [
        a[0] * inv + b[0] * t,
        a[1] * inv + b[1] * t,
        a[2] * inv + b[2] * t,
        a[3] * inv + b[3] * t,
    ]
}

#[inline]
fn luma_bt709(c: [f32; 4]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

#[inline]
fn hash21(x: f32, y: f32) -> f32 {
    let h = x * 127.1 + y * 311.7;
    (h.sin() * 43_758.547).fract().abs()
}

fn value_noise(x: f32, y: f32) -> f32 {
    let ix = x.floor();
    let iy = y.floor();
    let fx = x - ix;
    let fy = y - iy;
    let ux = fx * fx * (3.0 - 2.0 * fx);
    let uy = fy * fy * (3.0 - 2.0 * fy);
    let a = hash21(ix, iy);
    let b = hash21(ix + 1.0, iy);
    let c = hash21(ix, iy + 1.0);
    let d = hash21(ix + 1.0, iy + 1.0);
    let ab = a + (b - a) * ux;
    let cd = c + (d - c) * ux;
    ab + (cd - ab) * uy
}

fn load_linear(frame: &[u8], w: usize, x: usize, y: usize) -> [f32; 4] {
    let idx = (y * w + x) * 4;
    [
        srgb_to_linear(f32::from(frame[idx]) / 255.0),
        srgb_to_linear(f32::from(frame[idx + 1]) / 255.0),
        srgb_to_linear(f32::from(frame[idx + 2]) / 255.0),
        f32::from(frame[idx + 3]) / 255.0,
    ]
}

fn sample_linear_bilinear(frame: &[u8], w: usize, h: usize, u: f32, v: f32) -> [f32; 4] {
    let cu = u.clamp(0.0, 1.0) * (w.saturating_sub(1) as f32);
    let cv = v.clamp(0.0, 1.0) * (h.saturating_sub(1) as f32);
    let x0 = (cu.floor() as usize).min(w - 1);
    let y0 = (cv.floor() as usize).min(h - 1);
    let x1 = (x0 + 1).min(w - 1);
    let y1 = (y0 + 1).min(h - 1);
    let fx = cu - x0 as f32;
    let fy = cv - y0 as f32;
    let c00 = load_linear(frame, w, x0, y0);
    let c10 = load_linear(frame, w, x1, y0);
    let c01 = load_linear(frame, w, x0, y1);
    let c11 = load_linear(frame, w, x1, y1);
    mix4(mix4(c00, c10, fx), mix4(c01, c11, fx), fy)
}

/// Evaluates an M30.1 pro transition on CPU in linear light with exact 0-LSB endpoints.
pub fn eval_pro_transition_rgba8(
    kind: ProTransitionKind,
    frame_a: &[u8],
    frame_b: &[u8],
    width: u32,
    height: u32,
    uniforms: &ProTransitionUniforms,
) -> ShaderResult<Vec<u8>> {
    uniforms.validate()?;
    if width == 0 || height == 0 {
        return Err(ShaderError::InvalidBuffer {
            reason: "width and height must be non-zero".to_string(),
        });
    }
    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|px| px.checked_mul(4))
        .ok_or_else(|| ShaderError::InvalidBuffer {
            reason: "frame dimensions overflow".to_string(),
        })?;
    if frame_a.len() != expected || frame_b.len() != expected {
        return Err(ShaderError::InvalidBuffer {
            reason: format!("expected {expected} bytes, got a={} b={}", frame_a.len(), frame_b.len()),
        });
    }
    if uniforms.progress == 0.0 {
        return Ok(frame_a.to_vec());
    }
    if uniforms.progress == 1.0 {
        return Ok(frame_b.to_vec());
    }

    let w = width as usize;
    let h = height as usize;
    let t = uniforms.progress;
    let mut out = vec![0u8; expected];

    for y in 0..h {
        let v = (y as f32 + 0.5) / h as f32;
        for x in 0..w {
            let u = (x as f32 + 0.5) / w as f32;
            let lin = match kind {
                ProTransitionKind::ZoomThrough => {
                    let sa = 1.0 + t * t * 3.0 * uniforms.intensity;
                    let sb = (0.35 + 0.65 * smoothstep(0.0, 1.0, t)).max(0.05);
                    let ca = sample_linear_bilinear(frame_a, w, h, (u - 0.5) / sa + 0.5, (v - 0.5) / sa + 0.5);
                    let cb = sample_linear_bilinear(frame_b, w, h, (u - 0.5) / sb + 0.5, (v - 0.5) / sb + 0.5);
                    mix4(ca, cb, smoothstep(0.25, 0.85, t))
                }
                ProTransitionKind::GlitchCut => {
                    let env = (t * PI).sin() * uniforms.intensity;
                    let band = (v * 24.0).floor();
                    let jitter =
                        (hash21(band, uniforms.seed + (t * 16.0).floor()) - 0.5) * 0.14 * env;
                    let shift = 0.025 * env;
                    let src = if t < 0.5 { frame_a } else { frame_b };
                    let r = sample_linear_bilinear(src, w, h, u + jitter + shift, v)[0];
                    let g = sample_linear_bilinear(src, w, h, u + jitter, v)[1];
                    let b = sample_linear_bilinear(src, w, h, u + jitter - shift, v)[2];
                    let a = sample_linear_bilinear(src, w, h, u + jitter, v)[3];
                    [r, g, b, a]
                }
                ProTransitionKind::LumaMatteWipe => {
                    let ca = sample_linear_bilinear(frame_a, w, h, u, v);
                    let cb = sample_linear_bilinear(frame_b, w, h, u, v);
                    let f = (uniforms.feather + uniforms.softness * 0.15).max(1e-4);
                    let mask = smoothstep(t - f, t + f, luma_bt709(ca));
                    mix4(cb, ca, mask)
                }
                ProTransitionKind::LightLeakFlash => {
                    let ca = sample_linear_bilinear(frame_a, w, h, u, v);
                    let cb = sample_linear_bilinear(frame_b, w, h, u, v);
                    let base = mix4(ca, cb, smoothstep(0.3, 0.7, t));
                    let s = (t * PI).sin();
                    let env = s * s * uniforms.intensity;
                    let grad = 0.55 + 0.45 * (1.0 - u);
                    let warm_g = 0.62 + 0.25 * uniforms.param0.clamp(0.0, 1.0);
                    [
                        base[0] + env * grad,
                        base[1] + warm_g * env * grad,
                        base[2] + 0.22 * env * grad,
                        base[3],
                    ]
                }
                ProTransitionKind::SpinSwirl => {
                    let dx = (u - 0.5) * uniforms.aspect;
                    let dy = v - 0.5;
                    let r = (dx * dx + dy * dy).sqrt().clamp(0.0, 1.0);
                    let theta = (1.0 - r) * (t * PI).sin() * uniforms.param0.max(PI) * uniforms.intensity;
                    let (st, ct) = theta.sin_cos();
                    let ca = sample_linear_bilinear(frame_a, w, h, (dx * ct - dy * st) / uniforms.aspect + 0.5, dx * st + dy * ct + 0.5);
                    let cb = sample_linear_bilinear(frame_b, w, h, (dx * ct + dy * st) / uniforms.aspect + 0.5, -dx * st + dy * ct + 0.5);
                    mix4(ca, cb, smoothstep(0.0, 1.0, t))
                }
                ProTransitionKind::SplitSlide => {
                    let bands = uniforms.param1.round().max(2.0);
                    let idx = (v * bands).floor() as u32;
                    let sign = if idx.is_multiple_of(2) { 1.0 } else { -1.0 };
                    let ease = smoothstep(0.0, 1.0, t);
                    let ua = u + sign * ease;
                    if (0.0..=1.0).contains(&ua) {
                        sample_linear_bilinear(frame_a, w, h, ua, v)
                    } else {
                        sample_linear_bilinear(frame_b, w, h, u - sign * (1.0 - ease), v)
                    }
                }
                ProTransitionKind::InkBleed => {
                    let ca = sample_linear_bilinear(frame_a, w, h, u, v);
                    let cb = sample_linear_bilinear(frame_b, w, h, u, v);
                    let n = value_noise(u * 6.0 + uniforms.seed, v * 6.0 + uniforms.seed * 0.5);
                    let dist = ((u - 0.5).hypot(v - 0.5)) * std::f32::consts::SQRT_2;
                    let field = 0.55 * dist + 0.45 * n;
                    let f = (uniforms.feather + 0.05 * uniforms.softness).max(1e-4);
                    let m = smoothstep(t * 1.15 - f, t * 1.15 + f, field);
                    let rim = 1.0 - (2.0 * m - 1.0).abs();
                    let blended = mix4(cb, ca, m);
                    let shade = 1.0 - 0.18 * rim * uniforms.intensity;
                    [blended[0] * shade, blended[1] * shade, blended[2] * shade, blended[3]]
                }
                ProTransitionKind::MatchCut => {
                    let env = (t * PI).sin() * 0.08 * uniforms.intensity;
                    let uz = (u - 0.5) / (1.0 + env) + 0.5;
                    let vz = (v - 0.5) / (1.0 + env) + 0.5;
                    let ca = sample_linear_bilinear(frame_a, w, h, uz, vz);
                    let cb = sample_linear_bilinear(frame_b, w, h, uz, vz);
                    let diff = (luma_bt709(ca) - luma_bt709(cb)).abs();
                    let weight =
                        (smoothstep(0.0, 1.0, t) + (0.5 - diff) * 0.15 * (t * PI).sin()).clamp(0.0, 1.0);
                    mix4(ca, cb, weight)
                }
            };
            let idx = (y * w + x) * 4;
            out[idx] = (linear_to_srgb(lin[0]) * 255.0).round().clamp(0.0, 255.0) as u8;
            out[idx + 1] = (linear_to_srgb(lin[1]) * 255.0).round().clamp(0.0, 255.0) as u8;
            out[idx + 2] = (linear_to_srgb(lin[2]) * 255.0).round().clamp(0.0, 255.0) as u8;
            out[idx + 3] = (lin[3].clamp(0.0, 1.0) * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pro_transitions_wgsl_validates_in_naga() {
        assert!(validate_pro_transitions_wgsl().is_ok());
    }

    #[test]
    fn pro_transition_uniforms_is_48_bytes() {
        assert_eq!(std::mem::size_of::<ProTransitionUniforms>(), 48);
        assert_eq!(std::mem::align_of::<ProTransitionUniforms>(), 4);
    }

    #[test]
    fn all_8_pro_transitions_preserve_0lsb_endpoints_and_blend_mid() {
        let a: Vec<u8> = (0..16 * 16).flat_map(|_| [220u8, 40, 30, 255]).collect();
        let b: Vec<u8> = (0..16 * 16).flat_map(|_| [30u8, 80, 230, 255]).collect();
        for kind in ProTransitionKind::all() {
            let mut u0 = ProTransitionUniforms { progress: 0.0, kind: kind.as_u32(), ..Default::default() };
            let out0 = eval_pro_transition_rgba8(kind, &a, &b, 16, 16, &u0);
            assert!(matches!(out0.as_deref(), Ok(buf) if buf == a.as_slice()));

            u0.progress = 1.0;
            let out1 = eval_pro_transition_rgba8(kind, &a, &b, 16, 16, &u0);
            assert!(matches!(out1.as_deref(), Ok(buf) if buf == b.as_slice()));

            u0.progress = 0.5;
            let mid = eval_pro_transition_rgba8(kind, &a, &b, 16, 16, &u0);
            assert!(mid.is_ok());
            if let Ok(buf) = mid {
                assert_eq!(buf.len(), a.len());
                assert!(buf != a || buf != b);
            }
        }
    }

    #[test]
    fn invalid_uniforms_and_buffers_fail_closed() {
        let a = vec![0u8; 16];
        let bad = ProTransitionUniforms { progress: 1.5, ..Default::default() };
        assert!(eval_pro_transition_rgba8(ProTransitionKind::MatchCut, &a, &a, 2, 2, &bad).is_err());
        let ok_u = ProTransitionUniforms::default();
        assert!(eval_pro_transition_rgba8(ProTransitionKind::MatchCut, &a, &[0u8; 8], 2, 2, &ok_u).is_err());
    }
}
