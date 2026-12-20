// SPDX-License-Identifier: Apache-2.0

//! Film emulation WGSL compute shader and deterministic CPU oracle:
//! radial chromatic aberration, red-channel highlight halation, deterministic
//! PCG hash procedural grain, and smoothstep vignette.

use serde::{Deserialize, Serialize};

use crate::error::{ShaderError, ShaderResult};
use crate::registry::validate_wgsl_source;

/// Minimum allowed halation luminance threshold.
pub const MIN_HALATION_THRESHOLD: f32 = 0.0;
/// Maximum allowed halation luminance threshold.
pub const MAX_HALATION_THRESHOLD: f32 = 1.0;
/// Minimum allowed halation intensity multiplier.
pub const MIN_HALATION_INTENSITY: f32 = 0.0;
/// Maximum allowed halation intensity multiplier.
pub const MAX_HALATION_INTENSITY: f32 = 2.0;
/// Minimum allowed halation radius in pixels.
pub const MIN_HALATION_RADIUS_PX: f32 = 0.0;
/// Maximum allowed halation radius in pixels.
pub const MAX_HALATION_RADIUS_PX: f32 = 64.0;
/// Minimum allowed procedural grain amount.
pub const MIN_GRAIN_AMOUNT: f32 = 0.0;
/// Maximum allowed procedural grain amount.
pub const MAX_GRAIN_AMOUNT: f32 = 1.0;
/// Minimum allowed procedural grain cell size in pixels.
pub const MIN_GRAIN_SIZE: f32 = 0.5;
/// Maximum allowed procedural grain cell size in pixels.
pub const MAX_GRAIN_SIZE: f32 = 16.0;
/// Minimum allowed vignette darkening strength.
pub const MIN_VIGNETTE_STRENGTH: f32 = 0.0;
/// Maximum allowed vignette darkening strength.
pub const MAX_VIGNETTE_STRENGTH: f32 = 1.0;
/// Minimum allowed vignette roundness (`0.0` = box, `1.0` = circular).
pub const MIN_VIGNETTE_ROUNDNESS: f32 = 0.0;
/// Maximum allowed vignette roundness (`0.0` = box, `1.0` = circular).
pub const MAX_VIGNETTE_ROUNDNESS: f32 = 1.0;
/// Minimum allowed vignette feather width.
pub const MIN_VIGNETTE_FEATHER: f32 = 0.01;
/// Maximum allowed vignette feather width.
pub const MAX_VIGNETTE_FEATHER: f32 = 1.0;
/// Minimum allowed radial chromatic aberration edge shift in pixels.
pub const MIN_CHROMATIC_ABERRATION_PX: f32 = 0.0;
/// Maximum allowed radial chromatic aberration edge shift in pixels.
pub const MAX_CHROMATIC_ABERRATION_PX: f32 = 16.0;

/// Embedded `8x8` WGSL compute shader source for film emulation.
pub const FILM_EMULATION_WGSL: &str = include_str!("wgsl/film_emulation.wgsl");

/// Validated uniform parameters for the film emulation WGSL and CPU oracle passes.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FilmEmulationUniforms {
    /// Luminance threshold above which highlights emit halation (`0.0..=1.0`).
    pub halation_threshold: f32,
    /// Additive red-biased halation glow intensity (`0.0..=2.0`).
    pub halation_intensity: f32,
    /// Sampling radius in pixels for the halation kernel (`0.0..=64.0`).
    pub halation_radius_px: f32,
    /// Procedural film grain amplitude (`0.0..=1.0`).
    pub grain_amount: f32,
    /// Procedural film grain cell size in pixels (`0.5..=16.0`).
    pub grain_size: f32,
    /// Deterministic PRNG seed for procedural film grain.
    pub grain_seed: u32,
    /// Vignette corner darkening strength (`0.0..=1.0`).
    pub vignette_strength: f32,
    /// Vignette shape blend from box (`0.0`) to circle (`1.0`).
    pub vignette_roundness: f32,
    /// Smoothstep transition feather width for vignette falloff (`0.01..=1.0`).
    pub vignette_feather: f32,
    /// Radial chromatic aberration shift in pixels at frame edge (`0.0..=16.0`).
    pub chromatic_aberration_px: f32,
}

impl Default for FilmEmulationUniforms {
    fn default() -> Self {
        Self {
            halation_threshold: 0.75,
            halation_intensity: 0.35,
            halation_radius_px: 4.0,
            grain_amount: 0.04,
            grain_size: 1.0,
            grain_seed: 1337,
            vignette_strength: 0.25,
            vignette_roundness: 1.0,
            vignette_feather: 0.55,
            chromatic_aberration_px: 0.75,
        }
    }
}

impl FilmEmulationUniforms {
    /// Validates that every floating-point uniform is finite and within its safe range.
    pub fn validate(&self) -> ShaderResult<()> {
        let checks = [
            ("halation_threshold", self.halation_threshold, MIN_HALATION_THRESHOLD, MAX_HALATION_THRESHOLD),
            ("halation_intensity", self.halation_intensity, MIN_HALATION_INTENSITY, MAX_HALATION_INTENSITY),
            ("halation_radius_px", self.halation_radius_px, MIN_HALATION_RADIUS_PX, MAX_HALATION_RADIUS_PX),
            ("grain_amount", self.grain_amount, MIN_GRAIN_AMOUNT, MAX_GRAIN_AMOUNT),
            ("grain_size", self.grain_size, MIN_GRAIN_SIZE, MAX_GRAIN_SIZE),
            ("vignette_strength", self.vignette_strength, MIN_VIGNETTE_STRENGTH, MAX_VIGNETTE_STRENGTH),
            ("vignette_roundness", self.vignette_roundness, MIN_VIGNETTE_ROUNDNESS, MAX_VIGNETTE_ROUNDNESS),
            ("vignette_feather", self.vignette_feather, MIN_VIGNETTE_FEATHER, MAX_VIGNETTE_FEATHER),
            ("chromatic_aberration_px", self.chromatic_aberration_px, MIN_CHROMATIC_ABERRATION_PX, MAX_CHROMATIC_ABERRATION_PX),
        ];
        for (field, value, min, max) in checks {
            validate_range(field, value, min, max)?;
        }
        Ok(())
    }
}

fn validate_range(field: &'static str, value: f32, min: f32, max: f32) -> ShaderResult<()> {
    if !value.is_finite() {
        return Err(ShaderError::InvalidUniform {
            field,
            reason: format!("expected finite value, got {value}"),
        });
    }
    if !(min..=max).contains(&value) {
        return Err(ShaderError::InvalidUniform {
            field,
            reason: format!("expected value in [{min}, {max}], got {value}"),
        });
    }
    Ok(())
}

/// Validates [`FILM_EMULATION_WGSL`] with `naga` against WebGPU baseline rules.
pub fn validate_film_emulation_wgsl() -> ShaderResult<()> {
    validate_wgsl_source("film_emulation", FILM_EMULATION_WGSL)
}

#[inline]
fn luma_bt709(rgb: [f32; 3]) -> f32 {
    0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]
}

#[inline]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let denom = (edge1 - edge0).max(1e-6);
    let t = ((x - edge0) / denom).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn pcg_hash(v: u32) -> u32 {
    let state = v.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let shift = (state >> 28).wrapping_add(4);
    let word = ((state >> shift) ^ state).wrapping_mul(277_803_737);
    (word >> 22) ^ word
}

#[inline]
fn grain_noise(x: u32, y: u32, grain_size: f32, seed: u32) -> f32 {
    let sz = grain_size.max(MIN_GRAIN_SIZE);
    let cx = ((x as f32) / sz).floor() as u32;
    let cy = ((y as f32) / sz).floor() as u32;
    let h0 = pcg_hash(cx ^ pcg_hash(cy ^ pcg_hash(seed)));
    (h0 as f32 / u32::MAX as f32) * 2.0 - 1.0
}

#[inline]
fn highlight_excess(rgb: [f32; 3], threshold: f32) -> f32 {
    let y = luma_bt709(rgb);
    (y - threshold).max(0.0) / (1.0 - threshold).max(0.0001)
}

#[inline]
fn load_px(rgba: &[u8], width: usize, height: usize, x: i32, y: i32) -> [f32; 4] {
    let cx = x.clamp(0, width.saturating_sub(1) as i32) as usize;
    let cy = y.clamp(0, height.saturating_sub(1) as i32) as usize;
    let idx = (cy * width + cx) * 4;
    let inv = 1.0 / 255.0;
    [
        rgba[idx] as f32 * inv,
        rgba[idx + 1] as f32 * inv,
        rgba[idx + 2] as f32 * inv,
        rgba[idx + 3] as f32 * inv,
    ]
}

fn sample_bilinear(rgba: &[u8], width: usize, height: usize, px: f32, py: f32) -> [f32; 4] {
    let max_x = width.saturating_sub(1) as f32;
    let max_y = height.saturating_sub(1) as f32;
    let cx = px.clamp(0.0, max_x);
    let cy = py.clamp(0.0, max_y);
    let x0 = cx.floor() as i32;
    let y0 = cy.floor() as i32;
    let fx = cx - x0 as f32;
    let fy = cy - y0 as f32;

    let c00 = load_px(rgba, width, height, x0, y0);
    let c10 = load_px(rgba, width, height, x0 + 1, y0);
    let c01 = load_px(rgba, width, height, x0, y0 + 1);
    let c11 = load_px(rgba, width, height, x0 + 1, y0 + 1);

    let mut out = [0.0_f32; 4];
    for i in 0..4 {
        let top = c00[i] + (c10[i] - c00[i]) * fx;
        let bot = c01[i] + (c11[i] - c01[i]) * fx;
        out[i] = top + (bot - top) * fy;
    }
    out
}

#[inline]
fn to_u8(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0 + 0.5).floor() as u8
}

/// Deterministic CPU oracle matching [`FILM_EMULATION_WGSL`] on packed RGBA8 pixels.
pub fn apply_film_emulation_rgba8(
    width: u32,
    height: u32,
    rgba: &[u8],
    uniforms: &FilmEmulationUniforms,
) -> ShaderResult<Vec<u8>> {
    uniforms.validate()?;
    if width == 0 || height == 0 {
        return Err(ShaderError::InvalidBuffer {
            reason: format!("image dimensions must be positive, got {width}x{height}"),
        });
    }
    let expected_len = (width as usize)
        .checked_mul(height as usize)
        .and_then(|px| px.checked_mul(4))
        .ok_or_else(|| ShaderError::InvalidBuffer {
            reason: format!("image buffer size overflow for {width}x{height}"),
        })?;
    if rgba.len() != expected_len {
        return Err(ShaderError::InvalidBuffer {
            reason: format!("expected {expected_len} bytes for {width}x{height} RGBA8, got {}", rgba.len()),
        });
    }

    let w = width as usize;
    let h = height as usize;
    let fw = width as f32;
    let fh = height as f32;
    let mut out = vec![0_u8; expected_len];

    for y in 0..h {
        for x in 0..w {
            let px = x as f32;
            let py = y as f32;
            let dx = (px + 0.5) / fw - 0.5;
            let dy = (py + 0.5) / fh - 0.5;

            // 1. Radial chromatic aberration (red shifted outward, blue inward).
            let ca_x = dx * (uniforms.chromatic_aberration_px * 2.0);
            let ca_y = dy * (uniforms.chromatic_aberration_px * 2.0);
            let r_s = sample_bilinear(rgba, w, h, px + ca_x, py + ca_y)[0];
            let g_s = load_px(rgba, w, h, x as i32, y as i32);
            let b_s = sample_bilinear(rgba, w, h, px - ca_x, py - ca_y)[2];
            let mut rgb = [r_s, g_s[1], b_s];

            // 2. Red-channel highlight halation (center + 8-direction ring kernel).
            if uniforms.halation_intensity > 0.0 && uniforms.halation_radius_px > 0.0 {
                let r = uniforms.halation_radius_px;
                let d = r * std::f32::consts::FRAC_1_SQRT_2;
                let mut glow = highlight_excess([g_s[0], g_s[1], g_s[2]], uniforms.halation_threshold) * 2.0;
                let mut w_sum = 2.0_f32;
                let dirs = [
                    (r, 0.0),
                    (-r, 0.0),
                    (0.0, r),
                    (0.0, -r),
                    (d, d),
                    (-d, d),
                    (d, -d),
                    (-d, -d),
                ];
                for (ox, oy) in dirs {
                    let tap = sample_bilinear(rgba, w, h, px + ox, py + oy);
                    glow += highlight_excess([tap[0], tap[1], tap[2]], uniforms.halation_threshold);
                    w_sum += 1.0;
                }
                let scaled = (glow / w_sum) * uniforms.halation_intensity;
                rgb[0] += scaled * 1.0;
                rgb[1] += scaled * 0.25;
                rgb[2] += scaled * 0.06;
            }

            // 3. Deterministic PCG hash procedural film grain.
            if uniforms.grain_amount > 0.0 {
                let g = grain_noise(x as u32, y as u32, uniforms.grain_size, uniforms.grain_seed);
                let y_cur = luma_bt709(rgb).clamp(0.0, 1.0);
                let midtone_weight = 1.0 - 0.5 * (2.0 * y_cur - 1.0).abs();
                let delta_g = g * uniforms.grain_amount * midtone_weight;
                rgb[0] += delta_g;
                rgb[1] += delta_g;
                rgb[2] += delta_g;
            }

            // 4. Smoothstep vignette with roundness & feather control.
            if uniforms.vignette_strength > 0.0 {
                let rx = dx.abs() * 2.0;
                let ry = dy.abs() * 2.0;
                let d_box = rx.max(ry);
                let d_circle = (rx * rx + ry * ry).sqrt();
                let roundness = uniforms.vignette_roundness.clamp(0.0, 1.0);
                let dist = d_box + (d_circle - d_box) * roundness;
                let feather = uniforms.vignette_feather.max(MIN_VIGNETTE_FEATHER);
                let inner = (1.0 - feather).clamp(0.0, 0.99);
                let vig = smoothstep(inner, inner + feather, dist);
                let gain = 1.0 - uniforms.vignette_strength.clamp(0.0, 1.0) * vig;
                rgb[0] *= gain;
                rgb[1] *= gain;
                rgb[2] *= gain;
            }

            let idx = (y * w + x) * 4;
            out[idx] = to_u8(rgb[0]);
            out[idx + 1] = to_u8(rgb[1]);
            out[idx + 2] = to_u8(rgb[2]);
            out[idx + 3] = to_u8(g_s[3]);
        }
    }

    Ok(out)
}
