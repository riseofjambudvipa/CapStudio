// SPDX-License-Identifier: Apache-2.0

//! Rolling-shutter scanline block mixture rectification, adaptive crop-margin
//! solver, and bit-exact bypass horizontal shear warp (`M39.1`).

use serde::{Deserialize, Serialize};

use crate::error::{VfxError, VfxResult};

/// Default number of vertical scanline blocks for rolling-shutter estimation.
pub const ROLLING_SHUTTER_BLOCKS: usize = 10;

/// Two-dimensional affine transform mapping centered frame coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AffineTransform2D {
    /// Horizontal translation in pixels.
    pub dx: f64,
    /// Vertical translation in pixels.
    pub dy: f64,
    /// Linear matrix entry `(0, 0)`.
    pub a: f64,
    /// Linear matrix entry `(0, 1)`.
    pub b: f64,
    /// Linear matrix entry `(1, 0)`.
    pub c: f64,
    /// Linear matrix entry `(1, 1)`.
    pub d: f64,
}

impl Default for AffineTransform2D {
    fn default() -> Self {
        Self::identity()
    }
}

impl AffineTransform2D {
    /// Returns the identity 2D affine transform.
    pub const fn identity() -> Self {
        Self { dx: 0.0, dy: 0.0, a: 1.0, b: 0.0, c: 0.0, d: 1.0 }
    }

    /// Returns `true` if all components are finite numbers.
    pub fn is_finite(&self) -> bool {
        self.dx.is_finite()
            && self.dy.is_finite()
            && self.a.is_finite()
            && self.b.is_finite()
            && self.c.is_finite()
            && self.d.is_finite()
    }

    /// Applies the affine transform to centered coordinates `(x, y)`.
    pub fn apply(&self, x: f64, y: f64) -> (f64, f64) {
        (self.a * x + self.b * y + self.dx, self.c * x + self.d * y + self.dy)
    }
}

/// Configuration for rolling-shutter scanline rectification and crop solving.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RollingShutterConfig {
    /// Number of vertical scanline blocks (`m`).
    pub block_count: usize,
    /// Tikhonov second-difference smoothness weight between adjacent blocks.
    pub smoothness_lambda: f64,
    /// Maximum allowed uniform zoom factor (`>= 1.0`).
    pub max_zoom: f64,
    /// Minimum allowed rigid scale factor for frame transforms.
    pub rigid_scale_min: f64,
    /// Maximum allowed rigid scale factor for frame transforms.
    pub rigid_scale_max: f64,
    /// When `true`, bypasses rectification with `applied_zoom = 1.0`.
    pub bypass: bool,
}

impl Default for RollingShutterConfig {
    fn default() -> Self {
        Self {
            block_count: ROLLING_SHUTTER_BLOCKS,
            smoothness_lambda: 0.25,
            max_zoom: 1.25,
            rigid_scale_min: 0.9,
            rigid_scale_max: 1.1,
            bypass: false,
        }
    }
}

/// Result of solving the minimum uniform crop zoom for a transform sequence.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CropMarginSolution {
    /// Unclamped uniform zoom required to keep all 4 crop corners inside bounds.
    pub required_zoom: f64,
    /// Clamped zoom actually applied (`required_zoom.min(max_zoom)`).
    pub applied_zoom: f64,
    /// `true` when `required_zoom > max_zoom` and border inpainting is required.
    pub requires_border_inpaint: bool,
    /// Maximum unzoomed corner excursion outside `[0, width] x [0, height]` in px.
    pub max_out_of_bounds_px: f64,
}

/// Output of rolling-shutter scanline mixture estimation and crop solving.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RollingShutterRectifyResult {
    /// Estimated horizontal skew in pixels for each vertical scanline block.
    pub block_skews_px: Vec<f64>,
    /// Maximum absolute residual tilt across observed scanlines after fitting.
    pub max_residual_tilt_px: f64,
    /// Adaptive crop-margin solution for the accompanying frame transforms.
    pub crop_solution: CropMarginSolution,
    /// `true` when rectification was bypassed cleanly.
    pub bypassed: bool,
}

fn validate_dims(width: u32, height: u32) -> VfxResult<()> {
    if width == 0 || height == 0 {
        return Err(VfxError::InvalidConfig { reason: "frame width and height must be positive" });
    }
    Ok(())
}

fn axis_zoom(offset: f64, delta: f64, half_ext: f64) -> f64 {
    if offset > 0.0 && delta + offset > half_ext {
        let margin = half_ext - delta;
        if margin <= 1e-9 { f64::INFINITY } else { offset / margin }
    } else if offset < 0.0 && delta + offset < -half_ext {
        let margin = half_ext + delta;
        if margin <= 1e-9 { f64::INFINITY } else { (-offset) / margin }
    } else {
        1.0
    }
}

/// Computes the exact minimum uniform zoom factor so all 4 transformed crop
/// corners remain inside `[0, width] x [0, height]`.
pub fn solve_adaptive_crop_margin(
    width: u32,
    height: u32,
    transforms: &[AffineTransform2D],
    max_zoom: f64,
) -> VfxResult<CropMarginSolution> {
    validate_dims(width, height)?;
    if !max_zoom.is_finite() || max_zoom < 1.0 {
        return Err(VfxError::InvalidConfig { reason: "max_zoom must be finite and >= 1.0" });
    }
    if transforms.iter().any(|t| !t.is_finite()) {
        return Err(VfxError::InvalidTransform {
            reason: "transform contains NaN or infinite component",
        });
    }

    let (w, h) = (f64::from(width), f64::from(height));
    let (hw, hh) = (0.5 * w, 0.5 * h);
    let corners = [(-hw, -hh), (hw, -hh), (-hw, hh), (hw, hh)];
    let mut required_zoom = 1.0_f64;
    let mut max_out_of_bounds_px = 0.0_f64;

    for t in transforms {
        for &(sx, sy) in &corners {
            let (px, py) = t.apply(sx, sy);
            let (tx, ty) = (hw + px, hh + py);
            let oob_x = (-tx).max(0.0).max(tx - w);
            let oob_y = (-ty).max(0.0).max(ty - h);
            max_out_of_bounds_px = max_out_of_bounds_px.max(oob_x).max(oob_y);
            let zx = axis_zoom(t.a * sx + t.b * sy, t.dx, hw);
            let zy = axis_zoom(t.c * sx + t.d * sy, t.dy, hh);
            required_zoom = required_zoom.max(zx).max(zy);
        }
    }

    Ok(CropMarginSolution {
        required_zoom,
        applied_zoom: required_zoom.min(max_zoom),
        requires_border_inpaint: required_zoom > max_zoom,
        max_out_of_bounds_px,
    })
}

fn fit_block_skews_gaussian_mixture(
    observed_row_skews_px: &[f64],
    block_count: usize,
    smoothness_lambda: f64,
) -> Vec<f64> {
    if observed_row_skews_px.is_empty() {
        return vec![0.0; block_count];
    }
    let n = observed_row_skews_px.len();
    let m = block_count;
    let sigma = 0.65 / (m as f64);
    let inv_two_sigma_sq = 0.5 / (sigma * sigma);

    // Local Gaussian-weighted linear regression avoids boundary bias on ramps.
    let mut initial = vec![0.0_f64; m];
    for (k, slot) in initial.iter_mut().enumerate() {
        let ck = (k as f64 + 0.5) / (m as f64);
        let (mut s0, mut s1, mut s2, mut sy0, mut sy1) = (0.0, 0.0, 0.0, 0.0, 0.0);
        for (i, &y) in observed_row_skews_px.iter().enumerate() {
            let ri = if n == 1 { 0.5 } else { i as f64 / (n - 1) as f64 };
            let d = ri - ck;
            let w = (-(d * d) * inv_two_sigma_sq).exp();
            s0 += w;
            s1 += w * d;
            s2 += w * d * d;
            sy0 += w * y;
            sy1 += w * d * y;
        }
        let det = s0 * s2 - s1 * s1;
        *slot = if det.abs() > 1e-12 {
            (s2 * sy0 - s1 * sy1) / det
        } else if s0 > 1e-12 {
            sy0 / s0
        } else {
            0.0
        };
    }

    if m <= 2 || smoothness_lambda <= 0.0 {
        return initial;
    }
    let (mut cur, mut next) = (initial.clone(), initial.clone());
    let den = 1.0 + 4.0 * smoothness_lambda;
    for _ in 0..32 {
        next[0] = initial[0];
        next[m - 1] = initial[m - 1];
        for k in 1..(m - 1) {
            next[k] = (initial[k] + 2.0 * smoothness_lambda * (cur[k - 1] + cur[k + 1])) / den;
        }
        cur.copy_from_slice(&next);
    }
    cur
}

fn eval_piecewise_linear_blocks(block_skews: &[f64], r: f64) -> f64 {
    let m = block_skews.len();
    if m == 0 {
        return 0.0;
    }
    if m == 1 {
        return block_skews[0];
    }
    let pos = r * (m as f64) - 0.5;
    let idx = if pos <= 0.0 {
        0
    } else if pos >= (m - 1) as f64 {
        m - 2
    } else {
        pos.floor() as usize
    };
    block_skews[idx] + (block_skews[idx + 1] - block_skews[idx]) * (pos - idx as f64)
}

/// Estimates a regularized `m`-block Gaussian-weighted scanline rolling-shutter
/// skew model, evaluates residual tilt, and solves the adaptive crop margin.
pub fn rectify_rolling_shutter_scanlines(
    width: u32,
    height: u32,
    observed_row_skews_px: &[f64],
    transforms: &[AffineTransform2D],
    config: &RollingShutterConfig,
) -> VfxResult<RollingShutterRectifyResult> {
    validate_dims(width, height)?;
    if config.block_count == 0 || config.block_count > 256 {
        return Err(VfxError::InvalidConfig { reason: "block_count must be in 1..=256" });
    }
    if !config.smoothness_lambda.is_finite() || config.smoothness_lambda < 0.0 {
        return Err(VfxError::InvalidConfig {
            reason: "smoothness_lambda must be finite and >= 0.0",
        });
    }
    if !config.max_zoom.is_finite() || config.max_zoom < 1.0 {
        return Err(VfxError::InvalidConfig { reason: "max_zoom must be finite and >= 1.0" });
    }
    if !config.rigid_scale_min.is_finite()
        || !config.rigid_scale_max.is_finite()
        || config.rigid_scale_min <= 0.0
        || config.rigid_scale_max < config.rigid_scale_min
    {
        return Err(VfxError::InvalidConfig {
            reason: "rigid scale bounds must be finite with 0 < min <= max",
        });
    }
    if config.bypass {
        return Ok(RollingShutterRectifyResult {
            block_skews_px: vec![0.0; config.block_count],
            max_residual_tilt_px: 0.0,
            crop_solution: CropMarginSolution {
                required_zoom: 1.0,
                applied_zoom: 1.0,
                requires_border_inpaint: false,
                max_out_of_bounds_px: 0.0,
            },
            bypassed: true,
        });
    }
    if observed_row_skews_px.iter().any(|v| !v.is_finite()) {
        return Err(VfxError::InvalidMotionTrack {
            reason: "observed_row_skews_px contains NaN or infinite values",
        });
    }

    let block_skews_px = fit_block_skews_gaussian_mixture(
        observed_row_skews_px,
        config.block_count,
        config.smoothness_lambda,
    );
    let n = observed_row_skews_px.len();
    let max_residual_tilt_px = observed_row_skews_px
        .iter()
        .enumerate()
        .map(|(i, &obs)| {
            let r = if n <= 1 { 0.5 } else { i as f64 / (n - 1) as f64 };
            (obs - eval_piecewise_linear_blocks(&block_skews_px, r)).abs()
        })
        .fold(0.0_f64, f64::max);
    let crop_solution = solve_adaptive_crop_margin(width, height, transforms, config.max_zoom)?;

    Ok(RollingShutterRectifyResult {
        block_skews_px,
        max_residual_tilt_px,
        crop_solution,
        bypassed: false,
    })
}

/// Applies bilinear horizontal scanline shear rectification to an RGBA8 frame.
///
/// When `bypass` is `true` or `skew_px_per_height.abs() <= 1e-6`, returns a
/// bit-exact clone of `src` (`0-LSB`).
pub fn warp_rgba8_with_bypass(
    src: &[u8],
    width: u32,
    height: u32,
    skew_px_per_height: f64,
    bypass: bool,
) -> VfxResult<Vec<u8>> {
    validate_dims(width, height)?;
    if !skew_px_per_height.is_finite() {
        return Err(VfxError::InvalidConfig { reason: "skew_px_per_height must be finite" });
    }
    let (w, h) = (width as usize, height as usize);
    let expected = w
        .checked_mul(h)
        .and_then(|px| px.checked_mul(4))
        .ok_or(VfxError::InvalidConfig { reason: "frame dimensions overflow RGBA8 byte count" })?;
    if src.len() != expected {
        return Err(VfxError::InvalidConfig {
            reason: "src buffer length does not match width * height * 4",
        });
    }
    if bypass || skew_px_per_height.abs() <= 1e-6 {
        return Ok(src.to_vec());
    }

    let mut dst = vec![0_u8; expected];
    let max_x = (w - 1) as f64;
    for y in 0..h {
        let frac_y = if h <= 1 { 0.0 } else { y as f64 / (h - 1) as f64 };
        let shift_x = (frac_y - 0.5) * skew_px_per_height;
        let row_off = y * w * 4;
        for x in 0..w {
            let sx = (x as f64 + shift_x).clamp(0.0, max_x);
            let x0 = sx.floor() as usize;
            let x1 = (x0 + 1).min(w - 1);
            let t = sx - x0 as f64;
            let (i0, i1, o) = (row_off + x0 * 4, row_off + x1 * 4, row_off + x * 4);
            for c in 0..4 {
                let v = src[i0 + c] as f64 * (1.0 - t) + src[i1 + c] as f64 * t;
                dst[o + c] = v.round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    Ok(dst)
}
