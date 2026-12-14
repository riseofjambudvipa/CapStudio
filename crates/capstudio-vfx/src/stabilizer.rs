// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust L1 optimal camera-path video stabilization pipeline.
//!
//! Uses Iteratively Reweighted Least Squares (IRLS) with an exact tridiagonal Thomas solver
//! to minimize an L1 total-variation objective over the cumulative camera trajectory,
//! removing high-frequency handheld shake while preserving intentional pans and respecting
//! strict frame-border crop bounds.

use serde::{Deserialize, Serialize};

use crate::error::{VfxError, VfxResult};

/// Inter-frame relative camera motion estimated between frame `t - 1` and frame `t`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FrameMotionSample {
    pub frame_index: u64,
    /// Horizontal pixel displacement.
    pub dx_px: f64,
    /// Vertical pixel displacement.
    pub dy_px: f64,
    /// In-plane roll angle delta in radians.
    pub d_theta_rad: f64,
}

/// Configuration for the pure-Rust L1 video stabilizer.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct L1StabilizerConfig {
    /// Video frame width in pixels (used to compute relative crop ratio).
    pub frame_width: u32,
    /// Video frame height in pixels.
    pub frame_height: u32,
    /// First-derivative L1 smoothness weight (suppresses jitter while keeping piecewise pans).
    pub lambda_velocity: f64,
    /// Number of IRLS outer iterations.
    pub irls_iterations: usize,
    /// Maximum permissible border crop ratio per side (e.g. `0.15` = 15% max zoom-in).
    pub max_crop_ratio: f64,
}

impl Default for L1StabilizerConfig {
    fn default() -> Self {
        Self {
            frame_width: 1920,
            frame_height: 1080,
            lambda_velocity: 18.0,
            irls_iterations: 12,
            max_crop_ratio: 0.15,
        }
    }
}

impl L1StabilizerConfig {
    /// Validates stabilizer geometry, regularization weights, and crop bounds.
    pub fn validate(&self) -> VfxResult<()> {
        if self.frame_width == 0 || self.frame_height == 0 {
            return Err(VfxError::InvalidConfig {
                reason: "frame dimensions must be strictly positive",
            });
        }
        if !self.lambda_velocity.is_finite() || self.lambda_velocity <= 0.0 {
            return Err(VfxError::InvalidConfig {
                reason: "lambda_velocity must be finite and positive",
            });
        }
        if self.irls_iterations == 0 || self.irls_iterations > 128 {
            return Err(VfxError::InvalidConfig {
                reason: "irls_iterations must be in 1..=128",
            });
        }
        if !self.max_crop_ratio.is_finite()
            || self.max_crop_ratio <= 0.0
            || self.max_crop_ratio >= 0.45
        {
            return Err(VfxError::InvalidConfig {
                reason: "max_crop_ratio must be in (0.0, 0.45)",
            });
        }
        Ok(())
    }
}

/// Per-frame stabilizing warp correction computed by the L1 solver.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FrameStabilizationCorrection {
    pub frame_index: u64,
    pub shift_x_px: f64,
    pub shift_y_px: f64,
    pub rotate_rad: f64,
}

/// Summary output of the L1 stabilization pass.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StabilizationResult {
    pub corrections: Vec<FrameStabilizationCorrection>,
    /// Minimum uniform zoom scale (`>= 1.0`) needed to hide black borders after warping.
    pub recommended_zoom_scale: f64,
    /// Peak absolute shift as a fraction of frame dimensions (`<= max_crop_ratio`).
    pub peak_crop_ratio: f64,
}

/// Pure-Rust L1 camera path stabilizer.
#[derive(Debug, Clone, Copy)]
pub struct L1VideoStabilizer {
    config: L1StabilizerConfig,
}

impl L1VideoStabilizer {
    /// Creates a validated `L1VideoStabilizer`.
    pub fn new(config: L1StabilizerConfig) -> VfxResult<Self> {
        config.validate()?;
        Ok(Self { config })
    }

    /// Computes optimal L1-smoothed camera path corrections clamped to `max_crop_ratio`.
    pub fn stabilize(&self, samples: &[FrameMotionSample]) -> VfxResult<StabilizationResult> {
        if samples.len() < 3 {
            return Err(VfxError::InvalidMotionTrack {
                reason: "at least 3 frames are required for L1 trajectory smoothing",
            });
        }

        let n = samples.len();
        let mut raw_x = Vec::with_capacity(n);
        let mut raw_y = Vec::with_capacity(n);
        let mut raw_theta = Vec::with_capacity(n);

        let mut acc_x = 0.0_f64;
        let mut acc_y = 0.0_f64;
        let mut acc_theta = 0.0_f64;

        for sample in samples {
            if !sample.dx_px.is_finite()
                || !sample.dy_px.is_finite()
                || !sample.d_theta_rad.is_finite()
            {
                return Err(VfxError::InvalidMotionTrack {
                    reason: "motion sample contains non-finite values",
                });
            }
            acc_x += sample.dx_px;
            acc_y += sample.dy_px;
            acc_theta += sample.d_theta_rad;
            raw_x.push(acc_x);
            raw_y.push(acc_y);
            raw_theta.push(acc_theta);
        }

        let smooth_x = irls_l1_smooth_1d(&raw_x, self.config.lambda_velocity, self.config.irls_iterations);
        let smooth_y = irls_l1_smooth_1d(&raw_y, self.config.lambda_velocity, self.config.irls_iterations);
        let smooth_theta =
            irls_l1_smooth_1d(&raw_theta, self.config.lambda_velocity, self.config.irls_iterations);

        let max_dx = f64::from(self.config.frame_width) * self.config.max_crop_ratio;
        let max_dy = f64::from(self.config.frame_height) * self.config.max_crop_ratio;

        let mut corrections = Vec::with_capacity(n);
        let mut peak_crop_ratio = 0.0_f64;

        for i in 0..n {
            let shift_x = (smooth_x[i] - raw_x[i]).clamp(-max_dx, max_dx);
            let shift_y = (smooth_y[i] - raw_y[i]).clamp(-max_dy, max_dy);
            let rotate_rad = smooth_theta[i] - raw_theta[i];

            let rx = shift_x.abs() / f64::from(self.config.frame_width);
            let ry = shift_y.abs() / f64::from(self.config.frame_height);
            peak_crop_ratio = peak_crop_ratio.max(rx).max(ry);

            corrections.push(FrameStabilizationCorrection {
                frame_index: samples[i].frame_index,
                shift_x_px: shift_x,
                shift_y_px: shift_y,
                rotate_rad,
            });
        }

        let recommended_zoom_scale = 1.0 / (1.0 - 2.0 * peak_crop_ratio).max(0.1);

        Ok(StabilizationResult {
            corrections,
            recommended_zoom_scale,
            peak_crop_ratio,
        })
    }
}

/// Solves `min_p sum_t (p_t - c_t)^2 + lambda * sum_t |p_{t+1} - p_t|` via IRLS + Thomas algorithm.
fn irls_l1_smooth_1d(trajectory: &[f64], lambda: f64, iterations: usize) -> Vec<f64> {
    let n = trajectory.len();
    let mut path = trajectory.to_vec();
    let eps = 1e-3_f64;

    let mut lower = vec![0.0_f64; n];
    let mut diag = vec![0.0_f64; n];
    let mut upper = vec![0.0_f64; n];

    for _ in 0..iterations {
        let mut weights = vec![0.0_f64; n - 1];
        for i in 0..(n - 1) {
            let diff = (path[i + 1] - path[i]).abs();
            weights[i] = lambda / (diff + eps);
        }

        for i in 0..n {
            let w_left = if i > 0 { weights[i - 1] } else { 0.0 };
            let w_right = if i + 1 < n { weights[i] } else { 0.0 };
            lower[i] = -w_left;
            diag[i] = 1.0 + w_left + w_right;
            upper[i] = -w_right;
        }

        path = solve_tridiagonal(&lower, &diag, &upper, trajectory);
    }

    path
}

/// Exact `O(n)` Thomas algorithm solver for a strictly diagonally dominant tridiagonal system.
fn solve_tridiagonal(lower: &[f64], diag: &[f64], upper: &[f64], rhs: &[f64]) -> Vec<f64> {
    let n = rhs.len();
    let mut c_prime = vec![0.0_f64; n];
    let mut d_prime = vec![0.0_f64; n];

    c_prime[0] = upper[0] / diag[0];
    d_prime[0] = rhs[0] / diag[0];

    for i in 1..n {
        let denom = diag[i] - lower[i] * c_prime[i - 1];
        c_prime[i] = upper[i] / denom;
        d_prime[i] = (rhs[i] - lower[i] * d_prime[i - 1]) / denom;
    }

    let mut x = vec![0.0_f64; n];
    x[n - 1] = d_prime[n - 1];
    for i in (0..(n - 1)).rev() {
        x[i] = d_prime[i] - c_prime[i] * x[i + 1];
    }
    x
}
