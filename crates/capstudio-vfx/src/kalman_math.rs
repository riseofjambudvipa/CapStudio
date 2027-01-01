// SPDX-License-Identifier: Apache-2.0

//! Pure `f64` 8-state constant-velocity Kalman filter, Gauss-Jordan 4x4 inversion,
//! Joseph-form covariance update, IoU geometry, and 16-bin luma histogram appearance
//! matching for M27.2 multi-object tracking.

use crate::error::{VfxError, VfxResult};

/// Number of bins used in luma appearance histograms.
pub const LUMA_HIST_BINS: usize = 16;

/// 8-state constant-velocity Kalman filter over `[cx, cy, w, h, vx, vy, vw, vh]`.
#[derive(Debug, Clone, PartialEq)]
pub struct KalmanBBoxState {
    /// State vector `[cx, cy, w, h, vx, vy, vw, vh]`.
    pub x: [f64; 8],
    /// Symmetric 8x8 state covariance matrix.
    pub p: [[f64; 8]; 8],
}

/// Inverts a 4x4 matrix using Gauss-Jordan elimination with partial pivoting.
///
/// Returns `Err` if any pivot magnitude falls below `1e-12` or becomes non-finite.
pub fn invert_4x4(m: [[f64; 4]; 4]) -> VfxResult<[[f64; 4]; 4]> {
    let mut aug = [[0.0_f64; 8]; 4];
    for r in 0..4 {
        for c in 0..4 {
            let v = m[r][c];
            if !v.is_finite() {
                return Err(VfxError::InvalidMotionTrack {
                    reason: "4x4 innovation matrix contains non-finite value",
                });
            }
            aug[r][c] = v;
        }
        aug[r][4 + r] = 1.0;
    }

    for col in 0..4 {
        let mut pivot_row = col;
        let mut max_abs = aug[col][col].abs();
        for (r, row) in aug.iter().enumerate().skip(col + 1) {
            let cand = row[col].abs();
            if cand > max_abs {
                max_abs = cand;
                pivot_row = r;
            }
        }
        if max_abs < 1.0e-12 || !max_abs.is_finite() {
            return Err(VfxError::InvalidMotionTrack {
                reason: "4x4 innovation matrix is singular or ill-conditioned",
            });
        }
        if pivot_row != col {
            aug.swap(col, pivot_row);
        }
        let inv_pivot = 1.0 / aug[col][col];
        for v in &mut aug[col] {
            *v *= inv_pivot;
        }
        let pivot_vals = aug[col];
        for (r, row) in aug.iter_mut().enumerate() {
            if r == col {
                continue;
            }
            let factor = row[col];
            if factor.abs() > 0.0 {
                for (c, cell) in row.iter_mut().enumerate() {
                    *cell -= factor * pivot_vals[c];
                }
            }
        }
    }

    let mut inv = [[0.0_f64; 4]; 4];
    for r in 0..4 {
        for c in 0..4 {
            inv[r][c] = aug[r][4 + c];
        }
    }
    Ok(inv)
}

fn mat8_mul(a: &[[f64; 8]; 8], b: &[[f64; 8]; 8]) -> [[f64; 8]; 8] {
    let mut out = [[0.0_f64; 8]; 8];
    for i in 0..8 {
        for k in 0..8 {
            let aik = a[i][k];
            if aik == 0.0 {
                continue;
            }
            for j in 0..8 {
                out[i][j] += aik * b[k][j];
            }
        }
    }
    out
}

fn mat8_transpose(a: &[[f64; 8]; 8]) -> [[f64; 8]; 8] {
    let mut out = [[0.0_f64; 8]; 8];
    for i in 0..8 {
        for j in 0..8 {
            out[j][i] = a[i][j];
        }
    }
    out
}

fn symmetrize_8x8(p: &mut [[f64; 8]; 8]) {
    for i in 0..8 {
        for j in (i + 1)..8 {
            let avg = 0.5 * (p[i][j] + p[j][i]);
            p[i][j] = avg;
            p[j][i] = avg;
        }
    }
}

impl KalmanBBoxState {
    /// Initializes a new constant-velocity Kalman filter at `(cx, cy, w, h)` with zero velocity.
    #[must_use]
    pub fn new(cx: f64, cy: f64, w: f64, h: f64, init_pos_var: f64, init_vel_var: f64) -> Self {
        let mut p = [[0.0_f64; 8]; 8];
        for i in 0..4 {
            p[i][i] = init_pos_var;
            p[4 + i][4 + i] = init_vel_var;
        }
        Self {
            x: [cx, cy, w, h, 0.0, 0.0, 0.0, 0.0],
            p,
        }
    }

    /// Runs the constant-velocity prediction step for elapsed time `dt`.
    pub fn predict(&mut self, dt: f64, process_noise_pos: f64, process_noise_vel: f64) {
        let mut f = [[0.0_f64; 8]; 8];
        for (i, row) in f.iter_mut().enumerate() {
            row[i] = 1.0;
        }
        for i in 0..4 {
            f[i][4 + i] = dt;
            self.x[i] += self.x[4 + i] * dt;
        }
        self.x[2] = self.x[2].max(1.0);
        self.x[3] = self.x[3].max(1.0);

        let ft = mat8_transpose(&f);
        let mut fpft = mat8_mul(&mat8_mul(&f, &self.p), &ft);
        for i in 0..4 {
            fpft[i][i] += process_noise_pos;
            fpft[4 + i][4 + i] += process_noise_vel;
        }
        symmetrize_8x8(&mut fpft);
        self.p = fpft;
    }

    /// Performs the Joseph-form Kalman measurement update with explicit symmetrization:
    /// `P = (I - K H) P (I - K H)^T + K R K^T`.
    pub fn update(&mut self, meas: [f64; 4], meas_noise_var: f64) -> VfxResult<()> {
        let r_var = meas_noise_var.max(1.0e-9);
        // Measurement matrix H selects the first 4 state components [cx, cy, w, h].
        let mut s = [[0.0_f64; 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                s[i][j] = self.p[i][j];
            }
            s[i][i] += r_var;
        }
        let s_inv = invert_4x4(s)?;

        // Kalman gain K = P H^T S^-1 (8x4).
        let mut k = [[0.0_f64; 4]; 8];
        for i in 0..8 {
            for j in 0..4 {
                let mut sum = 0.0;
                for m in 0..4 {
                    sum += self.p[i][m] * s_inv[m][j];
                }
                k[i][j] = sum;
            }
        }

        // Innovation y = z - H x.
        let y = [
            meas[0] - self.x[0],
            meas[1] - self.x[1],
            meas[2] - self.x[2],
            meas[3] - self.x[3],
        ];
        for i in 0..8 {
            self.x[i] += k[i][0] * y[0] + k[i][1] * y[1] + k[i][2] * y[2] + k[i][3] * y[3];
        }
        self.x[2] = self.x[2].max(1.0);
        self.x[3] = self.x[3].max(1.0);

        // Joseph form: I_KH = I - K H.
        let mut i_kh = [[0.0_f64; 8]; 8];
        for i in 0..8 {
            i_kh[i][i] = 1.0;
            for j in 0..4 {
                i_kh[i][j] -= k[i][j];
            }
        }
        let i_kh_t = mat8_transpose(&i_kh);
        let mut p_new = mat8_mul(&mat8_mul(&i_kh, &self.p), &i_kh_t);

        // Add K R K^T (R = diag(r_var)).
        for i in 0..8 {
            for j in 0..8 {
                let krkt = r_var
                    * (k[i][0] * k[j][0]
                        + k[i][1] * k[j][1]
                        + k[i][2] * k[j][2]
                        + k[i][3] * k[j][3]);
                p_new[i][j] += krkt;
            }
        }
        symmetrize_8x8(&mut p_new);
        self.p = p_new;
        Ok(())
    }
}

/// Computes Intersection-over-Union (IoU) between two center-size boxes `[cx, cy, w, h]`.
#[must_use]
pub fn bbox_iou_cxcywh(a: [f64; 4], b: [f64; 4]) -> f64 {
    let ax0 = a[0] - 0.5 * a[2].max(0.0);
    let ay0 = a[1] - 0.5 * a[3].max(0.0);
    let ax1 = a[0] + 0.5 * a[2].max(0.0);
    let ay1 = a[1] + 0.5 * a[3].max(0.0);

    let bx0 = b[0] - 0.5 * b[2].max(0.0);
    let by0 = b[1] - 0.5 * b[3].max(0.0);
    let bx1 = b[0] + 0.5 * b[2].max(0.0);
    let by1 = b[1] + 0.5 * b[3].max(0.0);

    let ix0 = ax0.max(bx0);
    let iy0 = ay0.max(by0);
    let ix1 = ax1.min(bx1);
    let iy1 = ay1.min(by1);

    let inter = (ix1 - ix0).max(0.0) * (iy1 - iy0).max(0.0);
    let area_a = (ax1 - ax0).max(0.0) * (ay1 - ay0).max(0.0);
    let area_b = (bx1 - bx0).max(0.0) * (by1 - by0).max(0.0);
    let union = area_a + area_b - inter;
    if union <= 1.0e-12 {
        0.0
    } else {
        (inter / union).clamp(0.0, 1.0)
    }
}

/// Extracts a normalized 16-bin Rec. 709 luma histogram from an RGBA8 region `[x0, x1) x [y0, y1)`.
#[must_use]
pub fn extract_luma_hist16(
    rgba8: &[u8],
    width: u32,
    height: u32,
    x0: u32,
    y0: u32,
    x1: u32,
    y1: u32,
) -> [f64; LUMA_HIST_BINS] {
    let mut hist = [0.0_f64; LUMA_HIST_BINS];
    let Some(expected_len) = (width as usize)
        .checked_mul(height as usize)
        .and_then(|px| px.checked_mul(4))
    else {
        return hist;
    };
    if width == 0 || height == 0 || rgba8.len() < expected_len {
        return hist;
    }
    let sx0 = x0.min(width);
    let sx1 = x1.min(width);
    let sy0 = y0.min(height);
    let sy1 = y1.min(height);
    if sx0 >= sx1 || sy0 >= sy1 {
        return hist;
    }

    let mut total = 0.0_f64;
    let w = width as usize;
    for y in sy0..sy1 {
        let row_base = y as usize * w;
        for x in sx0..sx1 {
            let idx = (row_base + x as usize) * 4;
            let luma = 0.2126 * f64::from(rgba8[idx])
                + 0.7152 * f64::from(rgba8[idx + 1])
                + 0.0722 * f64::from(rgba8[idx + 2]);
            let bin = ((luma / 256.0) * LUMA_HIST_BINS as f64)
                .floor()
                .clamp(0.0, (LUMA_HIST_BINS - 1) as f64) as usize;
            hist[bin] += 1.0;
            total += 1.0;
        }
    }
    if total > 0.0 {
        let inv = 1.0 / total;
        for v in &mut hist {
            *v *= inv;
        }
    }
    hist
}

/// Computes the Bhattacharyya similarity coefficient `rho = sum(sqrt(p_b * q_b))` in `[0.0, 1.0]`.
#[must_use]
pub fn bhattacharyya_coeff(p: &[f64; LUMA_HIST_BINS], q: &[f64; LUMA_HIST_BINS]) -> f64 {
    let mut sum = 0.0_f64;
    for b in 0..LUMA_HIST_BINS {
        let prod = (p[b].max(0.0) * q[b].max(0.0)).sqrt();
        sum += prod;
    }
    sum.clamp(0.0, 1.0)
}
