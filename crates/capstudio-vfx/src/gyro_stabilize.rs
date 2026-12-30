// SPDX-License-Identifier: Apache-2.0

//! Gyro / motion-vector unit-quaternion stabilization, dual smoothers
//! (Savitzky-Golay order 2/4 and L1-L2 IRLS tripod/pan-lock), per-scanline
//! rolling-shutter SLERP deskew, and binary-search crop-aware auto-zoom.

use serde::{Deserialize, Serialize};

use crate::error::{VfxError, VfxResult};
use crate::gyro_quat::{corners_fit_with_zoom, rotation_homography, QUAT_EPS};

pub use crate::gyro_quat::UnitQuat;

/// Raw angular-velocity sample from camera gyroscope (rad/s over `dt_sec`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GyroSample {
    /// Pitch angular velocity (rad/s).
    pub wx: f64,
    /// Yaw angular velocity (rad/s).
    pub wy: f64,
    /// Roll angular velocity (rad/s).
    pub wz: f64,
    /// Integration interval in seconds (`> 0.0`).
    pub dt_sec: f64,
}

/// Selected quaternion trajectory smoothing algorithm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GyroSmootherKind {
    /// Savitzky-Golay polynomial smoother of order 2.
    SavitzkyGolay2,
    /// Savitzky-Golay polynomial smoother of order 4.
    SavitzkyGolay4,
    /// L1-L2 IRLS cinema tripod / pan-lock smoother.
    IrlsTripodLock,
}

/// Configuration for M23.3 gyro stabilization and rolling-shutter deskew.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GyroStabilizeConfig {
    /// Smoothing algorithm.
    pub smoother: GyroSmootherKind,
    /// Odd window length for Savitzky-Golay smoothing (`>= order + 1`).
    pub sg_window: usize,
    /// Smoothness weight for L1-L2 IRLS (`> 0.0`).
    pub irls_lambda: f64,
    /// Number of IRLS outer reweighting iterations (`>= 1`).
    pub irls_iterations: usize,
    /// Sensor rolling-shutter readout duration in milliseconds (`>= 0.0`).
    pub readout_ms: f64,
    /// Number of discrete scanline bands to output per frame (`>= 1`).
    pub scanline_count: usize,
    /// Frame width in pixels (`>= 16`).
    pub frame_width: u32,
    /// Frame height in pixels (`>= 16`).
    pub frame_height: u32,
    /// Focal length in pixels (`> 0.0`).
    pub focal_length_px: f64,
    /// Hard maximum crop-aware auto-zoom ceiling (`>= 1.0`).
    pub max_zoom: f64,
}

impl Default for GyroStabilizeConfig {
    fn default() -> Self {
        Self {
            smoother: GyroSmootherKind::SavitzkyGolay2,
            sg_window: 7,
            irls_lambda: 20.0,
            irls_iterations: 10,
            readout_ms: 16.0,
            scanline_count: 8,
            frame_width: 1920,
            frame_height: 1080,
            focal_length_px: 1200.0,
            max_zoom: 1.25,
        }
    }
}

impl GyroStabilizeConfig {
    /// Validates all configuration bounds fail-closed.
    pub fn validate(&self) -> VfxResult<()> {
        let min_win = match self.smoother { GyroSmootherKind::SavitzkyGolay4 => 5, _ => 3 };
        if self.sg_window < min_win || self.sg_window.is_multiple_of(2) {
            return Err(VfxError::InvalidConfig { reason: "sg_window must be odd and >= polynomial order + 1" });
        }
        if !self.irls_lambda.is_finite() || self.irls_lambda <= 0.0 || self.irls_iterations == 0 {
            return Err(VfxError::InvalidConfig { reason: "irls_lambda must be > 0 and irls_iterations >= 1" });
        }
        if !self.readout_ms.is_finite() || self.readout_ms < 0.0 || self.scanline_count == 0 {
            return Err(VfxError::InvalidConfig { reason: "readout_ms must be >= 0 and scanline_count >= 1" });
        }
        if self.frame_width < 16 || self.frame_height < 16 || !self.focal_length_px.is_finite() || self.focal_length_px <= 0.0 {
            return Err(VfxError::InvalidConfig { reason: "invalid frame dimensions or focal_length_px" });
        }
        if !self.max_zoom.is_finite() || self.max_zoom < 1.0 {
            return Err(VfxError::InvalidConfig { reason: "max_zoom must be finite and >= 1.0" });
        }
        Ok(())
    }
}

/// Per-scanline rolling-shutter SLERP deskew entry.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ScanlineDeskew {
    /// Scanline band index (`0..scanline_count`).
    pub scanline_index: usize,
    /// Corrective unit quaternion for this scanline.
    pub correction: UnitQuat,
    /// Normalized row-major `3x3` homography delta `K * R * K^-1`.
    pub homography: [f64; 9],
}

/// Per-frame stabilization result including rolling-shutter deskew bands.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GyroFrameOutput {
    /// Frame index.
    pub frame_index: usize,
    /// Raw integrated unit quaternion (hemisphere-continuous).
    pub raw_quat: UnitQuat,
    /// Smoothed target unit quaternion.
    pub smooth_quat: UnitQuat,
    /// Residual corrective quaternion applied to the frame (clamped to `max_zoom`).
    pub correction_quat: UnitQuat,
    /// Per-scanline rolling-shutter deskew corrections.
    pub scanlines: Vec<ScanlineDeskew>,
}

/// Full M23.3 stabilization report ready for FFI `#84` (`capstudio_gyro_stabilize_json`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GyroStabilizeReport {
    /// Minimum crop-aware auto-zoom factor in `[1.0, max_zoom]`.
    pub auto_zoom: f64,
    /// Whether any residual correction was clamped to respect `max_zoom`.
    pub clamped_to_max_zoom: bool,
    /// Per-frame outputs.
    pub frames: Vec<GyroFrameOutput>,
}

/// Integrates gyro angular-velocity samples into hemisphere-continuous unit quaternions.
pub fn integrate_gyro_quaternions(samples: &[GyroSample]) -> VfxResult<Vec<UnitQuat>> {
    if samples.is_empty() {
        return Err(VfxError::InvalidMotionTrack { reason: "gyro samples must not be empty" });
    }
    let mut quats = Vec::with_capacity(samples.len());
    let mut q = UnitQuat::identity();
    for s in samples {
        if !s.wx.is_finite() || !s.wy.is_finite() || !s.wz.is_finite() || !s.dt_sec.is_finite() || s.dt_sec <= 0.0 {
            return Err(VfxError::InvalidMotionTrack { reason: "gyro sample contains non-finite value or dt_sec <= 0" });
        }
        let dq = UnitQuat::from_rotvec(s.wx * s.dt_sec, s.wy * s.dt_sec, s.wz * s.dt_sec);
        let next = q.hamilton_mul(dq).normalize().align_hemisphere(q);
        quats.push(next);
        q = next;
    }
    Ok(quats)
}

const MAX_SG_ORDER: usize = 16;

fn savitzky_golay_weights(half: usize, order: usize) -> Option<Vec<f64>> {
    let window_len = half.checked_mul(2)?.checked_add(1)?;
    if order > MAX_SG_ORDER || order >= window_len {
        return None;
    }
    let m = order + 1;
    let mut ata = vec![vec![0.0_f64; m]; m];
    for k in -(half as isize)..=(half as isize) {
        let kf = k as f64;
        for (r, row) in ata.iter_mut().enumerate() {
            for (c, cell) in row.iter_mut().enumerate() {
                *cell += kf.powi((r + c) as i32);
            }
        }
    }
    let mut aug = vec![vec![0.0_f64; m + 1]; m];
    for r in 0..m {
        aug[r][..m].copy_from_slice(&ata[r]);
    }
    aug[0][m] = 1.0;
    for col in 0..m {
        let mut pivot = col;
        for r in (col + 1)..m {
            if aug[r][col].abs() > aug[pivot][col].abs() { pivot = r; }
        }
        if aug[pivot][col].abs() < QUAT_EPS { return None; }
        aug.swap(col, pivot);
        let div = aug[col][col];
        for v in aug[col].iter_mut().take(m + 1).skip(col) { *v /= div; }
        for r in 0..m {
            if r != col {
                let factor = aug[r][col];
                for c in col..=m { aug[r][c] -= factor * aug[col][c]; }
            }
        }
    }
    let coeffs: Vec<f64> = aug.iter().map(|row| row[m]).collect();
    Some((-(half as isize)..=(half as isize)).map(|k| {
        let kf = k as f64;
        coeffs.iter().enumerate().map(|(p, &cp)| cp * kf.powi(p as i32)).sum()
    }).collect())
}

/// Applies Savitzky-Golay smoothing (order 2 or 4) with hemisphere alignment and renormalization.
pub fn smooth_savitzky_golay(quats: &[UnitQuat], window: usize, order: usize) -> Vec<UnitQuat> {
    if quats.is_empty() || window == 0 || quats.len() < window { return quats.to_vec(); }
    let half = window / 2;
    let Some(weights) = savitzky_golay_weights(half, order) else { return quats.to_vec(); };
    let n = quats.len();
    let mut out = Vec::with_capacity(n);
    let mut prev = quats[0];
    for (i, &qi) in quats.iter().enumerate() {
        let mut acc = [0.0_f64; 4];
        for (wi, &w) in weights.iter().enumerate() {
            let idx = (i as isize + wi as isize - half as isize).clamp(0, (n - 1) as isize) as usize;
            let q = quats[idx].align_hemisphere(qi).to_array();
            for c in 0..4 { acc[c] += w * q[c]; }
        }
        let smoothed = UnitQuat { w: acc[0], x: acc[1], y: acc[2], z: acc[3] }.normalize().align_hemisphere(prev);
        prev = smoothed;
        out.push(smoothed);
    }
    out
}

/// Applies L1-L2 IRLS cinema tripod/pan-lock smoothing on a hemisphere-aligned quaternion sequence.
pub fn smooth_irls_tripod_lock(quats: &[UnitQuat], lambda: f64, iterations: usize) -> Vec<UnitQuat> {
    let n = quats.len();
    if n < 3 { return quats.to_vec(); }
    let mut cur: Vec<[f64; 4]> = quats.iter().map(|q| q.to_array()).collect();
    let orig = cur.clone();
    let mut weights = vec![1.0_f64; n];
    for _ in 0..iterations {
        for i in 1..(n - 1) {
            let d2_sq: f64 = (0..4).map(|c| (cur[i - 1][c] - 2.0 * cur[i][c] + cur[i + 1][c]).powi(2)).sum();
            weights[i] = 1.0 / (d2_sq + 1e-4).sqrt();
        }
        for _inner in 0..16 {
            for c in 0..4 {
                cur[0][c] = (orig[0][c] + lambda * cur[1][c]) / (1.0 + lambda);
                for i in 1..(n - 1) {
                    let reg = lambda * weights[i];
                    cur[i][c] = (orig[i][c] + reg * (cur[i - 1][c] + cur[i + 1][c])) / (1.0 + 2.0 * reg);
                }
                cur[n - 1][c] = (orig[n - 1][c] + lambda * cur[n - 2][c]) / (1.0 + lambda);
            }
        }
    }
    let mut prev = quats[0];
    cur.into_iter().map(|a| {
        let q = UnitQuat { w: a[0], x: a[1], y: a[2], z: a[3] }.normalize().align_hemisphere(prev);
        prev = q;
        q
    }).collect()
}

/// Binary-searches the minimum zoom factor `>= 1.0` keeping all 4 frame corners inside bounds.
#[must_use]
pub fn compute_min_auto_zoom(corrections: &[UnitQuat], width: f64, height: f64, focal: f64) -> f64 {
    let (mut lo, mut hi) = (1.0_f64, 4.0_f64);
    if corrections.iter().all(|&q| corners_fit_with_zoom(q, width, height, focal, lo)) { return 1.0; }
    for _ in 0..24 {
        let mid = 0.5 * (lo + hi);
        if corrections.iter().all(|&q| corners_fit_with_zoom(q, width, height, focal, mid)) { hi = mid; } else { lo = mid; }
    }
    hi
}

/// Runs the complete M23.3 gyro stabilization + rolling-shutter SLERP deskew + auto-zoom pipeline.
pub fn run_gyro_stabilize(samples: &[GyroSample], config: &GyroStabilizeConfig) -> VfxResult<GyroStabilizeReport> {
    config.validate()?;
    let raw = integrate_gyro_quaternions(samples)?;
    let smooth = match config.smoother {
        GyroSmootherKind::SavitzkyGolay2 => smooth_savitzky_golay(&raw, config.sg_window, 2),
        GyroSmootherKind::SavitzkyGolay4 => smooth_savitzky_golay(&raw, config.sg_window, 4),
        GyroSmootherKind::IrlsTripodLock => smooth_irls_tripod_lock(&raw, config.irls_lambda, config.irls_iterations),
    };
    let mut corrections: Vec<UnitQuat> = raw.iter().zip(&smooth).map(|(&r, &s)| s.hamilton_mul(r.conjugate()).normalize()).collect();
    let (w, h) = (f64::from(config.frame_width), f64::from(config.frame_height));
    let mut auto_zoom = compute_min_auto_zoom(&corrections, w, h, config.focal_length_px);
    let mut clamped_to_max_zoom = false;

    if auto_zoom > config.max_zoom {
        clamped_to_max_zoom = true;
        let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
        for _ in 0..20 {
            let mid = 0.5 * (lo + hi);
            let ok = corrections.iter().all(|&q| {
                corners_fit_with_zoom(UnitQuat::identity().slerp(q, mid), w, h, config.focal_length_px, config.max_zoom)
            });
            if ok { lo = mid; } else { hi = mid; }
        }
        for q in &mut corrections { *q = UnitQuat::identity().slerp(*q, lo); }
        auto_zoom = config.max_zoom;
    }

    let n = raw.len();
    let mut frames = Vec::with_capacity(n);
    for i in 0..n {
        let rs_frac = (config.readout_ms / (samples[i].dt_sec * 1000.0).max(1e-3)).clamp(0.0, 1.0);
        let next_corr = corrections[(i + 1).min(n - 1)];
        let scanlines = (0..config.scanline_count).map(|s_idx| {
            let alpha = if config.scanline_count <= 1 { 0.0 } else { (s_idx as f64 / (config.scanline_count - 1) as f64) * rs_frac };
            let q_line = corrections[i].slerp(next_corr, alpha);
            ScanlineDeskew { scanline_index: s_idx, correction: q_line, homography: rotation_homography(q_line, w, h, config.focal_length_px) }
        }).collect();
        frames.push(GyroFrameOutput { frame_index: i, raw_quat: raw[i], smooth_quat: smooth[i], correction_quat: corrections[i], scanlines });
    }
    Ok(GyroStabilizeReport { auto_zoom, clamped_to_max_zoom, frames })
}

/// Serializes [`GyroStabilizeReport`] to compact JSON ready for FFI `#84` (`capstudio_gyro_stabilize_json`).
#[must_use]
pub fn gyro_stabilize_report_to_json(report: &GyroStabilizeReport) -> String {
    let entries: Vec<String> = report.frames.iter().map(|f| {
        let q = f.correction_quat;
        format!("{{\"frame_index\":{},\"correction_quat\":[{:.6},{:.6},{:.6},{:.6}],\"scanline_count\":{}}}", f.frame_index, q.w, q.x, q.y, q.z, f.scanlines.len())
    }).collect();
    format!("{{\"auto_zoom\":{:.6},\"clamped_to_max_zoom\":{},\"frames\":[{}]}}", report.auto_zoom, report.clamped_to_max_zoom, entries.join(","))
}
