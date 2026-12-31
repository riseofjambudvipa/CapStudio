// SPDX-License-Identifier: Apache-2.0

//! Milestone 32.3 — Stationary Levinson-Durbin AR(p) Room-Tone Matcher & Synthesizer.
//!
//! Fits an order-`p` (`12..=24`) autoregressive all-pole filter to quiet room-tone spans
//! with diagonal loading and PARCOR reflection-coefficient clamping (`|k_m| <= 0.995`)
//! to guarantee strict BIBO stability when filling hard edit gaps.

use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};

/// Minimum supported AR(p) order for room-tone modeling.
pub const MIN_ROOM_TONE_AR_ORDER: usize = 8;
/// Maximum supported AR(p) order for room-tone modeling.
pub const MAX_ROOM_TONE_AR_ORDER: usize = 24;
/// Maximum reflection coefficient magnitude for strict filter stability.
pub const MAX_PARCOR_STABILITY: f64 = 0.995;

/// Fitted stationary AR(p) room-tone spectral model.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoomToneArModel {
    /// AR order `p`.
    pub order: usize,
    /// AR predictor coefficients `a[1..=p]` (`y[n] = e[n] - sum a[k]*y[n-k]`).
    pub ar_coeffs: Vec<f64>,
    /// Residual white-noise standard deviation.
    pub innovation_std: f64,
    /// Measured RMS of the source room-tone excerpt.
    pub target_rms: f64,
    /// Maximum reflection coefficient `|k_m|` observed (guaranteed `<= 0.995`).
    pub max_parcor: f64,
}

/// Fits a stable Levinson-Durbin AR(`order`) model to a mono room-tone excerpt.
pub fn fit_room_tone_ar_model(samples: &[f32], order: usize) -> AudioResult<RoomToneArModel> {
    if !(MIN_ROOM_TONE_AR_ORDER..=MAX_ROOM_TONE_AR_ORDER).contains(&order) {
        return Err(AudioError::InvalidArgument(format!(
            "room-tone AR order {order} must be in {MIN_ROOM_TONE_AR_ORDER}..={MAX_ROOM_TONE_AR_ORDER}"
        )));
    }
    if samples.len() < order * 4 {
        return Err(AudioError::InvalidArgument(format!(
            "room-tone excerpt needs at least {} samples, got {}",
            order * 4,
            samples.len()
        )));
    }

    if samples.iter().any(|s| !s.is_finite()) {
        return Err(AudioError::InvalidArgument("room-tone excerpt contains non-finite samples".to_owned()));
    }
    let n = samples.len();
    let mean = samples.iter().map(|&s| f64::from(s)).sum::<f64>() / n as f64;
    let mut windowed = Vec::with_capacity(n);
    let mut energy = 0.0_f64;
    for (i, &s) in samples.iter().enumerate() {
        let centered = f64::from(s) - mean;
        energy += centered * centered;
        let w = 0.5 * (1.0 - (std::f64::consts::TAU * i as f64 / (n - 1) as f64).cos());
        windowed.push(centered * w);
    }
    let target_rms = (energy / n as f64).sqrt();

    // Autocorrelation r[0..=order] with diagonal loading 1e-6 for numerical conditioning.
    let mut r = vec![0.0_f64; order + 1];
    for lag in 0..=order {
        let mut acc = 0.0_f64;
        for i in lag..n {
            acc += windowed[i] * windowed[i - lag];
        }
        r[lag] = acc / n as f64;
    }
    r[0] += 1e-6;

    // Levinson-Durbin recursion with PARCOR stability guard |k_m| <= 0.995.
    let mut a = vec![0.0_f64; order + 1];
    let mut a_prev = vec![0.0_f64; order + 1];
    let mut err = r[0];
    let mut max_parcor = 0.0_f64;

    for m in 1..=order {
        let mut acc = r[m];
        for j in 1..m {
            acc += a[j] * r[m - j];
        }
        let raw_k = if err > 1e-12 { -acc / err } else { 0.0 };
        let k_m = raw_k.clamp(-MAX_PARCOR_STABILITY, MAX_PARCOR_STABILITY);
        max_parcor = max_parcor.max(k_m.abs());

        a_prev[1..m].copy_from_slice(&a[1..m]);
        a[m] = k_m;
        for j in 1..m {
            a[j] = a_prev[j] + k_m * a_prev[m - j];
        }
        err *= (1.0 - k_m * k_m).max(1e-6);
    }

    Ok(RoomToneArModel {
        order,
        ar_coeffs: a[1..=order].to_vec(),
        innovation_std: err.max(0.0).sqrt(),
        target_rms,
        max_parcor,
    })
}

/// Synthesizes `num_samples` of deterministic room-tone audio matching `model`
/// with raised-cosine fade-in/fade-out splice edges (`fade_samples`).
pub fn synthesize_room_tone_ar(
    model: &RoomToneArModel,
    num_samples: usize,
    fade_samples: usize,
    seed: u64,
) -> AudioResult<Vec<f32>> {
    const MAX_ROOM_TONE_SAMPLES: usize = 48_000 * 60;
    if num_samples == 0 || num_samples > MAX_ROOM_TONE_SAMPLES {
        return Err(AudioError::InvalidArgument(format!(
            "num_samples must be in 1..={MAX_ROOM_TONE_SAMPLES}"
        )));
    }
    if !model.innovation_std.is_finite()
        || !model.target_rms.is_finite()
        || model.ar_coeffs.iter().any(|c| !c.is_finite())
    {
        return Err(AudioError::InvalidArgument(
            "room-tone model contains non-finite parameters".to_owned(),
        ));
    }
    let p = model.order;
    if model.ar_coeffs.len() != p {
        return Err(AudioError::InvalidArgument(
            "ar_coeffs length mismatch with order".to_owned(),
        ));
    }

    // Deterministic xorshift64* PRNG + Irwin-Hall approximate Gaussian (zero external deps).
    let mut state = seed ^ 0x9E37_79B9_7F4A_7C15;
    let mut next_gauss = || -> f64 {
        let mut sum = 0.0_f64;
        for _ in 0..6 {
            state ^= state >> 12;
            state ^= state << 25;
            state ^= state >> 27;
            let u = ((state.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64)
                * (1.0 / ((1_u64 << 53) as f64));
            sum += u;
        }
        // Mean 3.0, variance 6/12 = 0.5 => scale by sqrt(2) for unit variance.
        (sum - 3.0) * std::f64::consts::SQRT_2
    };

    let warmup = p * 8;
    let mut hist = vec![0.0_f64; p];
    let mut raw = Vec::with_capacity(num_samples);
    let mut energy = 0.0_f64;

    let total_steps = warmup.checked_add(num_samples).ok_or_else(|| AudioError::InvalidArgument("room-tone sample count overflow".to_owned()))?;
    for idx in 0..total_steps {
        let mut y = next_gauss() * model.innovation_std;
        for k in 0..p {
            y -= model.ar_coeffs[k] * hist[k];
        }
        if y.abs() < 1e-24 {
            y = 0.0;
        }
        y = y.clamp(-1.0, 1.0);
        for k in (1..p).rev() {
            hist[k] = hist[k - 1];
        }
        if p > 0 {
            hist[0] = y;
        }
        if idx >= warmup {
            energy += y * y;
            raw.push(y);
        }
    }

    let gen_rms = (energy / num_samples as f64).sqrt();
    let gain = if gen_rms > 1e-9 && model.target_rms > 0.0 {
        (model.target_rms / gen_rms).clamp(0.0, 4.0)
    } else {
        1.0
    };

    let fade = fade_samples.min(num_samples / 2);
    let mut out = Vec::with_capacity(num_samples);
    for (i, &v) in raw.iter().enumerate() {
        let mut env = 1.0_f64;
        if fade > 0 && i < fade {
            env = 0.5 * (1.0 - (std::f64::consts::PI * i as f64 / fade as f64).cos());
        } else if fade > 0 && i >= num_samples - fade {
            let rem = num_samples - 1 - i;
            env = 0.5 * (1.0 - (std::f64::consts::PI * rem as f64 / fade as f64).cos());
        }
        out.push((v * gain * env).clamp(-1.0, 1.0) as f32);
    }
    Ok(out)
}
