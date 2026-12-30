// SPDX-License-Identifier: Apache-2.0

//! Film halation, Brown-Conrady lens distortion with focus breathing, lateral
//! chromatic aberration, and deterministic PCG exposure-weighted grain (`M39.1`).

use serde::{Deserialize, Serialize};

use crate::error::{ShaderError, ShaderResult};
use crate::registry::validate_wgsl_source;

/// Embedded WebGPU WGSL source for the film halation + optics pass.
pub const FILM_HALATION_OPTICS_WGSL: &str = include_str!("wgsl/film_halation_optics.wgsl");

/// Configuration for [`apply_film_halation_optics_rgba8`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FilmHalationOpticsConfig {
    /// Radial distortion coefficient `k1`.
    pub k1: f32,
    /// Radial distortion coefficient `k2`.
    pub k2: f32,
    /// Radial distortion coefficient `k3`.
    pub k3: f32,
    /// Tangential distortion coefficient `p1`.
    pub p1: f32,
    /// Tangential distortion coefficient `p2`.
    pub p2: f32,
    /// Normalized focus distance `[0.0, 1.0]` used for focus breathing.
    pub focus_distance_01: f32,
    /// Focus breathing scaling coefficient.
    pub breathing_beta: f32,
    /// Lateral chromatic aberration strength (red/blue radial split).
    pub ca_strength: f32,
    /// Linear luminance threshold above which halation triggers.
    pub halation_threshold: f32,
    /// Linear halation scatter intensity multiplier.
    pub halation_strength: f32,
    /// Maximum per-pixel linear luminance excess allowed into the halation bloom.
    pub halation_max_excess: f32,
    /// Film grain amplitude in linear light.
    pub grain_amp: f32,
    /// Deterministic frame seed for the PCG integer hash grain generator.
    pub frame_seed: u32,
    /// Explicit `0-LSB` bypass flag.
    pub bypass: bool,
}

impl Default for FilmHalationOpticsConfig {
    fn default() -> Self {
        Self {
            k1: 0.0,
            k2: 0.0,
            k3: 0.0,
            p1: 0.0,
            p2: 0.0,
            focus_distance_01: 0.5,
            breathing_beta: 0.0,
            ca_strength: 0.0,
            halation_threshold: 0.75,
            halation_strength: 0.0,
            halation_max_excess: 1.0,
            grain_amp: 0.0,
            frame_seed: 0,
            bypass: false,
        }
    }
}

/// Validates [`FILM_HALATION_OPTICS_WGSL`] with `naga`'s WGSL parser and validator.
pub fn validate_film_halation_optics_wgsl() -> ShaderResult<()> {
    validate_wgsl_source("film_halation_optics", FILM_HALATION_OPTICS_WGSL)?;
    Ok(())
}

/// Verifies that the radial Brown-Conrady polynomial `r * (1 + k1*r^2 + k2*r^4 + k3*r^6)`
/// is strictly monotonically increasing on `[0, max_r]` by checking
/// `f'(r) = 1 + 3*k1*r^2 + 5*k2*r^4 + 7*k3*r^6 > 0`.
pub fn check_brown_conrady_monotonic(k1: f32, k2: f32, k3: f32, max_r: f32) -> bool {
    if !k1.is_finite() || !k2.is_finite() || !k3.is_finite() || !max_r.is_finite() || max_r <= 0.0 {
        return false;
    }
    const SAMPLES: usize = 64;
    for i in 0..=SAMPLES {
        let r = max_r * (i as f32) / (SAMPLES as f32);
        let r2 = r * r;
        let r4 = r2 * r2;
        let r6 = r4 * r2;
        let deriv = 1.0 + 3.0 * k1 * r2 + 5.0 * k2 * r4 + 7.0 * k3 * r6;
        if !deriv.is_finite() || deriv <= 0.0 {
            return false;
        }
    }
    true
}

fn srgb_to_linear_u8(v: u8) -> f32 {
    let x = f32::from(v) / 255.0;
    if x <= 0.04045 {
        x / 12.92
    } else {
        ((x + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb_u8(c: f32) -> u8 {
    let x = c.clamp(0.0, 1.0);
    let srgb = if x <= 0.003_130_8 {
        x * 12.92
    } else {
        1.055 * x.powf(1.0 / 2.4) - 0.055
    };
    (srgb * 255.0).round().clamp(0.0, 255.0) as u8
}

fn pcg_hash(input: u32) -> u32 {
    let state = input.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let shift = (state >> 28).wrapping_add(4);
    let word = ((state >> shift) ^ state).wrapping_mul(277_803_737);
    (word >> 22) ^ word
}

fn pcg_signed_noise(px: u32, py: u32, seed: u32) -> f32 {
    let h = pcg_hash(px ^ pcg_hash(py ^ pcg_hash(seed)));
    (h as f32 / u32::MAX as f32) * 2.0 - 1.0
}

fn validate_config(cfg: &FilmHalationOpticsConfig) -> ShaderResult<()> {
    let checks: &[(&'static str, f32)] = &[
        ("k1", cfg.k1),
        ("k2", cfg.k2),
        ("k3", cfg.k3),
        ("p1", cfg.p1),
        ("p2", cfg.p2),
        ("focus_distance_01", cfg.focus_distance_01),
        ("breathing_beta", cfg.breathing_beta),
        ("ca_strength", cfg.ca_strength),
        ("halation_threshold", cfg.halation_threshold),
        ("halation_strength", cfg.halation_strength),
        ("halation_max_excess", cfg.halation_max_excess),
        ("grain_amp", cfg.grain_amp),
    ];
    for &(field, value) in checks {
        if !value.is_finite() {
            return Err(ShaderError::InvalidUniform {
                field,
                reason: "must be finite".into(),
            });
        }
    }
    if cfg.halation_strength < 0.0 {
        return Err(ShaderError::InvalidUniform {
            field: "halation_strength",
            reason: "must be >= 0.0".into(),
        });
    }
    if cfg.halation_max_excess < 0.0 {
        return Err(ShaderError::InvalidUniform {
            field: "halation_max_excess",
            reason: "must be >= 0.0".into(),
        });
    }
    if cfg.grain_amp < 0.0 {
        return Err(ShaderError::InvalidUniform {
            field: "grain_amp",
            reason: "must be >= 0.0".into(),
        });
    }
    if !check_brown_conrady_monotonic(cfg.k1, cfg.k2, cfg.k3, std::f32::consts::FRAC_1_SQRT_2) {
        return Err(ShaderError::InvalidUniform {
            field: "k1",
            reason: "Brown-Conrady radial polynomial is non-monotonic on [0, max_r]".into(),
        });
    }
    Ok(())
}

fn is_noop(cfg: &FilmHalationOpticsConfig) -> bool {
    cfg.bypass
        || (cfg.k1 == 0.0
            && cfg.k2 == 0.0
            && cfg.k3 == 0.0
            && cfg.p1 == 0.0
            && cfg.p2 == 0.0
            && cfg.breathing_beta == 0.0
            && cfg.ca_strength == 0.0
            && cfg.halation_strength == 0.0
            && cfg.grain_amp == 0.0)
}

fn sample_linear_channel(lin: &[[f32; 3]], width: usize, height: usize, u: f32, v: f32, ch: usize) -> f32 {
    let x = (u.clamp(0.0, 1.0) * width as f32 - 0.5).clamp(0.0, (width - 1) as f32);
    let y = (v.clamp(0.0, 1.0) * height as f32 - 0.5).clamp(0.0, (height - 1) as f32);
    let x0 = x.floor() as usize;
    let y0 = y.floor() as usize;
    let x1 = (x0 + 1).min(width - 1);
    let y1 = (y0 + 1).min(height - 1);
    let fx = x - x0 as f32;
    let fy = y - y0 as f32;

    let v00 = lin[y0 * width + x0][ch];
    let v10 = lin[y0 * width + x1][ch];
    let v01 = lin[y1 * width + x0][ch];
    let v11 = lin[y1 * width + x1][ch];

    let top = v00 * (1.0 - fx) + v10 * fx;
    let bot = v01 * (1.0 - fx) + v11 * fx;
    top * (1.0 - fy) + bot * fy
}

fn brown_conrady_uv(uv: [f32; 2], ca_scale: f32, cfg: &FilmHalationOpticsConfig) -> [f32; 2] {
    let breath = 1.0 + cfg.breathing_beta * (cfg.focus_distance_01 - 0.5);
    let px = (uv[0] - 0.5) * breath * ca_scale;
    let py = (uv[1] - 0.5) * breath * ca_scale;
    let r2 = px * px + py * py;
    let r4 = r2 * r2;
    let r6 = r4 * r2;
    let radial = 1.0 + cfg.k1 * r2 + cfg.k2 * r4 + cfg.k3 * r6;
    let tx = 2.0 * cfg.p1 * px * py + cfg.p2 * (r2 + 2.0 * px * px);
    let ty = cfg.p1 * (r2 + 2.0 * py * py) + 2.0 * cfg.p2 * px * py;
    [
        (0.5 + px * radial + tx).clamp(0.0, 1.0),
        (0.5 + py * radial + ty).clamp(0.0, 1.0),
    ]
}

fn build_halation_kernel() -> ([[f32; 5]; 5], f32) {
    let mut weights = [[0.0_f32; 5]; 5];
    let mut wsum = 0.0_f32;
    for (yi, dy) in (-2_isize..=2_isize).enumerate() {
        for (xi, dx) in (-2_isize..=2_isize).enumerate() {
            let dist2 = (dx * dx + dy * dy) as f32;
            let w = (-dist2 / 4.5).exp();
            weights[yi][xi] = w;
            wsum += w;
        }
    }
    (weights, wsum)
}

fn sample_halation_scatter(
    excess: &[f32],
    width: usize,
    height: usize,
    u: f32,
    v: f32,
    weights: &[[f32; 5]; 5],
    wsum: f32,
) -> [f32; 3] {
    let cx = (u.clamp(0.0, 1.0) * width as f32).floor() as isize;
    let cy = (v.clamp(0.0, 1.0) * height as f32).floor() as isize;
    let mut acc = 0.0_f32;

    for (yi, dy) in (-2_isize..=2_isize).enumerate() {
        let sy = (cy + dy * 2).clamp(0, (height - 1) as isize) as usize;
        let row = sy * width;
        for (xi, dx) in (-2_isize..=2_isize).enumerate() {
            let sx = (cx + dx * 2).clamp(0, (width - 1) as isize) as usize;
            acc += excess[row + sx] * weights[yi][xi];
        }
    }
    let scatter = acc / wsum.max(1e-6);
    [scatter * 1.0, scatter * 0.18, scatter * 0.02]
}

/// CPU linear-light reference oracle matching [`FILM_HALATION_OPTICS_WGSL`].
///
/// Fails closed if Brown-Conrady radial coefficients are non-monotonic on `[0, 1/sqrt(2)]`.
/// Returns a bit-exact copy of `src` (`0-LSB`) when `bypass` is `true` or all effects are zero.
pub fn apply_film_halation_optics_rgba8(
    src: &[u8],
    width: u32,
    height: u32,
    cfg: &FilmHalationOpticsConfig,
) -> ShaderResult<Vec<u8>> {
    if width == 0 || height == 0 || width > 8_192 || height > 8_192 {
        return Err(ShaderError::InvalidBuffer {
            reason: "width and height must be in 1..=8192".into(),
        });
    }
    let w = width as usize;
    let h = height as usize;
    let expected = w
        .checked_mul(h)
        .and_then(|px| px.checked_mul(4))
        .ok_or_else(|| ShaderError::InvalidBuffer {
            reason: "dimensions overflow RGBA8 buffer length".into(),
        })?;
    if src.len() != expected {
        return Err(ShaderError::InvalidBuffer {
            reason: format!("expected {expected} bytes for {width}x{height} RGBA8, got {}", src.len()),
        });
    }

    validate_config(cfg)?;
    if is_noop(cfg) {
        return Ok(src.to_vec());
    }

    let pixel_count = w * h;
    let mut lin = Vec::with_capacity(pixel_count);
    let mut excess = if cfg.halation_strength > 0.0 {
        Vec::with_capacity(pixel_count)
    } else {
        Vec::new()
    };

    let srgb_lut: [f32; 256] = std::array::from_fn(|v| srgb_to_linear_u8(v as u8));
    for i in 0..pixel_count {
        let base = i * 4;
        let rgb = [
            srgb_lut[usize::from(src[base])],
            srgb_lut[usize::from(src[base + 1])],
            srgb_lut[usize::from(src[base + 2])],
        ];
        if cfg.halation_strength > 0.0 {
            let luma = 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2];
            excess.push((luma - cfg.halation_threshold).clamp(0.0, cfg.halation_max_excess));
        }
        lin.push(rgb);
    }

    let inv_w = 1.0 / w as f32;
    let inv_h = 1.0 / h as f32;
    let ca_r = 1.0 + cfg.ca_strength;
    let ca_b = 1.0 - cfg.ca_strength;
    let (halation_weights, halation_wsum) = build_halation_kernel();

    let mut dst = vec![0_u8; expected];
    for y in 0..h {
        for x in 0..w {
            let uv = [(x as f32 + 0.5) * inv_w, (y as f32 + 0.5) * inv_h];
            let uv_r = brown_conrady_uv(uv, ca_r, cfg);
            let uv_g = brown_conrady_uv(uv, 1.0, cfg);
            let uv_b = brown_conrady_uv(uv, ca_b, cfg);

            let mut r = sample_linear_channel(&lin, w, h, uv_r[0], uv_r[1], 0);
            let mut g = sample_linear_channel(&lin, w, h, uv_g[0], uv_g[1], 1);
            let mut b = sample_linear_channel(&lin, w, h, uv_b[0], uv_b[1], 2);

            if cfg.halation_strength > 0.0 {
                let h_rgb = sample_halation_scatter(
                    &excess,
                    w,
                    h,
                    uv_g[0],
                    uv_g[1],
                    &halation_weights,
                    halation_wsum,
                );
                r += h_rgb[0] * cfg.halation_strength;
                g += h_rgb[1] * cfg.halation_strength;
                b += h_rgb[2] * cfg.halation_strength;
            }

            if cfg.grain_amp > 0.0 {
                let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
                let exposure_weight = (luma.max(0.0).sqrt() * (1.0 - 0.35 * luma)).clamp(0.15, 1.0);
                let grain = pcg_signed_noise(x as u32, y as u32, cfg.frame_seed)
                    * cfg.grain_amp
                    * exposure_weight;
                r += grain;
                g += grain;
                b += grain;
            }

            let idx = (y * w + x) * 4;
            dst[idx] = linear_to_srgb_u8(r);
            dst[idx + 1] = linear_to_srgb_u8(g);
            dst[idx + 2] = linear_to_srgb_u8(b);
            dst[idx + 3] = src[idx + 3];
        }
    }

    Ok(dst)
}
