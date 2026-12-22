// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust 8-DoF planar homography estimation (Hartley-normalized DLT + RANSAC)
//! and bilinear perspective corner-pin RGBA8 warping.

use serde::{Deserialize, Serialize};

use crate::error::{VfxError, VfxResult};

/// Maximum permitted RANSAC iterations for planar homography estimation.
pub const MAX_RANSAC_ITERATIONS: u32 = 2048;

const SINGULAR_DET_EPS: f64 = 1e-9;
const PIVOT_EPS: f64 = 1e-12;
const HOMOG_W_EPS: f64 = 1e-12;

/// 2D floating-point coordinate used for planar homography estimation and projection.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point2D {
    /// Horizontal coordinate in pixels.
    pub x: f64,
    /// Vertical coordinate in pixels.
    pub y: f64,
}

/// Pair of matching 2D points mapping from source plane to destination plane.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PointCorrespondence {
    /// Point in the source image plane.
    pub src: Point2D,
    /// Corresponding point in the destination image plane.
    pub dst: Point2D,
}

/// Configuration for RANSAC-based 8-DoF planar homography estimation.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PlanarHomographyConfig {
    /// Maximum number of 4-point RANSAC trials (`1..=MAX_RANSAC_ITERATIONS`).
    pub max_iterations: u32,
    /// Symmetric transfer error threshold in pixels for classifying an inlier.
    pub inlier_threshold_px: f64,
    /// Deterministic seed for the internal PCG32 PRNG.
    pub seed: u64,
    /// Whether to refine the winning homography using all inliers via normal equations.
    pub refine_inliers: bool,
}

impl Default for PlanarHomographyConfig {
    fn default() -> Self {
        Self { max_iterations: 256, inlier_threshold_px: 2.0, seed: 42, refine_inliers: true }
    }
}

impl PlanarHomographyConfig {
    /// Validates iteration count and inlier reprojection threshold.
    pub fn validate(&self) -> VfxResult<()> {
        if self.max_iterations == 0 || self.max_iterations > MAX_RANSAC_ITERATIONS {
            return Err(VfxError::InvalidConfig { reason: "max_iterations must be in 1..=2048" });
        }
        if !self.inlier_threshold_px.is_finite() || self.inlier_threshold_px <= 0.0 {
            return Err(VfxError::InvalidConfig { reason: "inlier_threshold_px must be finite > 0" });
        }
        Ok(())
    }
}

/// Row-major `3x3` projective homography matrix mapping `[x, y, 1]^T -> [wx', wy', w]^T`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Homography3x3 {
    /// Row-major matrix entries `[h00, h01, h02, h10, h11, h12, h20, h21, h22]`.
    pub h: [f64; 9],
}

impl Homography3x3 {
    /// Returns the `3x3` identity homography.
    pub fn identity() -> Self {
        Self { h: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] }
    }

    /// Projects a 2D point, failing closed on near-zero `w` or non-finite values.
    pub fn project(&self, p: Point2D) -> VfxResult<Point2D> {
        if !p.x.is_finite() || !p.y.is_finite() || !self.h.iter().all(|v| v.is_finite()) {
            return Err(VfxError::InvalidTransform { reason: "non-finite point or matrix entry" });
        }
        let w = self.h[6] * p.x + self.h[7] * p.y + self.h[8];
        if !w.is_finite() || w.abs() < HOMOG_W_EPS {
            return Err(VfxError::InvalidTransform { reason: "projection denominator near zero" });
        }
        let x = (self.h[0] * p.x + self.h[1] * p.y + self.h[2]) / w;
        let y = (self.h[3] * p.x + self.h[4] * p.y + self.h[5]) / w;
        if !x.is_finite() || !y.is_finite() {
            return Err(VfxError::InvalidTransform { reason: "projection produced non-finite coords" });
        }
        Ok(Point2D { x, y })
    }

    /// Computes the determinant of the `3x3` matrix.
    pub fn determinant(&self) -> f64 {
        let m = &self.h;
        m[0] * (m[4] * m[8] - m[5] * m[7])
            - m[1] * (m[3] * m[8] - m[5] * m[6])
            + m[2] * (m[3] * m[7] - m[4] * m[6])
    }

    /// Returns the inverse homography matrix, failing closed if singular or non-finite.
    pub fn inverse(&self) -> VfxResult<Self> {
        if !self.h.iter().all(|v| v.is_finite()) {
            return Err(VfxError::InvalidTransform { reason: "matrix contains non-finite entries" });
        }
        let det = self.determinant();
        if !det.is_finite() || det.abs() < SINGULAR_DET_EPS {
            return Err(VfxError::InvalidTransform { reason: "matrix is singular or degenerate" });
        }
        let (m, d) = (&self.h, 1.0 / det);
        let inv = [
            (m[4] * m[8] - m[5] * m[7]) * d,
            (m[2] * m[7] - m[1] * m[8]) * d,
            (m[1] * m[5] - m[2] * m[4]) * d,
            (m[5] * m[6] - m[3] * m[8]) * d,
            (m[0] * m[8] - m[2] * m[6]) * d,
            (m[2] * m[3] - m[0] * m[5]) * d,
            (m[3] * m[7] - m[4] * m[6]) * d,
            (m[1] * m[6] - m[0] * m[7]) * d,
            (m[0] * m[4] - m[1] * m[3]) * d,
        ];
        if !inv.iter().all(|v| v.is_finite()) {
            return Err(VfxError::InvalidTransform { reason: "inverse has non-finite entries" });
        }
        Ok(Self { h: inv })
    }
}

/// Summary report returned by [`estimate_planar_homography_ransac`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HomographyReport {
    /// Estimated `3x3` planar homography mapping `src -> dst`.
    pub matrix: Homography3x3,
    /// Indices into the input correspondence slice classified as inliers.
    pub inlier_indices: Vec<usize>,
    /// Number of inlier correspondences (`inlier_indices.len()`).
    pub inlier_count: usize,
    /// Total number of input correspondences.
    pub total_points: usize,
    /// Mean symmetric transfer error in pixels across all inliers.
    pub mean_reprojection_error_px: f64,
    /// Number of RANSAC iterations executed.
    pub iterations_run: u32,
}

/// Estimates an 8-DoF planar homography from 2D point correspondences using
/// Hartley-normalized DLT inside a deterministic PCG32 RANSAC loop.
pub fn estimate_planar_homography_ransac(
    correspondences: &[PointCorrespondence],
    config: &PlanarHomographyConfig,
) -> VfxResult<HomographyReport> {
    config.validate()?;
    if correspondences.len() < 4 {
        return Err(VfxError::InvalidMotionTrack { reason: "at least 4 correspondences required" });
    }
    if correspondences.iter().any(|c| {
        !c.src.x.is_finite() || !c.src.y.is_finite() || !c.dst.x.is_finite() || !c.dst.y.is_finite()
    }) {
        return Err(VfxError::InvalidMotionTrack { reason: "correspondence coords must be finite" });
    }

    let (n, mut rng) = (correspondences.len(), Pcg32::new(config.seed));
    let (mut best_matrix, mut best_inliers, mut best_err) = (None, Vec::new(), f64::INFINITY);
    let zero = Point2D { x: 0.0, y: 0.0 };
    let mut sample = [PointCorrespondence { src: zero, dst: zero }; 4];

    for _ in 0..config.max_iterations {
        for (slot, idx) in sample.iter_mut().zip(sample_four_distinct(&mut rng, n)) {
            *slot = correspondences[idx];
        }
        let Some(cand) = solve_normalized_dlt(&sample) else { continue };
        let Ok(cand_inv) = cand.inverse() else { continue };
        let (inliers, err) = eval_inliers(correspondences, &cand, &cand_inv, config.inlier_threshold_px);
        if inliers.len() > best_inliers.len() || (inliers.len() == best_inliers.len() && err < best_err) {
            (best_matrix, best_inliers, best_err) = (Some(cand), inliers, err);
        }
    }

    let mut matrix = best_matrix.ok_or(VfxError::InvalidTransform {
        reason: "no non-degenerate planar homography found",
    })?;
    if best_inliers.len() < 4 {
        return Err(VfxError::InvalidTransform { reason: "fewer than 4 inliers agree on model" });
    }
    if config.refine_inliers && best_inliers.len() > 4 {
        let pts: Vec<PointCorrespondence> = best_inliers.iter().map(|&i| correspondences[i]).collect();
        if let Some(refined) = solve_normalized_dlt(&pts)
            && let Ok(ref_inv) = refined.inverse()
        {
            let (ri, re) = eval_inliers(correspondences, &refined, &ref_inv, config.inlier_threshold_px);
            if ri.len() >= best_inliers.len() && (ri.len() > best_inliers.len() || re <= best_err) {
                (matrix, best_inliers, best_err) = (refined, ri, re);
            }
        }
    }

    let inlier_count = best_inliers.len();
    Ok(HomographyReport {
        matrix,
        inlier_indices: best_inliers,
        inlier_count,
        total_points: n,
        mean_reprojection_error_px: best_err / inlier_count as f64,
        iterations_run: config.max_iterations,
    })
}

/// Applies an inverse-mapped bilinear perspective corner-pin warp to an RGBA8 buffer.
///
/// Out-of-bounds or near-horizon (`|w| < 1e-12`) pixels are written as `[0, 0, 0, 0]`.
pub fn warp_corner_pin_rgba8(
    src_rgba: &[u8],
    width: u32,
    height: u32,
    homography: &Homography3x3,
) -> VfxResult<Vec<u8>> {
    if width == 0 || height == 0 {
        return Err(VfxError::InvalidConfig { reason: "image dimensions must be positive" });
    }
    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|px| px.checked_mul(4))
        .ok_or(VfxError::InvalidConfig { reason: "RGBA buffer size overflows usize" })?;
    if src_rgba.len() != expected {
        return Err(VfxError::InvalidConfig { reason: "src_rgba len != width * height * 4" });
    }

    let h_inv = homography.inverse()?;
    let (w, h, max_x, max_y) = (width as usize, height as usize, (width - 1) as f64, (height - 1) as f64);
    let mut dst = vec![0_u8; expected];
    for dy in 0..h {
        for dx in 0..w {
            let Ok(sp) = h_inv.project(Point2D { x: dx as f64, y: dy as f64 }) else { continue };
            if sp.x < 0.0 || sp.y < 0.0 || sp.x > max_x || sp.y > max_y {
                continue;
            }
            let (x0, y0) = (sp.x.floor() as usize, sp.y.floor() as usize);
            let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
            let (fx, fy) = (sp.x - x0 as f64, sp.y - y0 as f64);
            let (i00, i10) = ((y0 * w + x0) * 4, (y0 * w + x1) * 4);
            let (i01, i11) = ((y1 * w + x0) * 4, (y1 * w + x1) * 4);
            let out = (dy * w + dx) * 4;
            for c in 0..4 {
                let top = f64::from(src_rgba[i00 + c]) * (1.0 - fx) + f64::from(src_rgba[i10 + c]) * fx;
                let bot = f64::from(src_rgba[i01 + c]) * (1.0 - fx) + f64::from(src_rgba[i11 + c]) * fx;
                dst[out + c] = (top * (1.0 - fy) + bot * fy).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    Ok(dst)
}

fn eval_inliers(
    corrs: &[PointCorrespondence],
    h: &Homography3x3,
    h_inv: &Homography3x3,
    thresh: f64,
) -> (Vec<usize>, f64) {
    let (mut inliers, mut err_sum) = (Vec::new(), 0.0_f64);
    for (idx, c) in corrs.iter().enumerate() {
        let (Ok(pd), Ok(ps)) = (h.project(c.src), h_inv.project(c.dst)) else { continue };
        let err = 0.5 * ((pd.x - c.dst.x).hypot(pd.y - c.dst.y) + (ps.x - c.src.x).hypot(ps.y - c.src.y));
        if err.is_finite() && err <= thresh {
            inliers.push(idx);
            err_sum += err;
        }
    }
    (inliers, err_sum)
}

fn solve_normalized_dlt(corrs: &[PointCorrespondence]) -> Option<Homography3x3> {
    let n = corrs.len();
    if n < 4 {
        return None;
    }
    let (scx, scy, ss) = hartley_params(corrs.iter().map(|c| c.src))?;
    let (dcx, dcy, ds) = hartley_params(corrs.iter().map(|c| c.dst))?;
    let (mut ata, mut atb) = ([[0.0_f64; 8]; 8], [0.0_f64; 8]);
    let (mut a8, mut b8) = ([[0.0_f64; 8]; 8], [0.0_f64; 8]);

    for (i, c) in corrs.iter().enumerate() {
        let (x, y) = ((c.src.x - scx) * ss, (c.src.y - scy) * ss);
        let (u, v) = ((c.dst.x - dcx) * ds, (c.dst.y - dcy) * ds);
        let r0 = [x, y, 1.0, 0.0, 0.0, 0.0, -u * x, -u * y];
        let r1 = [0.0, 0.0, 0.0, x, y, 1.0, -v * x, -v * y];
        if n == 4 {
            (a8[i * 2], b8[i * 2], a8[i * 2 + 1], b8[i * 2 + 1]) = (r0, u, r1, v);
        } else {
            for r in 0..8 {
                atb[r] += r0[r] * u + r1[r] * v;
                for col in 0..8 {
                    ata[r][col] += r0[r] * r0[col] + r1[r] * r1[col];
                }
            }
        }
    }

    let s = if n == 4 { solve_linear_8x8(a8, b8)? } else { solve_linear_8x8(ata, atb)? };
    let h_norm = [s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7], 1.0];
    let t_src = [ss, 0.0, -ss * scx, 0.0, ss, -ss * scy, 0.0, 0.0, 1.0];
    let t_dst_inv = [1.0 / ds, 0.0, dcx, 0.0, 1.0 / ds, dcy, 0.0, 0.0, 1.0];
    let mut h = matmul_3x3(&t_dst_inv, &matmul_3x3(&h_norm, &t_src));
    if !h.iter().all(|v| v.is_finite()) {
        return None;
    }
    if h[8].abs() >= PIVOT_EPS {
        let scale = 1.0 / h[8];
        h.iter_mut().for_each(|v| *v *= scale);
    }
    let mat = Homography3x3 { h };
    (mat.h.iter().all(|v| v.is_finite()) && mat.determinant().abs() >= SINGULAR_DET_EPS).then_some(mat)
}

fn hartley_params(pts: impl Iterator<Item = Point2D> + Clone) -> Option<(f64, f64, f64)> {
    let (mut n, mut sx, mut sy) = (0_usize, 0.0_f64, 0.0_f64);
    for p in pts.clone() {
        (sx, sy, n) = (sx + p.x, sy + p.y, n + 1);
    }
    if n < 4 {
        return None;
    }
    let (cx, cy) = (sx / n as f64, sy / n as f64);
    let mean_d = pts.map(|p| (p.x - cx).hypot(p.y - cy)).sum::<f64>() / n as f64;
    (mean_d.is_finite() && mean_d >= SINGULAR_DET_EPS).then_some((cx, cy, std::f64::consts::SQRT_2 / mean_d))
}

fn solve_linear_8x8(mut a: [[f64; 8]; 8], mut b: [f64; 8]) -> Option<[f64; 8]> {
    for col in 0..8 {
        let (mut pr, mut max_abs) = (col, a[col][col].abs());
        for (row, rvals) in a.iter().enumerate().skip(col + 1) {
            if rvals[col].abs() > max_abs {
                (max_abs, pr) = (rvals[col].abs(), row);
            }
        }
        if !max_abs.is_finite() || max_abs < PIVOT_EPS {
            return None;
        }
        if pr != col {
            a.swap(col, pr);
            b.swap(col, pr);
        }
        let pivot = a[col][col];
        for row in (col + 1)..8 {
            let f = a[row][col] / pivot;
            a[row][col] = 0.0;
            for k in (col + 1)..8 {
                a[row][k] -= f * a[col][k];
            }
            b[row] -= f * b[col];
        }
    }
    let mut x = [0.0_f64; 8];
    for row in (0..8).rev() {
        let val = (b[row] - ((row + 1)..8).map(|k| a[row][k] * x[k]).sum::<f64>()) / a[row][row];
        if !val.is_finite() {
            return None;
        }
        x[row] = val;
    }
    Some(x)
}

fn matmul_3x3(a: &[f64; 9], b: &[f64; 9]) -> [f64; 9] {
    let mut out = [0.0_f64; 9];
    for r in 0..3 {
        for c in 0..3 {
            out[r * 3 + c] = a[r * 3] * b[c] + a[r * 3 + 1] * b[3 + c] + a[r * 3 + 2] * b[6 + c];
        }
    }
    out
}

fn sample_four_distinct(rng: &mut Pcg32, n: usize) -> [usize; 4] {
    let (mut out, mut picked) = ([0_usize; 4], 0_usize);
    while picked < 4 {
        let cand = (rng.next_u32() as usize) % n;
        if !out[..picked].contains(&cand) {
            out[picked] = cand;
            picked += 1;
        }
    }
    out
}

struct Pcg32 {
    state: u64,
    inc: u64,
}

impl Pcg32 {
    fn new(seed: u64) -> Self {
        let mut rng = Self { state: 0, inc: 0xda3e_39cb_94b9_5bdb };
        let _ = rng.next_u32();
        rng.state = rng.state.wrapping_add(seed);
        let _ = rng.next_u32();
        rng
    }

    fn next_u32(&mut self) -> u32 {
        let old = self.state;
        self.state = old.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(self.inc);
        let xorshifted = (((old >> 18) ^ old) >> 27) as u32;
        xorshifted.rotate_right((old >> 59) as u32)
    }
}
