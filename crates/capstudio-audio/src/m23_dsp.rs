// SPDX-License-Identifier: Apache-2.0

//! Shared pure-Rust DSP primitives for Milestone 23 audio modules:
//! - In-place radix-2 Cooley-Tukey FFT (zero external deps, deterministic).
//! - Transposed Direct Form II (`f64` internal state, denormal-flushed) RBJ biquad.

use std::f64::consts::TAU;

use crate::error::{AudioError, AudioResult};

/// Denormal flushing threshold applied to `f64` filter state and output samples.
pub const DENORMAL_FLUSH_THRESHOLD: f64 = 1e-24;

/// Flushes non-finite or subnormal (`|x| < 1e-24`) values to `0.0`.
#[inline]
pub(crate) fn flush_denormal(x: f64) -> f64 {
    if !x.is_finite() || x.abs() < DENORMAL_FLUSH_THRESHOLD {
        0.0
    } else {
        x
    }
}

/// In-place pure-Rust radix-2 Cooley-Tukey FFT (`inverse = true` applies `1/N` scaling).
pub(crate) fn radix2_fft_inplace(re: &mut [f64], im: &mut [f64], inverse: bool) -> AudioResult<()> {
    let n = re.len();
    if n == 0 || n != im.len() || !n.is_power_of_two() {
        return Err(AudioError::InvalidArgument(
            "FFT buffer length must be a non-zero power of two".to_string(),
        ));
    }
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let sign = if inverse { 1.0 } else { -1.0 };
    let mut len = 2usize;
    while len <= n {
        let half = len >> 1;
        let angle = sign * TAU / len as f64;
        let (wlen_sin, wlen_cos) = angle.sin_cos();
        let mut start = 0usize;
        while start < n {
            let (mut wr, mut wi) = (1.0_f64, 0.0_f64);
            for k in 0..half {
                let u = start + k;
                let v = u + half;
                let tr = re[v] * wr - im[v] * wi;
                let ti = re[v] * wi + im[v] * wr;
                re[v] = re[u] - tr;
                im[v] = im[u] - ti;
                re[u] += tr;
                im[u] += ti;
                let next_wr = wr * wlen_cos - wi * wlen_sin;
                wi = wr * wlen_sin + wi * wlen_cos;
                wr = next_wr;
            }
            start += len;
        }
        len <<= 1;
    }
    if inverse {
        let inv_n = 1.0 / n as f64;
        for (r, i) in re.iter_mut().zip(im.iter_mut()) {
            *r *= inv_n;
            *i *= inv_n;
        }
    }
    Ok(())
}

/// Transposed Direct Form II RBJ biquad with `f64` internal state and denormal flushing.
#[derive(Clone, Copy)]
pub(crate) struct BiquadTdf2 {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    z1: f64,
    z2: f64,
}

impl BiquadTdf2 {
    pub(crate) fn identity() -> Self {
        Self { b0: 1.0, b1: 0.0, b2: 0.0, a1: 0.0, a2: 0.0, z1: 0.0, z2: 0.0 }
    }

    pub(crate) fn set_peaking(&mut self, sr: f64, freq_hz: f64, q: f64, gain_db: f64) {
        let fc = freq_hz.clamp(20.0, sr * 0.45);
        let q_safe = q.clamp(0.1, 20.0);
        let a = 10.0_f64.powf(gain_db / 40.0);
        let (sin_w0, cos_w0) = (TAU * fc / sr).sin_cos();
        let alpha = sin_w0 / (2.0 * q_safe);
        let a0 = 1.0 + alpha / a;
        self.b0 = (1.0 + alpha * a) / a0;
        self.b1 = (-2.0 * cos_w0) / a0;
        self.b2 = (1.0 - alpha * a) / a0;
        self.a1 = (-2.0 * cos_w0) / a0;
        self.a2 = (1.0 - alpha / a) / a0;
    }

    pub(crate) fn bandpass(sr: f64, freq_hz: f64, q: f64) -> Self {
        let fc = freq_hz.clamp(20.0, sr * 0.45);
        let (sin_w0, cos_w0) = (TAU * fc / sr).sin_cos();
        let alpha = sin_w0 / (2.0 * q.clamp(0.1, 20.0));
        let a0 = 1.0 + alpha;
        Self { b0: alpha / a0, b1: 0.0, b2: -alpha / a0, a1: (-2.0 * cos_w0) / a0, a2: (1.0 - alpha) / a0, z1: 0.0, z2: 0.0 }
    }

    pub(crate) fn highpass(sr: f64, freq_hz: f64, q: f64) -> Self {
        let fc = freq_hz.clamp(20.0, sr * 0.45);
        let (sin_w0, cos_w0) = (TAU * fc / sr).sin_cos();
        let alpha = sin_w0 / (2.0 * q);
        let a0 = 1.0 + alpha;
        Self { b0: (0.5 * (1.0 + cos_w0)) / a0, b1: (-(1.0 + cos_w0)) / a0, b2: (0.5 * (1.0 + cos_w0)) / a0, a1: (-2.0 * cos_w0) / a0, a2: (1.0 - alpha) / a0, z1: 0.0, z2: 0.0 }
    }

    pub(crate) fn lowpass(sr: f64, freq_hz: f64, q: f64) -> Self {
        let fc = freq_hz.clamp(20.0, sr * 0.45);
        let (sin_w0, cos_w0) = (TAU * fc / sr).sin_cos();
        let alpha = sin_w0 / (2.0 * q);
        let a0 = 1.0 + alpha;
        Self { b0: (0.5 * (1.0 - cos_w0)) / a0, b1: (1.0 - cos_w0) / a0, b2: (0.5 * (1.0 - cos_w0)) / a0, a1: (-2.0 * cos_w0) / a0, a2: (1.0 - alpha) / a0, z1: 0.0, z2: 0.0 }
    }

    #[inline]
    pub(crate) fn process(&mut self, x: f64) -> f64 {
        let y = flush_denormal(self.b0 * x + self.z1);
        self.z1 = flush_denormal(self.b1 * x - self.a1 * y + self.z2);
        self.z2 = flush_denormal(self.b2 * x - self.a2 * y);
        y
    }
}
