// SPDX-License-Identifier: Apache-2.0

//! Motion-compensated variance-clipped temporal denoise and film-safe degrain (`M40.1`).
//!
//! Uses `f32` variance registers, `3x3` Salvi variance clipping, proxy SAD scene-cut
//! detection, edge-stopping bilateral fallback during cold-start (`N_t < 4`), bounded
//! film-grain residual preservation, and `0-LSB` bit-exact bypass.

use serde::{Deserialize, Serialize};

use crate::error::{ShaderError, ShaderResult};
use crate::registry::validate_wgsl_source;

/// Embedded WebGPU WGSL source for the temporal denoise compute shader.
pub const TEMPORAL_DENOISE_WGSL: &str = include_str!("wgsl/temporal_denoise.wgsl");

/// Maximum supported frame edge in pixels (`8192x8192` guard).
pub const MAX_TEMPORAL_DENOISE_DIM: u32 = 8_192;

/// Mobile VRAM budget ceiling in bytes (`64 MiB`).
pub const MOBILE_TEMPORAL_VRAM_CAP_BYTES: u64 = 64 * 1024 * 1024;

/// Configuration for [`apply_temporal_denoise_rgba8`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TemporalDenoiseConfig {
    /// Minimum temporal blend factor `alpha_min` in `[0.05, 1.0]`.
    pub alpha_min: f32,
    /// Variance-clipping radius `gamma_vc` in `[0.75, 1.5]`.
    pub gamma_vc: f32,
    /// Bounded high-pass film grain preservation gain in `[0.0, 1.0]`.
    pub grain_preserve: f32,
    /// Maximum per-channel grain residual clamp in `[0.0, 0.25]`.
    pub grain_clamp: f32,
    /// Spatial bilateral luma sigma in `[0.01, 0.5]`.
    pub spatial_sigma_l: f32,
    /// Normalized SAD threshold for automatic scene-cut history reset in `[0.05, 0.5]`.
    pub scene_cut_thresh: f32,
    /// Maximum accumulated frame history count `N_max` in `[1, 32]`.
    pub max_history: u32,
    /// Force history reset for this frame (e.g., on explicit cut).
    pub force_reset: bool,
    /// Explicit `0-LSB` bit-exact bypass flag.
    pub bypass: bool,
}

impl Default for TemporalDenoiseConfig {
    fn default() -> Self {
        Self {
            alpha_min: 0.08,
            gamma_vc: 1.0,
            grain_preserve: 0.15,
            grain_clamp: 0.04,
            spatial_sigma_l: 0.08,
            scene_cut_thresh: 0.20,
            max_history: 16,
            force_reset: false,
            bypass: false,
        }
    }
}

/// Telemetry returned by [`apply_temporal_denoise_rgba8`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TemporalDenoiseReport {
    /// Whether `0-LSB` bypass was active.
    pub bypassed: bool,
    /// Whether a scene-cut reset was triggered.
    pub scene_cut_reset: bool,
    /// Normalized frame-to-frame luminance SAD in `[0.0, 1.0]`.
    pub proxy_sad: f32,
    /// Estimated mobile VRAM footprint in bytes (`ping-pong rgba16f + rg16f + half-res MV`).
    pub vram_bytes: u64,
    /// Mean updated history length across processed pixels.
    pub mean_history_frames: f32,
}

impl TemporalDenoiseConfig {
    /// Validates all uniform parameters for finiteness and safe bounds.
    pub fn validate(&self) -> ShaderResult<()> {
        let check = |field: &'static str, v: f32, lo: f32, hi: f32| -> ShaderResult<()> {
            if !v.is_finite() || v < lo || v > hi {
                return Err(ShaderError::InvalidUniform {
                    field,
                    reason: format!("expected finite value in [{lo}, {hi}], got {v}"),
                });
            }
            Ok(())
        };
        check("alpha_min", self.alpha_min, 0.05, 1.0)?;
        check("gamma_vc", self.gamma_vc, 0.75, 1.5)?;
        check("grain_preserve", self.grain_preserve, 0.0, 1.0)?;
        check("grain_clamp", self.grain_clamp, 0.0, 0.25)?;
        check("spatial_sigma_l", self.spatial_sigma_l, 0.01, 0.5)?;
        check("scene_cut_thresh", self.scene_cut_thresh, 0.05, 0.5)?;
        if self.max_history == 0 || self.max_history > 32 {
            return Err(ShaderError::InvalidUniform {
                field: "max_history",
                reason: format!("expected max_history in 1..=32, got {}", self.max_history),
            });
        }
        Ok(())
    }
}

/// Computes the exact mobile VRAM footprint for temporal denoise buffers:
/// `2 * rgba16float (16 B/px)` + `rg16float moments (4 B/px)` + half-res `rg16float MV (1 B/px)` = `25 B/px`?
/// Specifically: `ping-pong rgba16f` (`2 * 8 = 16 B/px`) + `2 * rg16f moments` (`8 B/px`) + `half-res rg16f MV` (`1 B/px`) = `25 B/px` (`51.84 MiB` at `1920x1080`).
#[must_use]
pub fn temporal_denoise_vram_bytes(width: u32, height: u32) -> u64 {
    let pixels = u64::from(width).saturating_mul(u64::from(height));
    let ping_pong_history = pixels.saturating_mul(16);
    let moments = pixels.saturating_mul(8);
    let half_res_mv = pixels.saturating_mul(4) / 4;
    ping_pong_history
        .saturating_add(moments)
        .saturating_add(half_res_mv)
}

/// Validates the embedded `temporal_denoise.wgsl` shader with `naga`.
pub fn validate_temporal_denoise_wgsl() -> ShaderResult<()> {
    validate_wgsl_source("temporal_denoise", TEMPORAL_DENOISE_WGSL)
}

#[inline]
fn srgb_u8_to_linear(v: u8) -> f32 {
    let s = f32::from(v) / 255.0;
    if s <= 0.04045 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

#[inline]
fn linear_to_srgb_u8(l: f32) -> u8 {
    let c = if l.is_finite() {
        l.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let s = if c <= 0.0031308 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    };
    (s.clamp(0.0, 1.0) * 255.0).round() as u8
}

#[inline]
fn rec709_luma(rgb: [f32; 3]) -> f32 {
    0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]
}

fn validate_frame_dims(width: u32, height: u32, len: usize) -> ShaderResult<usize> {
    if width == 0 || height == 0 || width > MAX_TEMPORAL_DENOISE_DIM || height > MAX_TEMPORAL_DENOISE_DIM {
        return Err(ShaderError::InvalidBuffer {
            reason: format!(
                "dimensions {width}x{height} out of bounds 1..={MAX_TEMPORAL_DENOISE_DIM}"
            ),
        });
    }
    let pixels = usize::try_from(u64::from(width) * u64::from(height)).map_err(|_| {
        ShaderError::InvalidBuffer {
            reason: "pixel count overflow".to_owned(),
        }
    })?;
    let expected = pixels.checked_mul(4).ok_or_else(|| ShaderError::InvalidBuffer {
        reason: "RGBA byte length overflow".to_owned(),
    })?;
    if len != expected {
        return Err(ShaderError::InvalidBuffer {
            reason: format!("expected {expected} RGBA bytes, got {len}"),
        });
    }
    Ok(pixels)
}

/// Applies the CPU reference oracle for variance-clipped temporal denoise on an RGBA8 frame.
///
/// `prev_history_rgba` may be `None` on frame 0 (cold start). `history_counts` stores per-pixel
/// accumulated frame counts (`0..=max_history`) and is updated in place when provided.
pub fn apply_temporal_denoise_rgba8(
    curr_rgba: &[u8],
    prev_history_rgba: Option<&[u8]>,
    motion_vectors: Option<&[[f32; 2]]>,
    history_counts: &mut [u8],
    width: u32,
    height: u32,
    config: TemporalDenoiseConfig,
) -> ShaderResult<(Vec<u8>, TemporalDenoiseReport)> {
    config.validate()?;
    let pixels = validate_frame_dims(width, height, curr_rgba.len())?;
    if history_counts.len() != pixels {
        return Err(ShaderError::InvalidBuffer {
            reason: format!(
                "history_counts length {} != pixel count {pixels}",
                history_counts.len()
            ),
        });
    }
    if let Some(prev) = prev_history_rgba {
        validate_frame_dims(width, height, prev.len())?;
    }
    if let Some(mvs) = motion_vectors
        && mvs.len() != pixels
    {
        return Err(ShaderError::InvalidBuffer {
            reason: format!("motion_vectors length {} != pixel count {pixels}", mvs.len()),
        });
    }

    let vram_bytes = temporal_denoise_vram_bytes(width, height);
    if config.bypass || (config.alpha_min >= 1.0 && config.grain_preserve <= 0.0) {
        return Ok((
            curr_rgba.to_vec(),
            TemporalDenoiseReport {
                bypassed: true,
                scene_cut_reset: false,
                proxy_sad: 0.0,
                vram_bytes,
                mean_history_frames: 0.0,
            },
        ));
    }

    let srgb_lut: [f32; 256] = std::array::from_fn(|v| srgb_u8_to_linear(v as u8));
    let mut curr_lin = vec![[0.0_f32; 3]; pixels];
    let mut curr_luma = vec![0.0_f32; pixels];
    for i in 0..pixels {
        let base = i * 4;
        let px = [
            srgb_lut[usize::from(curr_rgba[base])],
            srgb_lut[usize::from(curr_rgba[base + 1])],
            srgb_lut[usize::from(curr_rgba[base + 2])],
        ];
        curr_lin[i] = px;
        curr_luma[i] = rec709_luma(px);
    }

    let prev_lin: Option<Vec<[f32; 3]>> = if config.force_reset {
        None
    } else {
        prev_history_rgba.map(|prev| {
            (0..pixels)
                .map(|i| {
                    let b = i * 4;
                    [
                        srgb_lut[usize::from(prev[b])],
                        srgb_lut[usize::from(prev[b + 1])],
                        srgb_lut[usize::from(prev[b + 2])],
                    ]
                })
                .collect()
        })
    };

    let proxy_sad = if let Some(ref prev) = prev_lin {
        let sum: f64 = curr_luma
            .iter()
            .zip(prev.iter())
            .map(|(&cl, p)| f64::from((cl - rec709_luma(*p)).abs()))
            .sum();
        (sum / pixels as f64) as f32
    } else if let Some(prev) = prev_history_rgba {
        let sum: f64 = curr_luma
            .iter()
            .enumerate()
            .map(|(i, &cl)| {
                let b = i * 4;
                let pl = rec709_luma([
                    srgb_lut[usize::from(prev[b])],
                    srgb_lut[usize::from(prev[b + 1])],
                    srgb_lut[usize::from(prev[b + 2])],
                ]);
                f64::from((cl - pl).abs())
            })
            .sum();
        (sum / pixels as f64) as f32
    } else {
        1.0
    };

    let scene_cut_reset =
        config.force_reset || prev_lin.is_none() || proxy_sad > config.scene_cut_thresh;

    let w = width as usize;
    let h = height as usize;
    let inv_sigma2 = 1.0 / (config.spatial_sigma_l * config.spatial_sigma_l).max(1e-4);
    let mut out = vec![0_u8; curr_rgba.len()];
    let mut hist_sum: u64 = 0;

    for y in 0..h {
        for x in 0..w {
            let idx = y * w + x;
            let c_curr = curr_lin[idx];
            let curr_l = curr_luma[idx];

            let mut m1 = [0.0_f32; 3];
            let mut m2 = [0.0_f32; 3];
            let mut sp = [0.0_f32; 3];
            let mut w_sum = 0.0_f32;

            for dy in -1_isize..=1 {
                let ny = (y as isize + dy).clamp(0, h as isize - 1) as usize;
                let row = ny * w;
                for dx in -1_isize..=1 {
                    let nx = (x as isize + dx).clamp(0, w as isize - 1) as usize;
                    let nidx = row + nx;
                    let n = curr_lin[nidx];
                    let dl = curr_luma[nidx] - curr_l;
                    let wt = (-0.5 * dl * dl * inv_sigma2).exp();
                    for ch in 0..3 {
                        m1[ch] += n[ch];
                        m2[ch] += n[ch] * n[ch];
                        sp[ch] += n[ch] * wt;
                    }
                    w_sum += wt;
                }
            }

            let mut c_min = [0.0_f32; 3];
            let mut c_max = [0.0_f32; 3];
            let mut bilateral = [0.0_f32; 3];
            for ch in 0..3 {
                let mean = m1[ch] / 9.0;
                let sigma = (m2[ch] / 9.0 - mean * mean).max(0.0).sqrt();
                c_min[ch] = mean - config.gamma_vc * sigma;
                c_max[ch] = mean + config.gamma_vc * sigma;
                bilateral[ch] = sp[ch] / w_sum.max(1e-4);
            }

            let mut accum = bilateral;
            let mut next_h = 1_u32;

            if !scene_cut_reset
                && let Some(ref prev) = prev_lin
            {
                    let mv = motion_vectors.map_or([0.0_f32, 0.0], |m| {
                        let v = m[idx];
                        if v[0].is_finite() && v[1].is_finite() {
                            v
                        } else {
                            [0.0, 0.0]
                        }
                    });
                    let px = (x as f32 - mv[0]).round() as isize;
                    let py = (y as f32 - mv[1]).round() as isize;
                    if px >= 0 && px < w as isize && py >= 0 && py < h as isize {
                        let pidx = py as usize * w + px as usize;
                        let prev_n = u32::from(history_counts[pidx]).min(config.max_history);
                        next_h = (prev_n + 1).min(config.max_history);
                        let alpha = (1.0 / next_h as f32).max(config.alpha_min);
                        let base_curr = if next_h >= 4 { c_curr } else { bilateral };
                        for ch in 0..3 {
                            let clipped = prev[pidx][ch].clamp(c_min[ch], c_max[ch]);
                            accum[ch] = clipped * (1.0 - alpha) + base_curr[ch] * alpha;
                        }
                    }
            }

            history_counts[idx] = next_h as u8;
            hist_sum += u64::from(next_h);

            let base = idx * 4;
            for ch in 0..3 {
                let residual = (c_curr[ch] - accum[ch]).clamp(-config.grain_clamp, config.grain_clamp);
                let final_c = (accum[ch] + config.grain_preserve * residual).clamp(0.0, 1.0);
                out[base + ch] = linear_to_srgb_u8(final_c);
            }
            out[base + 3] = curr_rgba[base + 3];
        }
    }

    Ok((
        out,
        TemporalDenoiseReport {
            bypassed: false,
            scene_cut_reset,
            proxy_sad,
            vram_bytes,
            mean_history_frames: hist_sum as f32 / pixels as f32,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wgsl_validates_and_1080p_vram_fits_mobile_cap() {
        assert!(validate_temporal_denoise_wgsl().is_ok());
        let vram_1080p = temporal_denoise_vram_bytes(1920, 1080);
        assert!(vram_1080p <= MOBILE_TEMPORAL_VRAM_CAP_BYTES);
        assert_eq!(vram_1080p, 51_840_000);
    }

    #[test]
    fn bypass_is_bit_exact_zero_lsb() {
        let frame = vec![17, 94, 213, 255, 200, 44, 12, 128, 3, 250, 127, 255, 88, 99, 111, 200];
        let mut hist = vec![0_u8; 4];
        let cfg = TemporalDenoiseConfig {
            bypass: true,
            ..TemporalDenoiseConfig::default()
        };
        let (out, rep) = apply_temporal_denoise_rgba8(&frame, None, None, &mut hist, 2, 2, cfg)
            .expect("bypass must succeed");
        assert!(rep.bypassed);
        assert_eq!(out, frame);
    }

    #[test]
    fn scene_cut_triggers_reset_and_rejects_bad_uniforms() {
        let dark = [10_u8, 10, 10, 255].repeat(16);
        let bright = [240_u8, 240, 240, 255].repeat(16);
        let mut hist = vec![8_u8; 16];
        let (_, rep) = apply_temporal_denoise_rgba8(
            &bright,
            Some(&dark),
            None,
            &mut hist,
            4,
            4,
            TemporalDenoiseConfig::default(),
        )
        .expect("scene cut frame");
        assert!(rep.scene_cut_reset);
        assert!((rep.mean_history_frames - 1.0).abs() < 1e-4);

        let bad = TemporalDenoiseConfig {
            gamma_vc: f32::NAN,
            ..TemporalDenoiseConfig::default()
        };
        assert!(bad.validate().is_err());
    }
}
