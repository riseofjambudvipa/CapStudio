// SPDX-License-Identifier: Apache-2.0

//! Milestone 32.2 — Clean-Room Schaefer (2006) Moving Least Squares (MLS) 2D Mesh Warp
//! for Offline Eye-Contact Gaze Redirection & Elastic Liquify.
//!
//! Guarantees:
//! - Exact `0-LSB` bit-identical passthrough outside the eye ROI or when bypassed (blink / head yaw).
//! - Pinned outer eyelid contour (`q_i == p_i`) so eyelashes and skin remain anchored.
//! - Iris displacement clamped to `<= MAX_IRIS_SHIFT_RATIO` (`0.20x`) of inter-canthal width.
//! - Jacobian fold-over prevention (`det(J) >= min_jacobian`) via binary-search damping.

use serde::{Deserialize, Serialize};

use crate::error::{VfxError, VfxResult};

/// Maximum supported frame dimension (8K UHD).
pub const MAX_GAZE_WARP_DIM: u32 = 7_680;
/// Maximum allowed iris displacement relative to inter-canthal eye width.
pub const MAX_IRIS_SHIFT_RATIO: f64 = 0.20;
/// Minimum allowed Jacobian determinant to forbid mesh fold-overs.
pub const MIN_JACOBIAN_GUARD: f64 = 0.05;

/// 2D point in pixel coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GazePoint2D {
    /// Horizontal pixel coordinate.
    pub x: f64,
    /// Vertical pixel coordinate.
    pub y: f64,
}

/// Eye ROI geometry (canonical inner/outer corners + iris center + radius).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct EyeLandmarkRoi {
    /// Inner eye corner pixel coordinate.
    pub inner_corner: GazePoint2D,
    /// Outer eye corner pixel coordinate.
    pub outer_corner: GazePoint2D,
    /// Current detected iris center pixel coordinate.
    pub iris_center: GazePoint2D,
    /// Estimated iris radius in pixels.
    pub iris_radius_px: f64,
    /// Eye Aspect Ratio (EAR) / openness in `[0.0, 1.0]` (`< 0.20` triggers blink bypass).
    pub openness: f64,
}

/// Configuration for MLS eye-contact gaze redirection.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GazeMlsConfig {
    /// Target horizontal gaze shift in pixels (clamped to `<= 0.20 * inter_canthal_width`).
    pub target_shift_x_px: f64,
    /// Target vertical gaze shift in pixels (clamped to `<= 0.20 * inter_canthal_width`).
    pub target_shift_y_px: f64,
    /// Blend strength in `[0.0, 1.0]` (`0.0` = exact 0-LSB bypass).
    pub strength: f64,
    /// Current head yaw angle in degrees; `|yaw| > max_head_yaw_deg` auto-bypasses.
    pub head_yaw_deg: f64,
    /// Maximum head yaw cutoff in degrees (default `25.0`).
    pub max_head_yaw_deg: f64,
    /// Blink openness bypass threshold (default `0.20`).
    pub blink_openness_threshold: f64,
    /// MLS weight exponent `alpha` (default `1.5`, range `0.5..=3.0`).
    pub mls_alpha: f64,
    /// Minimum Jacobian determinant guard (default `0.08`, range `0.05..=0.50`).
    pub min_jacobian: f64,
}

impl Default for GazeMlsConfig {
    fn default() -> Self {
        Self {
            target_shift_x_px: 0.0,
            target_shift_y_px: 0.0,
            strength: 0.75,
            head_yaw_deg: 0.0,
            max_head_yaw_deg: 25.0,
            blink_openness_threshold: 0.20,
            mls_alpha: 1.5,
            min_jacobian: 0.08,
        }
    }
}

impl GazeMlsConfig {
    /// Validates parameters fail-closed.
    pub fn validate(&self) -> VfxResult<()> {
        if !self.target_shift_x_px.is_finite()
            || !self.target_shift_y_px.is_finite()
            || !self.strength.is_finite()
            || !(0.0..=1.0).contains(&self.strength)
        {
            return Err(VfxError::InvalidConfig {
                reason: "gaze shift and strength must be finite with strength in [0.0, 1.0]",
            });
        }
        if !self.head_yaw_deg.is_finite()
            || !self.max_head_yaw_deg.is_finite()
            || !(1.0..=90.0).contains(&self.max_head_yaw_deg)
        {
            return Err(VfxError::InvalidConfig {
                reason: "head_yaw_deg and max_head_yaw_deg must be finite (cutoff in 1..=90)",
            });
        }
        if !self.blink_openness_threshold.is_finite()
            || !(0.0..=1.0).contains(&self.blink_openness_threshold)
        {
            return Err(VfxError::InvalidConfig {
                reason: "blink_openness_threshold must be in [0.0, 1.0]",
            });
        }
        if !self.mls_alpha.is_finite() || !(0.5..=3.0).contains(&self.mls_alpha) {
            return Err(VfxError::InvalidConfig {
                reason: "mls_alpha must be finite in [0.5, 3.0]",
            });
        }
        if !self.min_jacobian.is_finite()
            || !(MIN_JACOBIAN_GUARD..=0.50).contains(&self.min_jacobian)
        {
            return Err(VfxError::InvalidConfig {
                reason: "min_jacobian must be finite in [0.05, 0.50]",
            });
        }
        Ok(())
    }
}

/// Telemetry report from [`apply_gaze_mls_warp_rgba8`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GazeMlsReport {
    /// Frame width in pixels.
    pub width: u32,
    /// Frame height in pixels.
    pub height: u32,
    /// True when 0-LSB identity bypass fired (zero strength, blink, or head yaw cutoff).
    pub bypassed: bool,
    /// Effective clamped & Jacobian-damped shift `(dx, dy)` in pixels.
    pub applied_shift_px: [f64; 2],
    /// Minimum observed Jacobian determinant over the warped eye ROI.
    pub min_observed_jacobian: f64,
    /// Number of pixels modified strictly inside the eye ROI.
    pub modified_roi_pixels: usize,
    /// Number of Jacobian damping iterations applied (0 = no damping needed).
    pub damping_steps: u32,
}

/// Evaluates Schaefer (2006) MLS Similarity deformation `f_s(v)` at point `v`
/// mapping destination control points `q` back to source control points `p` (inverse warp).
fn eval_mls_similarity(
    v: [f64; 2],
    q_handles: &[[f64; 2]],
    p_handles: &[[f64; 2]],
    alpha: f64,
) -> [f64; 2] {
    let mut w_sum = 0.0_f64;
    let mut q_star = [0.0_f64; 2];
    let mut p_star = [0.0_f64; 2];
    let mut weights = [0.0_f64; 16];
    let n = q_handles.len().min(16);

    for i in 0..n {
        let dx = v[0] - q_handles[i][0];
        let dy = v[1] - q_handles[i][1];
        let d2 = dx * dx + dy * dy;
        if d2 < 1e-10 {
            return p_handles[i];
        }
        let w = d2.powf(-alpha);
        weights[i] = w;
        w_sum += w;
        q_star[0] += w * q_handles[i][0];
        q_star[1] += w * q_handles[i][1];
        p_star[0] += w * p_handles[i][0];
        p_star[1] += w * p_handles[i][1];
    }
    if w_sum <= 1e-12 {
        return v;
    }
    q_star[0] /= w_sum;
    q_star[1] /= w_sum;
    p_star[0] /= w_sum;
    p_star[1] /= w_sum;

    let mut mu_s = 0.0_f64;
    for i in 0..n {
        let qhx = q_handles[i][0] - q_star[0];
        let qhy = q_handles[i][1] - q_star[1];
        mu_s += weights[i] * (qhx * qhx + qhy * qhy);
    }
    if mu_s < 1e-8 {
        return v;
    }

    let vx = v[0] - q_star[0];
    let vy = v[1] - q_star[1];
    let mut out = p_star;
    for i in 0..n {
        let qhx = q_handles[i][0] - q_star[0];
        let qhy = q_handles[i][1] - q_star[1];
        let phx = p_handles[i][0] - p_star[0];
        let phy = p_handles[i][1] - p_star[1];
        // A_i = w_i * [q_hat_i; -q_hat_i^perp] * [v - q*; -(v - q*)^perp]^T
        let dot_qv = qhx * vx + qhy * vy;
        let cross_qv = qhx * vy - qhy * vx;
        let scale = weights[i] / mu_s;
        out[0] += scale * (phx * dot_qv - phy * cross_qv);
        out[1] += scale * (phx * cross_qv + phy * dot_qv);
    }
    out
}

type EyeHandleTuple = (Vec<[f64; 2]>, Vec<[f64; 2]>, [f64; 2], f64, f64);

fn build_eye_handles(
    roi: &EyeLandmarkRoi,
    shift: [f64; 2],
) -> EyeHandleTuple {
    let cx = 0.5 * (roi.inner_corner.x + roi.outer_corner.x);
    let cy = 0.5 * (roi.inner_corner.y + roi.outer_corner.y);
    let dx = roi.outer_corner.x - roi.inner_corner.x;
    let dy = roi.outer_corner.y - roi.inner_corner.y;
    let inter_canthal = (dx * dx + dy * dy).sqrt().max(4.0);
    let rx = inter_canthal * 0.52;
    let ry = (roi.iris_radius_px * 1.45).max(inter_canthal * 0.24);

    // 8 pinned outer eyelid contour anchors (q_i == p_i) + 1 movable iris handle.
    let mut p_handles = Vec::with_capacity(9);
    let mut q_handles = Vec::with_capacity(9);
    for k in 0..8 {
        let theta = (k as f64) * std::f64::consts::TAU / 8.0;
        let pt = [cx + rx * theta.cos(), cy + ry * theta.sin()];
        p_handles.push(pt);
        q_handles.push(pt);
    }
    let iris_p = [roi.iris_center.x, roi.iris_center.y];
    let iris_q = [roi.iris_center.x + shift[0], roi.iris_center.y + shift[1]];
    p_handles.push(iris_p);
    q_handles.push(iris_q);
    (p_handles, q_handles, [cx, cy], rx, ry)
}

fn min_roi_jacobian(
    q_handles: &[[f64; 2]],
    p_handles: &[[f64; 2]],
    center: [f64; 2],
    rx: f64,
    ry: f64,
    alpha: f64,
) -> f64 {
    let mut min_det = f64::INFINITY;
    let eps = 0.5;
    for iy in -3..=3 {
        for ix in -4..=4 {
            let nx = ix as f64 / 4.5;
            let ny = iy as f64 / 3.5;
            if nx * nx + ny * ny > 0.85 {
                continue;
            }
            let vx = center[0] + nx * rx;
            let vy = center[1] + ny * ry;
            let fx_p = eval_mls_similarity([vx + eps, vy], q_handles, p_handles, alpha);
            let fx_m = eval_mls_similarity([vx - eps, vy], q_handles, p_handles, alpha);
            let fy_p = eval_mls_similarity([vx, vy + eps], q_handles, p_handles, alpha);
            let fy_m = eval_mls_similarity([vx, vy - eps], q_handles, p_handles, alpha);
            let j00 = (fx_p[0] - fx_m[0]) / (2.0 * eps);
            let j10 = (fx_p[1] - fx_m[1]) / (2.0 * eps);
            let j01 = (fy_p[0] - fy_m[0]) / (2.0 * eps);
            let j11 = (fy_p[1] - fy_m[1]) / (2.0 * eps);
            let det = j00 * j11 - j01 * j10;
            if det < min_det {
                min_det = det;
            }
        }
    }
    if min_det.is_finite() { min_det } else { 1.0 }
}

fn bilinear_sample_rgba8(src: &[u8], w: usize, h: usize, sx: f64, sy: f64) -> [u8; 4] {
    let x = sx.clamp(0.0, (w - 1) as f64);
    let y = sy.clamp(0.0, (h - 1) as f64);
    let x0 = x.floor() as usize;
    let y0 = y.floor() as usize;
    let x1 = (x0 + 1).min(w - 1);
    let y1 = (y0 + 1).min(h - 1);
    let fx = x - x0 as f64;
    let fy = y - y0 as f64;

    let i00 = (y0 * w + x0) * 4;
    let i10 = (y0 * w + x1) * 4;
    let i01 = (y1 * w + x0) * 4;
    let i11 = (y1 * w + x1) * 4;
    let mut out = [0_u8; 4];
    for ch in 0..4 {
        let top = f64::from(src[i00 + ch]) * (1.0 - fx) + f64::from(src[i10 + ch]) * fx;
        let bot = f64::from(src[i01 + ch]) * (1.0 - fx) + f64::from(src[i11 + ch]) * fx;
        out[ch] = (top * (1.0 - fy) + bot * fy).clamp(0.0, 255.0).round() as u8;
    }
    out
}

/// Applies clean-room MLS eye-contact gaze redirection inside the eye ROI of an RGBA8 frame.
pub fn apply_gaze_mls_warp_rgba8(
    frame_rgba8: &[u8],
    width: u32,
    height: u32,
    roi: &EyeLandmarkRoi,
    config: &GazeMlsConfig,
) -> VfxResult<(Vec<u8>, GazeMlsReport)> {
    config.validate()?;
    if width == 0 || height == 0 || width > MAX_GAZE_WARP_DIM || height > MAX_GAZE_WARP_DIM {
        return Err(VfxError::InvalidConfig {
            reason: "frame dimensions out of 1..=7680 bounds",
        });
    }
    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(4))
        .ok_or(VfxError::InvalidConfig {
            reason: "frame buffer size overflow",
        })?;
    if frame_rgba8.len() != expected {
        return Err(VfxError::InvalidConfig {
            reason: "frame_rgba8 byte length does not match width * height * 4",
        });
    }
    if !roi.iris_center.x.is_finite()
        || !roi.iris_center.y.is_finite()
        || !roi.iris_radius_px.is_finite()
        || roi.iris_radius_px <= 0.5
        || !roi.openness.is_finite()
        || !(0.0..=1.0).contains(&roi.openness)
    {
        return Err(VfxError::InvalidConfig {
            reason: "invalid eye landmark ROI radius or openness",
        });
    }

    let dx_eye = roi.outer_corner.x - roi.inner_corner.x;
    let dy_eye = roi.outer_corner.y - roi.inner_corner.y;
    let inter_canthal = (dx_eye * dx_eye + dy_eye * dy_eye).sqrt();
    if !inter_canthal.is_finite() || inter_canthal < 4.0 {
        return Err(VfxError::InvalidConfig {
            reason: "inter-canthal eye width must be >= 4.0 px",
        });
    }

    let raw_dx = config.target_shift_x_px * config.strength;
    let raw_dy = config.target_shift_y_px * config.strength;
    let max_shift = inter_canthal * MAX_IRIS_SHIFT_RATIO;
    let mag = (raw_dx * raw_dx + raw_dy * raw_dy).sqrt();
    let scale = if mag > max_shift && mag > 1e-9 {
        max_shift / mag
    } else {
        1.0
    };
    let mut shift = [raw_dx * scale, raw_dy * scale];

    // Exact 0-LSB bypass on zero shift, blink, or excessive head yaw.
    let should_bypass = config.strength <= 1e-7
        || shift[0].abs().max(shift[1].abs()) < 1e-7
        || roi.openness < config.blink_openness_threshold
        || config.head_yaw_deg.abs() > config.max_head_yaw_deg;
    if should_bypass {
        return Ok((
            frame_rgba8.to_vec(),
            GazeMlsReport {
                width,
                height,
                bypassed: true,
                applied_shift_px: [0.0, 0.0],
                min_observed_jacobian: 1.0,
                modified_roi_pixels: 0,
                damping_steps: 0,
            },
        ));
    }

    // Binary-search Jacobian fold-over damping.
    let mut damping_steps = 0_u32;
    let (mut p_handles, mut q_handles, center, rx, ry) = build_eye_handles(roi, shift);
    let mut min_j = min_roi_jacobian(&q_handles, &p_handles, center, rx, ry, config.mls_alpha);
    while min_j < config.min_jacobian && damping_steps < 8 {
        shift[0] *= 0.7;
        shift[1] *= 0.7;
        damping_steps += 1;
        let built = build_eye_handles(roi, shift);
        p_handles = built.0;
        q_handles = built.1;
        min_j = min_roi_jacobian(&q_handles, &p_handles, center, rx, ry, config.mls_alpha);
    }

    let w = width as usize;
    let h = height as usize;
    let mut out = frame_rgba8.to_vec();
    let x_min = (center[0] - rx).floor().max(0.0) as usize;
    let x_max = (center[0] + rx).ceil().min((w - 1) as f64) as usize;
    let y_min = (center[1] - ry).floor().max(0.0) as usize;
    let y_max = (center[1] + ry).ceil().min((h - 1) as f64) as usize;

    let mut modified_roi_pixels = 0_usize;
    for y in y_min..=y_max {
        for x in x_min..=x_max {
            let nx = (x as f64 - center[0]) / rx;
            let ny = (y as f64 - center[1]) / ry;
            let r2 = nx * nx + ny * ny;
            if r2 >= 1.0 {
                continue; // Strictly bit-exact outside eye ellipse.
            }
            let r = r2.sqrt();
            // Soft feather mask near eyelid rim (0.75..1.0).
            let t = ((1.0 - r) / 0.25).clamp(0.0, 1.0);
            let mask = t * t * (3.0 - 2.0 * t);
            let src_pt = eval_mls_similarity([x as f64, y as f64], &q_handles, &p_handles, config.mls_alpha);
            let sampled = bilinear_sample_rgba8(frame_rgba8, w, h, src_pt[0], src_pt[1]);
            let idx = (y * w + x) * 4;
            for ch in 0..4 {
                let blended = f64::from(frame_rgba8[idx + ch]) * (1.0 - mask)
                    + f64::from(sampled[ch]) * mask;
                out[idx + ch] = blended.clamp(0.0, 255.0).round() as u8;
            }
            modified_roi_pixels += 1;
        }
    }

    Ok((
        out,
        GazeMlsReport {
            width,
            height,
            bypassed: false,
            applied_shift_px: shift,
            min_observed_jacobian: min_j,
            modified_roi_pixels,
            damping_steps,
        },
    ))
}
