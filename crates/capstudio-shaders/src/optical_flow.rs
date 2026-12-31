// SPDX-License-Identifier: Apache-2.0

//! Clean-room Horn-Schunck variational optical flow (multi-level Gaussian pyramid +
//! Jacobi refinement) and bidirectional bilinear backward-warp slow-motion compositor
//! with photometric occlusion and scene-cut fallback to linear `FrameBlend`.

use serde::{Deserialize, Serialize};

use crate::error::{ShaderError, ShaderResult};
use crate::optical_flow_solver::{
    build_gaussian_pyramid, f32_to_u8, luma_rgb, mix_rgba, read_rgba_f32,
    refine_horn_schunck_level, rgba8_to_luma_f32, sample_bilinear_rgba, upsample_flow_2x,
};
use crate::registry::validate_wgsl_source;

/// Embedded WGSL compute shader for bidirectional optical-flow backward warp.
pub const OPTICAL_FLOW_WGSL: &str = include_str!("wgsl/optical_flow.wgsl");

/// Minimum allowed Horn-Schunck smoothness weight (`alpha >= 1.0` guards denominator).
pub const MIN_OPTICAL_FLOW_ALPHA: f32 = 1.0;
/// Maximum allowed Horn-Schunck smoothness weight.
pub const MAX_OPTICAL_FLOW_ALPHA: f32 = 50.0;
/// Minimum Jacobi iterations per pyramid level.
pub const MIN_OPTICAL_FLOW_ITERATIONS: u32 = 1;
/// Maximum Jacobi iterations per pyramid level.
pub const MAX_OPTICAL_FLOW_ITERATIONS: u32 = 64;
/// Minimum Gaussian pyramid levels.
pub const MIN_PYRAMID_LEVELS: u32 = 1;
/// Maximum Gaussian pyramid levels.
pub const MAX_PYRAMID_LEVELS: u32 = 3;
/// Maximum width or height supported by the CPU oracle.
pub const MAX_OPTICAL_FLOW_DIM: u32 = 2048;
/// Maximum preview width or height permitted over the FFI boundary.
pub const MAX_OPTICAL_FLOW_FFI_DIM: u32 = 256;
/// Maximum flow displacement magnitude in pixels.
pub const MAX_FLOW_MAGNITUDE_PX: f32 = 64.0;

/// Temporal interpolation mode for slow-motion frame synthesis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpticalFlowMode {
    /// Multi-level Horn-Schunck optical flow with bidirectional backward warp.
    OpticalFlow,
    /// Linear pixel cross-dissolve fallback `(1 - t) * A + t * B`.
    FrameBlend,
}

/// Configuration for clean-room Horn-Schunck optical flow and slow-motion synthesis.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct OpticalFlowConfig {
    /// Interpolation mode (`OpticalFlow` or `FrameBlend`).
    pub mode: OpticalFlowMode,
    /// Horn-Schunck smoothness regularization weight (`[1.0, 50.0]`).
    pub alpha: f32,
    /// Jacobi refinement iterations per pyramid level (`1..=64`).
    pub iterations: u32,
    /// Number of Gaussian pyramid levels (`1..=3`).
    pub pyramid_levels: u32,
    /// Normalized interpolation time `t` between frame A (`0.0`) and frame B (`1.0`).
    pub blend_t: f32,
    /// Photometric luma discrepancy above which pixels fall back to `FrameBlend` (`[0.01, 1.0]`).
    pub occlusion_threshold: f32,
    /// Global mean absolute luma delta above which a hard scene cut is declared (`[0.05, 1.0]`).
    pub scene_cut_threshold: f32,
    /// Clamp bound on estimated per-pixel flow displacement in pixels (`[1.0, 64.0]`).
    pub max_flow_px: f32,
}

impl Default for OpticalFlowConfig {
    fn default() -> Self {
        Self {
            mode: OpticalFlowMode::OpticalFlow,
            alpha: 12.0,
            iterations: 16,
            pyramid_levels: 3,
            blend_t: 0.5,
            occlusion_threshold: 0.25,
            scene_cut_threshold: 0.45,
            max_flow_px: 24.0,
        }
    }
}

impl OpticalFlowConfig {
    /// Validates all parameters fail-closed against NaN, Inf, and out-of-range values.
    pub fn validate(&self) -> ShaderResult<()> {
        validate_finite_range(
            "alpha",
            self.alpha,
            MIN_OPTICAL_FLOW_ALPHA,
            MAX_OPTICAL_FLOW_ALPHA,
        )?;
        if !(MIN_OPTICAL_FLOW_ITERATIONS..=MAX_OPTICAL_FLOW_ITERATIONS).contains(&self.iterations) {
            return Err(ShaderError::InvalidUniform {
                field: "iterations",
                reason: format!(
                    "iterations must be in {}..={}, got {}",
                    MIN_OPTICAL_FLOW_ITERATIONS, MAX_OPTICAL_FLOW_ITERATIONS, self.iterations
                ),
            });
        }
        if !(MIN_PYRAMID_LEVELS..=MAX_PYRAMID_LEVELS).contains(&self.pyramid_levels) {
            return Err(ShaderError::InvalidUniform {
                field: "pyramid_levels",
                reason: format!(
                    "pyramid_levels must be in {}..={}, got {}",
                    MIN_PYRAMID_LEVELS, MAX_PYRAMID_LEVELS, self.pyramid_levels
                ),
            });
        }
        validate_finite_range("blend_t", self.blend_t, 0.0, 1.0)?;
        validate_finite_range("occlusion_threshold", self.occlusion_threshold, 0.01, 1.0)?;
        validate_finite_range("scene_cut_threshold", self.scene_cut_threshold, 0.05, 1.0)?;
        validate_finite_range(
            "max_flow_px",
            self.max_flow_px,
            1.0,
            MAX_FLOW_MAGNITUDE_PX,
        )?;
        Ok(())
    }
}

/// Telemetry report emitted by [`interpolate_optical_flow_rgba8`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct OpticalFlowReport {
    /// Frame width in pixels.
    pub width: u32,
    /// Frame height in pixels.
    pub height: u32,
    /// Actual Gaussian pyramid levels executed (bounded by frame size).
    pub pyramid_levels_used: u32,
    /// Jacobi iterations executed per pyramid level.
    pub iterations: u32,
    /// Mean flow vector magnitude across the frame in pixels.
    pub mean_flow_px: f32,
    /// Maximum flow vector magnitude across the frame in pixels.
    pub max_flow_px: f32,
    /// Mean horizontal displacement `u` in pixels.
    pub mean_u_px: f32,
    /// Mean vertical displacement `v` in pixels.
    pub mean_v_px: f32,
    /// Fraction of pixels (`0.0..=1.0`) that fell back to `FrameBlend` due to occlusion.
    pub occluded_ratio: f32,
    /// True when global luma divergence triggered hard scene-cut fallback to `FrameBlend`.
    pub scene_cut_fallback: bool,
    /// Effective interpolation mode used for synthesis.
    pub effective_mode: OpticalFlowMode,
    /// Whether `OPTICAL_FLOW_WGSL` passed static `naga` validation.
    pub wgsl_validated: bool,
}

/// Complete output of optical-flow slow-motion frame synthesis.
#[derive(Debug, Clone, PartialEq)]
pub struct OpticalFlowOutput {
    /// Synthesized `RGBA8` frame at normalized time `blend_t`.
    pub rgba8: Vec<u8>,
    /// Estimated dense `(u, v)` flow field in pixels (length `width * height`).
    pub flow_uv: Vec<[f32; 2]>,
    /// Diagnostic telemetry report.
    pub report: OpticalFlowReport,
}

/// Validates [`OPTICAL_FLOW_WGSL`] via `naga` WebGPU parser and validator.
pub fn validate_optical_flow_wgsl() -> ShaderResult<()> {
    validate_wgsl_source("optical_flow", OPTICAL_FLOW_WGSL)
}

/// Estimates dense `(u, v)` Horn-Schunck optical flow between two `RGBA8` frames.
pub fn estimate_optical_flow_rgba8(
    frame_a: &[u8],
    frame_b: &[u8],
    width: u32,
    height: u32,
    config: OpticalFlowConfig,
) -> ShaderResult<(Vec<[f32; 2]>, u32)> {
    validate_frame_pair(frame_a, frame_b, width, height)?;
    config.validate()?;

    let w = width as usize;
    let h = height as usize;
    let luma_a = rgba8_to_luma_f32(frame_a);
    let luma_b = rgba8_to_luma_f32(frame_b);

    let pyr_a = build_gaussian_pyramid(luma_a, w, h, config.pyramid_levels);
    let pyr_b = build_gaussian_pyramid(luma_b, w, h, config.pyramid_levels);
    let levels_used = pyr_a.len() as u32;

    let mut flow: Vec<[f32; 2]> = Vec::new();
    for lvl in (0..pyr_a.len()).rev() {
        let (la, lw, lh) = &pyr_a[lvl];
        let (lb, _, _) = &pyr_b[lvl];
        if flow.is_empty() {
            flow = vec![[0.0_f32, 0.0_f32]; lw * lh];
        } else {
            let (_, prev_w, prev_h) = &pyr_a[lvl + 1];
            flow = upsample_flow_2x(&flow, *prev_w, *prev_h, *lw, *lh);
        }
        refine_horn_schunck_level(la, lb, *lw, *lh, &mut flow, config);
    }

    Ok((flow, levels_used))
}

/// Warps two `RGBA8` frames bidirectionally using dense `(u, v)` flow with occlusion fallback.
pub fn warp_bidirectional_rgba8(
    frame_a: &[u8],
    frame_b: &[u8],
    flow_uv: &[[f32; 2]],
    width: u32,
    height: u32,
    config: OpticalFlowConfig,
    scene_cut_fallback: bool,
) -> ShaderResult<(Vec<u8>, f32)> {
    validate_frame_pair(frame_a, frame_b, width, height)?;
    config.validate()?;
    let px_count = (width as usize).saturating_mul(height as usize);
    if flow_uv.len() != px_count {
        return Err(ShaderError::InvalidBuffer {
            reason: format!(
                "flow buffer length {} does not match {}x{} ({})",
                flow_uv.len(),
                width,
                height,
                px_count
            ),
        });
    }
    if flow_uv.iter().any(|mv| !mv[0].is_finite() || !mv[1].is_finite()) {
        return Err(ShaderError::InvalidBuffer {
            reason: "flow_uv contains non-finite (NaN or Inf) motion vectors".to_string(),
        });
    }

    let w = width as usize;
    let h = height as usize;
    let t = config.blend_t.clamp(0.0, 1.0);
    let one_minus_t = 1.0 - t;
    let use_blend_only = config.mode == OpticalFlowMode::FrameBlend || scene_cut_fallback;
    let mut out = vec![0_u8; px_count * 4];
    let mut occluded_count = 0usize;

    for y in 0..h {
        for x in 0..w {
            let idx = y * w + x;
            let base = idx * 4;
            let a_lin = read_rgba_f32(frame_a, base);
            let b_lin = read_rgba_f32(frame_b, base);
            let blend = mix_rgba(a_lin, b_lin, t);

            let final_rgba = if use_blend_only {
                blend
            } else {
                let fx = flow_uv[idx][0].clamp(-config.max_flow_px, config.max_flow_px);
                let fy = flow_uv[idx][1].clamp(-config.max_flow_px, config.max_flow_px);
                let ax = (x as f32) - fx * t;
                let ay = (y as f32) - fy * t;
                let bx = (x as f32) + fx * one_minus_t;
                let by = (y as f32) + fy * one_minus_t;

                let a_warp = sample_bilinear_rgba(frame_a, w, h, ax, ay);
                let b_warp = sample_bilinear_rgba(frame_b, w, h, bx, by);
                let photo_diff = (luma_rgb(a_warp) - luma_rgb(b_warp)).abs();
                if photo_diff > config.occlusion_threshold {
                    occluded_count += 1;
                    blend
                } else {
                    mix_rgba(a_warp, b_warp, t)
                }
            };

            out[base] = f32_to_u8(final_rgba[0]);
            out[base + 1] = f32_to_u8(final_rgba[1]);
            out[base + 2] = f32_to_u8(final_rgba[2]);
            out[base + 3] = f32_to_u8(final_rgba[3]);
        }
    }

    let occluded_ratio = if px_count > 0 {
        occluded_count as f32 / px_count as f32
    } else {
        0.0
    };
    Ok((out, occluded_ratio))
}

/// Runs end-to-end scene-cut guard, multi-level Horn-Schunck optical flow, and backward warp.
pub fn interpolate_optical_flow_rgba8(
    frame_a: &[u8],
    frame_b: &[u8],
    width: u32,
    height: u32,
    config: OpticalFlowConfig,
) -> ShaderResult<OpticalFlowOutput> {
    validate_frame_pair(frame_a, frame_b, width, height)?;
    config.validate()?;

    let px_count = (width as usize) * (height as usize);
    let luma_a = rgba8_to_luma_f32(frame_a);
    let luma_b = rgba8_to_luma_f32(frame_b);
    let mean_mad = luma_a
        .iter()
        .zip(luma_b.iter())
        .map(|(a, b)| (a - b).abs())
        .sum::<f32>()
        / (px_count.max(1) as f32);

    let scene_cut_fallback = mean_mad >= config.scene_cut_threshold;
    let effective_mode = if config.mode == OpticalFlowMode::FrameBlend || scene_cut_fallback {
        OpticalFlowMode::FrameBlend
    } else {
        OpticalFlowMode::OpticalFlow
    };

    let (flow_uv, pyramid_levels_used) = if effective_mode == OpticalFlowMode::OpticalFlow {
        estimate_optical_flow_rgba8(frame_a, frame_b, width, height, config)?
    } else {
        (vec![[0.0_f32, 0.0_f32]; px_count], 1)
    };

    let (rgba8, occluded_ratio) = warp_bidirectional_rgba8(
        frame_a,
        frame_b,
        &flow_uv,
        width,
        height,
        config,
        scene_cut_fallback,
    )?;

    let mut sum_mag = 0.0_f32;
    let mut max_mag = 0.0_f32;
    let mut sum_u = 0.0_f32;
    let mut sum_v = 0.0_f32;
    for &[u, v] in &flow_uv {
        let mag = (u * u + v * v).sqrt();
        sum_mag += mag;
        if mag > max_mag {
            max_mag = mag;
        }
        sum_u += u;
        sum_v += v;
    }
    let denom = px_count.max(1) as f32;
    let report = OpticalFlowReport {
        width,
        height,
        pyramid_levels_used,
        iterations: config.iterations,
        mean_flow_px: sum_mag / denom,
        max_flow_px: max_mag,
        mean_u_px: sum_u / denom,
        mean_v_px: sum_v / denom,
        occluded_ratio,
        scene_cut_fallback,
        effective_mode,
        wgsl_validated: validate_optical_flow_wgsl().is_ok(),
    };

    Ok(OpticalFlowOutput {
        rgba8,
        flow_uv,
        report,
    })
}

fn validate_finite_range(field: &'static str, val: f32, min: f32, max: f32) -> ShaderResult<()> {
    if !val.is_finite() || val < min || val > max {
        return Err(ShaderError::InvalidUniform {
            field,
            reason: format!("{field} must be finite in [{min}, {max}], got {val}"),
        });
    }
    Ok(())
}

fn validate_frame_pair(frame_a: &[u8], frame_b: &[u8], width: u32, height: u32) -> ShaderResult<()> {
    if width == 0 || height == 0 || width > MAX_OPTICAL_FLOW_DIM || height > MAX_OPTICAL_FLOW_DIM {
        return Err(ShaderError::InvalidBuffer {
            reason: format!(
                "dimensions {}x{} out of valid bounds 1..={}",
                width, height, MAX_OPTICAL_FLOW_DIM
            ),
        });
    }
    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(4))
        .ok_or_else(|| ShaderError::InvalidBuffer {
            reason: "pixel buffer size overflow".to_owned(),
        })?;
    if frame_a.len() != expected || frame_b.len() != expected {
        return Err(ShaderError::InvalidBuffer {
            reason: format!(
                "expected {} RGBA8 bytes per frame, got frame_a={} and frame_b={}",
                expected,
                frame_a.len(),
                frame_b.len()
            ),
        });
    }
    Ok(())
}
