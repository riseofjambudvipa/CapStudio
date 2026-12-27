// SPDX-License-Identifier: Apache-2.0

//! Audio-reactive WGSL shader pass & CPU oracle (`M38.2`) with strict `naga`
//! validation and guaranteed `0-LSB` bypass identity.

use serde::{Deserialize, Serialize};

use crate::error::{ShaderError, ShaderResult};
use crate::registry::validate_wgsl_source;

/// Embedded WebGPU WGSL source for the audio-reactive compute pass.
pub const REACTIVE_GRAPH_WGSL: &str = include_str!("wgsl/reactive_graph.wgsl");

/// GPU-aligned uniform payload for [`REACTIVE_GRAPH_WGSL`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ReactiveGraphUniforms {
    /// Scale multiplier `[0.5, 2.0]` (identity `1.0`).
    pub pulse_scale: f32,
    /// Glow boost `[0.0, 2.0]` (identity `0.0`).
    pub glow_intensity: f32,
    /// Horizontal RGB chroma shift `[0.0, 0.08]` (identity `0.0`).
    pub chroma_shift: f32,
    /// Hue rotation in radians `[-PI, PI]` (identity `0.0`).
    pub hue_rotate_rad: f32,
    /// Explicit bypass flag (`true` forces exact `0-LSB` identity).
    pub bypass: bool,
}

impl Default for ReactiveGraphUniforms {
    fn default() -> Self {
        Self {
            pulse_scale: 1.0,
            glow_intensity: 0.0,
            chroma_shift: 0.0,
            hue_rotate_rad: 0.0,
            bypass: true,
        }
    }
}

impl ReactiveGraphUniforms {
    /// Validates finite uniform bounds fail-closed.
    pub fn validate(&self) -> ShaderResult<()> {
        if !self.pulse_scale.is_finite() || !(0.5..=2.0).contains(&self.pulse_scale) {
            return Err(ShaderError::InvalidUniform {
                field: "pulse_scale",
                reason: "must be finite within [0.5, 2.0]".into(),
            });
        }
        if !self.glow_intensity.is_finite() || !(0.0..=2.0).contains(&self.glow_intensity) {
            return Err(ShaderError::InvalidUniform {
                field: "glow_intensity",
                reason: "must be finite within [0.0, 2.0]".into(),
            });
        }
        if !self.chroma_shift.is_finite() || !(0.0..=0.08).contains(&self.chroma_shift) {
            return Err(ShaderError::InvalidUniform {
                field: "chroma_shift",
                reason: "must be finite within [0.0, 0.08]".into(),
            });
        }
        let pi = std::f32::consts::PI;
        if !self.hue_rotate_rad.is_finite() || !(-pi..=pi).contains(&self.hue_rotate_rad) {
            return Err(ShaderError::InvalidUniform {
                field: "hue_rotate_rad",
                reason: "must be finite within [-PI, PI]".into(),
            });
        }
        Ok(())
    }

    /// Returns true if the uniforms represent a `0-LSB` no-op identity pass.
    #[must_use]
    pub fn is_identity(&self) -> bool {
        self.bypass
            || ((self.pulse_scale - 1.0).abs() < 1e-6
                && self.glow_intensity.abs() < 1e-6
                && self.chroma_shift.abs() < 1e-6
                && self.hue_rotate_rad.abs() < 1e-6)
    }
}

/// Telemetry returned by [`apply_reactive_graph_rgba8`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReactiveGraphReport {
    /// Whether `naga` validated `reactive_graph.wgsl` cleanly.
    pub wgsl_valid: bool,
    /// Whether the exact `0-LSB` bypass fast-path executed.
    pub bypassed: bool,
    /// Number of pixels modified from their input RGBA8 values.
    pub modified_pixels: usize,
}

/// Validates the embedded `reactive_graph.wgsl` compute shader via `naga`.
pub fn validate_reactive_graph_wgsl() -> ShaderResult<()> {
    validate_wgsl_source("reactive_graph", REACTIVE_GRAPH_WGSL)
}

/// Executes the deterministic CPU oracle for `reactive_graph.wgsl` over an RGBA8 buffer.
pub fn apply_reactive_graph_rgba8(
    rgba: &mut [u8],
    width: u32,
    height: u32,
    uniforms: &ReactiveGraphUniforms,
) -> ShaderResult<ReactiveGraphReport> {
    uniforms.validate()?;
    validate_reactive_graph_wgsl()?;

    if width == 0 || height == 0 || width > 8192 || height > 8192 {
        return Err(ShaderError::InvalidBuffer {
            reason: "dimensions must be in 1..=8192".into(),
        });
    }
    let expected = (width as usize)
        .saturating_mul(height as usize)
        .saturating_mul(4);
    if rgba.len() != expected {
        return Err(ShaderError::InvalidBuffer {
            reason: format!("expected {expected} RGBA8 bytes, got {}", rgba.len()),
        });
    }
    if uniforms.is_identity() {
        return Ok(ReactiveGraphReport {
            wgsl_valid: true,
            bypassed: true,
            modified_pixels: 0,
        });
    }

    let src = rgba.to_vec();
    let w = width as i32;
    let shift_px = (uniforms.chroma_shift * width as f32).round() as i32;
    let cos_a = uniforms.hue_rotate_rad.cos();
    let sin_a = uniforms.hue_rotate_rad.sin();
    let k = 0.57735027_f32;
    let glow_gain = 1.0 + uniforms.glow_intensity * 0.5;
    let mut modified_pixels = 0usize;

    for y in 0..height as i32 {
        for x in 0..w {
            let idx = ((y * w + x) as usize) * 4;
            let rx = (x + shift_px).clamp(0, w - 1);
            let bx = (x - shift_px).clamp(0, w - 1);
            let r = f32::from(src[((y * w + rx) as usize) * 4]) / 255.0;
            let g = f32::from(src[idx + 1]) / 255.0;
            let b = f32::from(src[((y * w + bx) as usize) * 4 + 2]) / 255.0;

            let dot_k = k * (r + g + b);
            let cr = k * (b - g);
            let cg = k * (r - b);
            let cb = k * (g - r);

            let rr = ((r * cos_a + cr * sin_a + k * dot_k * (1.0 - cos_a)).clamp(0.0, 1.0)
                * glow_gain)
                .clamp(0.0, 1.0);
            let gg = ((g * cos_a + cg * sin_a + k * dot_k * (1.0 - cos_a)).clamp(0.0, 1.0)
                * glow_gain)
                .clamp(0.0, 1.0);
            let bb = ((b * cos_a + cb * sin_a + k * dot_k * (1.0 - cos_a)).clamp(0.0, 1.0)
                * glow_gain)
                .clamp(0.0, 1.0);

            let nr = (rr * 255.0).round() as u8;
            let ng = (gg * 255.0).round() as u8;
            let nb = (bb * 255.0).round() as u8;
            if nr != src[idx] || ng != src[idx + 1] || nb != src[idx + 2] {
                modified_pixels += 1;
            }
            rgba[idx] = nr;
            rgba[idx + 1] = ng;
            rgba[idx + 2] = nb;
        }
    }

    Ok(ReactiveGraphReport {
        wgsl_valid: true,
        bypassed: false,
        modified_pixels,
    })
}
