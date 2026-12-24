// SPDX-License-Identifier: Apache-2.0

//! Low-level `f64` DSP primitives for Broadcast Audio Restoration (M26.3):
//! - Cascaded TDF-II RBJ notch filter bank for 50/60 Hz harmonics
//! - Burg maximum-entropy AR/LPC reflection estimator (`order 4..=32`, `|k_m| < 1`)
//! - Robust MAD residual click detector
//! - Cholesky-solved LSAR gap interpolator with `+1e-9 I` Tikhonov ridge
//! - C1 Hermite cubic overshoot fallback (`<= +6 dB`)

use std::f64::consts::TAU;

use crate::error::{AudioError, AudioResult};
use crate::m23_dsp::flush_denormal;

/// Maximum contiguous samples repaired in a single click or clip gap (DoS cap).
pub const MAX_CLICK_RUN: usize = 128;

/// Tikhonov regularization ridge added to the LSAR normal matrix diagonal.
const LSAR_RIDGE: f64 = 1e-9;

/// Upper bound applied to Burg reflection coefficients to guarantee stability.
const MAX_REFLECTION_COEFF: f64 = 0.99999;

/// Transposed Direct Form II `f64` RBJ notch biquad with denormal flushing.
#[derive(Debug, Clone, Copy)]
pub(crate) struct RbjNotch {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    z1: f64,
    z2: f64,
}

impl RbjNotch {
    pub(crate) fn new(sample_rate_hz: f64, freq_hz: f64, q: f64) -> Self {
        let (sin_w0, cos_w0) = (TAU * freq_hz / sample_rate_hz).sin_cos();
        let alpha = sin_w0 / (2.0 * q);
        let a0 = 1.0 + alpha;
        let b0 = 1.0 / a0;
        let b1 = (-2.0 * cos_w0) / a0;
        Self { b0, b1, b2: b0, a1: b1, a2: (1.0 - alpha) / a0, z1: 0.0, z2: 0.0 }
    }

    #[inline]
    pub(crate) fn process(&mut self, x: f64) -> f64 {
        let y = flush_denormal(self.b0 * x + self.z1);
        self.z1 = flush_denormal(self.b1 * x - self.a1 * y + self.z2);
        self.z2 = flush_denormal(self.b2 * x - self.a2 * y);
        y
    }
}

/// Cascaded RBJ notch filter bank targeting harmonics `k = 1..=K` (`f_k < 0.45 * sr`).
#[derive(Debug, Clone)]
pub(crate) struct NotchBank {
    stages: Vec<RbjNotch>,
}

impl NotchBank {
    pub(crate) fn new(sample_rate_hz: f64, fundamental_hz: f64, harmonics: usize, q: f64) -> Self {
        let nyquist_guard = 0.45 * sample_rate_hz;
        let mut stages = Vec::with_capacity(harmonics);
        for k in 1..=harmonics {
            let fk = fundamental_hz * (k as f64);
            if fk >= nyquist_guard {
                break;
            }
            stages.push(RbjNotch::new(sample_rate_hz, fk, q));
        }
        Self { stages }
    }

    pub(crate) fn len(&self) -> usize {
        self.stages.len()
    }

    #[inline]
    pub(crate) fn process(&mut self, mut x: f64) -> f64 {
        for stage in &mut self.stages {
            x = stage.process(x);
        }
        x
    }
}

/// 4th-order Butterworth high-pass filter (two cascaded TDF-II RBJ sections).
#[derive(Debug, Clone, Copy)]
pub(crate) struct HighPass4 {
    s1: HpBiquad,
    s2: HpBiquad,
}

#[derive(Debug, Clone, Copy)]
struct HpBiquad { b0: f64, b1: f64, b2: f64, a1: f64, a2: f64, z1: f64, z2: f64 }

impl HpBiquad {
    fn new(sample_rate_hz: f64, freq_hz: f64, q: f64) -> Self {
        let fc = freq_hz.clamp(20.0, sample_rate_hz * 0.45);
        let (sin_w0, cos_w0) = (TAU * fc / sample_rate_hz).sin_cos();
        let alpha = sin_w0 / (2.0 * q);
        let a0 = 1.0 + alpha;
        let c = (1.0 + cos_w0) * 0.5;
        Self { b0: c / a0, b1: (-2.0 * c) / a0, b2: c / a0, a1: (-2.0 * cos_w0) / a0, a2: (1.0 - alpha) / a0, z1: 0.0, z2: 0.0 }
    }

    #[inline]
    fn process(&mut self, x: f64) -> f64 {
        let y = flush_denormal(self.b0 * x + self.z1);
        self.z1 = flush_denormal(self.b1 * x - self.a1 * y + self.z2);
        self.z2 = flush_denormal(self.b2 * x - self.a2 * y);
        y
    }
}

impl HighPass4 {
    /// Butterworth 4th-order section Q factors: `1/(2*cos(pi/8))` and `1/(2*cos(3*pi/8))`.
    pub(crate) fn new(sample_rate_hz: f64, freq_hz: f64) -> Self {
        const Q1: f64 = 0.541_196_100_146_197;
        const Q2: f64 = 1.306_562_964_876_376_4;
        Self {
            s1: HpBiquad::new(sample_rate_hz, freq_hz, Q1),
            s2: HpBiquad::new(sample_rate_hz, freq_hz, Q2),
        }
    }

    #[inline]
    pub(crate) fn process(&mut self, x: f64) -> f64 {
        let y = self.s1.process(x);
        self.s2.process(y)
    }
}

/// Estimates stable AR/LPC coefficients `a[0..=order]` (`a[0] = 1.0`) using
/// Burg's maximum-entropy reflection-coefficient recursion (`|k_m| < 1`).
pub(crate) fn burg_ar_coefficients(signal: &[f64], order: usize) -> Vec<f64> {
    let n = signal.len();
    let mut a = vec![0.0_f64; order + 1];
    a[0] = 1.0;
    if order == 0 || n <= order + 1 {
        return a;
    }

    let mut f: Vec<f64> = signal.to_vec();
    let mut b: Vec<f64> = signal.to_vec();
    let mut a_prev = vec![0.0_f64; order + 1];

    for m in 1..=order {
        let mut num = 0.0_f64;
        let mut den = 0.0_f64;
        for i in m..n {
            let fi = f[i];
            let bi = b[i - 1];
            num += fi * bi;
            den += fi * fi + bi * bi;
        }
        if den <= 1e-20 || !den.is_finite() {
            break;
        }
        let k = (-2.0 * num / den).clamp(-MAX_REFLECTION_COEFF, MAX_REFLECTION_COEFF);

        a_prev[..=m].copy_from_slice(&a[..=m]);
        a[m] = k;
        for i in 1..m {
            a[i] = a_prev[i] + k * a_prev[m - i];
        }

        // Update forward/backward prediction errors in reverse to avoid aliasing.
        for i in (m..n).rev() {
            let fi = f[i];
            let bi = b[i - 1];
            f[i] = fi + k * bi;
            b[i] = bi + k * fi;
        }
    }

    a
}

/// Computes the AR prediction error residual `e[n] = sum_{k=0}^{p} a[k] * x[n - k]`.
pub(crate) fn ar_residual(signal: &[f64], ar_a: &[f64]) -> Vec<f64> {
    let p = ar_a.len().saturating_sub(1);
    let mut res = vec![0.0_f64; signal.len()];
    if signal.len() <= p {
        return res;
    }
    for n in p..signal.len() {
        let mut sum = 0.0_f64;
        for (k, &ak) in ar_a.iter().enumerate() {
            sum += ak * signal[n - k];
        }
        res[n] = sum;
    }
    res
}

/// Computes the median absolute deviation (MAD) of a non-empty slice of absolute values.
pub(crate) fn median_abs(values: &[f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let mut sorted: Vec<f64> = values.iter().map(|v| v.abs()).collect();
    let mid = sorted.len() / 2;
    sorted.select_nth_unstable_by(mid, |a, b| a.total_cmp(b));
    let med_hi = sorted[mid];
    if sorted.len() % 2 == 1 {
        med_hi
    } else {
        let mut max_lo = 0.0_f64;
        for &v in &sorted[..mid] {
            if v > max_lo {
                max_lo = v;
            }
        }
        0.5 * (max_lo + med_hi)
    }
}

/// Detects contiguous outlier runs `[start, end)` from AR residuals using MAD thresholding.
/// Returns `(runs_to_repair, skipped_long_bursts)`.
pub(crate) fn detect_click_runs(
    signal: &[f64],
    ar_a: &[f64],
    threshold_sigma: f64,
    max_click_run: usize,
) -> (Vec<(usize, usize)>, usize) {
    let p = ar_a.len().saturating_sub(1);
    if signal.len() <= p + 2 {
        return (Vec::new(), 0);
    }
    let res = ar_residual(signal, ar_a);
    let mad = median_abs(&res[p..]);
    let sigma = (1.4826 * mad).max(1e-7);
    let threshold = threshold_sigma * sigma;

    let mut flagged = vec![false; signal.len()];
    for n in p..signal.len() {
        if res[n].abs() > threshold {
            flagged[n] = true;
        }
    }

    collect_runs(&flagged, max_click_run)
}

/// Groups a boolean mask into contiguous `(start, end)` intervals, capping at `max_run`.
pub(crate) fn collect_runs(mask: &[bool], max_run: usize) -> (Vec<(usize, usize)>, usize) {
    let mut runs = Vec::new();
    let mut skipped = 0usize;
    let mut i = 0usize;
    let n = mask.len();
    while i < n {
        if !mask[i] {
            i += 1;
            continue;
        }
        let start = i;
        while i < n && mask[i] {
            i += 1;
        }
        let len = i - start;
        if len > max_run {
            skipped += 1;
        } else {
            runs.push((start, i));
        }
    }
    (runs, skipped)
}

/// Solves symmetric positive-definite linear system `mat * u = rhs` via Cholesky `L L^T`.
fn cholesky_solve_spd(mat: &[f64], rhs: &[f64], n: usize) -> Option<Vec<f64>> {
    let mut l = vec![0.0_f64; n * n];
    for i in 0..n {
        for j in 0..=i {
            let mut sum = mat[i * n + j];
            for k in 0..j {
                sum -= l[i * n + k] * l[j * n + k];
            }
            if i == j {
                if sum <= 0.0 || !sum.is_finite() {
                    return None;
                }
                l[i * n + j] = sum.sqrt();
            } else {
                l[i * n + j] = sum / l[j * n + j];
            }
        }
    }

    // Forward substitution: L y = rhs
    let mut y = vec![0.0_f64; n];
    for i in 0..n {
        let mut sum = rhs[i];
        for k in 0..i {
            sum -= l[i * n + k] * y[k];
        }
        y[i] = sum / l[i * n + i];
    }

    // Backward substitution: L^T u = y
    let mut u = vec![0.0_f64; n];
    for i in (0..n).rev() {
        let mut sum = y[i];
        for k in (i + 1)..n {
            sum -= l[k * n + i] * u[k];
        }
        let val = sum / l[i * n + i];
        if !val.is_finite() {
            return None;
        }
        u[i] = val;
    }
    Some(u)
}

/// Solves Godsill & Rayner LSAR gap interpolation for `signal[start..end]` with
/// `+1e-9 I` Tikhonov ridge. Falls back to C1 Hermite cubic if overshoot exceeds
/// `overshoot_ratio` or Cholesky fails. Returns `(repaired, used_hermite_fallback)`.
pub(crate) fn repair_gap_lsar(
    signal: &[f64],
    ar_a: &[f64],
    start: usize,
    end: usize,
    overshoot_ratio: f64,
) -> AudioResult<(Vec<f64>, bool)> {
    let gap_len = end.saturating_sub(start);
    if gap_len == 0 || gap_len > MAX_CLICK_RUN || end > signal.len() {
        return Err(AudioError::InvalidArgument(format!(
            "gap [{start}, {end}) exceeds MAX_CLICK_RUN ({MAX_CLICK_RUN}) or buffer bounds"
        )));
    }
    let p = ar_a.len().saturating_sub(1);
    let mut h = vec![0.0_f64; gap_len * gap_len];
    let mut rhs = vec![0.0_f64; gap_len];

    let r_start = start.max(p);
    let r_end = (end + p).min(signal.len());

    for r in r_start..r_end {
        let mut known_sum = 0.0_f64;
        for (j, &aj) in ar_a.iter().enumerate() {
            let idx = r - j;
            if idx < start || idx >= end {
                known_sum += aj * signal[idx];
            }
        }
        for (j1, &a1) in ar_a.iter().enumerate() {
            let idx1 = r - j1;
            if idx1 < start || idx1 >= end {
                continue;
            }
            let u1 = idx1 - start;
            rhs[u1] -= a1 * known_sum;
            for (j2, &a2) in ar_a.iter().enumerate() {
                let idx2 = r - j2;
                if idx2 < start || idx2 >= end {
                    continue;
                }
                let u2 = idx2 - start;
                h[u1 * gap_len + u2] += a1 * a2;
            }
        }
    }

    for i in 0..gap_len {
        h[i * gap_len + i] += LSAR_RIDGE;
    }

    let left_val = if start > 0 { signal[start - 1] } else { 0.0 };
    let right_val = if end < signal.len() { signal[end] } else { 0.0 };
    let ref_amp = left_val.abs().max(right_val.abs()).max(1e-4);
    let max_allowed = ref_amp * overshoot_ratio;

    if let Some(u) = cholesky_solve_spd(&h, &rhs, gap_len) {
        let within_bounds = u.iter().all(|v| v.is_finite() && v.abs() <= max_allowed);
        if within_bounds {
            return Ok((u, false));
        }
    }

    let fallback = hermite_cubic_gap(signal, start, end, max_allowed);
    Ok((fallback, true))
}

/// C1 Hermite cubic interpolation fallback across `[start, end)` clamped to `±max_abs`.
pub(crate) fn hermite_cubic_gap(
    signal: &[f64],
    start: usize,
    end: usize,
    max_abs: f64,
) -> Vec<f64> {
    let gap_len = end.saturating_sub(start);
    let n = signal.len();
    let y0 = if start > 0 { signal[start - 1] } else { 0.0 };
    let y1 = if end < n { signal[end] } else { y0 };
    let m0 = if start >= 2 {
        signal[start - 1] - signal[start - 2]
    } else {
        0.0
    };
    let m1 = if end + 1 < n {
        signal[end + 1] - signal[end]
    } else {
        0.0
    };
    let span = (gap_len + 1) as f64;
    let d0 = m0 * span;
    let d1 = m1 * span;

    let mut out = Vec::with_capacity(gap_len);
    for i in 0..gap_len {
        let t = (i + 1) as f64 / span;
        let t2 = t * t;
        let t3 = t2 * t;
        let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
        let h10 = t3 - 2.0 * t2 + t;
        let h01 = -2.0 * t3 + 3.0 * t2;
        let h11 = t3 - t2;
        let val = h00 * y0 + h10 * d0 + h01 * y1 + h11 * d1;
        out.push(val.clamp(-max_abs, max_abs));
    }
    out
}
