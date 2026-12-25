// SPDX-License-Identifier: Apache-2.0

//! ITU-R BS.1770-5 4× oversampled polyphase FIR true-peak detector.
//!
//! Implements a Kaiser-windowed (`beta = 6.0`) 4-phase × 12-tap (48-tap total)
//! polyphase sinc interpolator with per-phase DC unity normalization and exact
//! symmetric mirror phases (`phase 1` ↔ `phase 3`, `phase 2` self-symmetric,
//! `phase 0` exact integer-sample pass-through).

use std::f64::consts::PI;

use crate::error::{AudioError, AudioResult};

/// Number of polyphase oversampling phases (4× ITU-R BS.1770-5).
pub const TP_FIR_PHASES: usize = 4;
/// Number of FIR filter taps per polyphase branch (`4 * 12 = 48` total taps).
pub const TP_FIR_TAPS_PER_PHASE: usize = 12;
/// Denormal flush threshold applied to intermediate and output sample magnitudes.
pub const TP_DENORMAL_FLUSH: f64 = 1e-24;
/// Finite dBTP floor returned for digital silence (all-zero or below-threshold audio).
pub const TP_SILENCE_FLOOR_DBTP: f64 = -120.0;
/// Kaiser window shape parameter controlling stopband attenuation vs. main-lobe width.
const KAISER_BETA: f64 = 6.0;
/// Maximum supported multichannel count matching `AudioError::InvalidChannelCount`.
const MAX_TP_CHANNELS: usize = 16;

/// Polyphase coefficient bank: `coeffs[phase][tap]`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct TruePeakFirBank {
    coeffs: [[f64; TP_FIR_TAPS_PER_PHASE]; TP_FIR_PHASES],
}

impl TruePeakFirBank {
    /// Builds the Kaiser-windowed (`beta = 6.0`) 4×12 polyphase sinc FIR bank
    /// with per-phase DC unity normalization.
    #[must_use]
    pub(crate) fn kaiser_4x12() -> Self {
        let mut coeffs = [[0.0_f64; TP_FIR_TAPS_PER_PHASE]; TP_FIR_PHASES];
        let denom_i0 = bessel_i0(KAISER_BETA);
        let center_tap = (TP_FIR_TAPS_PER_PHASE as f64 - 1.0) * 0.5; // 5.5
        let half_width = TP_FIR_TAPS_PER_PHASE as f64 * 0.5; // 6.0

        // Phase 0 evaluates at the exact integer sample instant (tap index 5).
        coeffs[0][5] = 1.0;

        // Phases 1, 2, 3 evaluate at fractional offsets 0.25, 0.50, 0.75 between
        // tap 5 and tap 6. Using symmetric Kaiser window centered at 5.5 yields:
        // - phase 2 strictly self-symmetric (h[j] == h[11 - j])
        // - phase 1 and phase 3 exact mirror reverses (h1[j] == h3[11 - j])
        for (phase, branch) in coeffs.iter_mut().enumerate().skip(1) {
            let frac = phase as f64 / TP_FIR_PHASES as f64;
            let mu = 5.0 + frac;
            let mut sum = 0.0_f64;
            for (j, tap) in branch.iter_mut().enumerate() {
                let d = j as f64 - mu;
                let sinc = if d.abs() < 1e-12 {
                    1.0
                } else {
                    (PI * d).sin() / (PI * d)
                };
                let r = (j as f64 - center_tap) / half_width;
                let arg = (1.0 - r * r).max(0.0).sqrt();
                let window = bessel_i0(KAISER_BETA * arg) / denom_i0;
                let w = sinc * window;
                *tap = w;
                sum += w;
            }
            if sum.abs() > TP_DENORMAL_FLUSH {
                let inv = 1.0 / sum;
                for tap in branch.iter_mut() {
                    *tap *= inv;
                }
            }
        }

        Self { coeffs }
    }

    /// Returns the raw normalized coefficient array for inspection/testing.
    #[cfg(test)]
    #[must_use]
    pub(crate) const fn coeffs(&self) -> &[[f64; TP_FIR_TAPS_PER_PHASE]; TP_FIR_PHASES] {
        &self.coeffs
    }

    /// Evaluates the 4× oversampled peak magnitude for frame `frame_idx` on `channel`.
    #[inline]
    fn frame_channel_peak_4x(
        &self,
        samples: &[f32],
        frames: usize,
        channels: usize,
        frame_idx: usize,
        channel: usize,
    ) -> f64 {
        let base = frame_idx as isize - 5;
        let mut max_abs = 0.0_f64;

        // Gather the 12-tap window once per frame/channel with zero-padding outside bounds.
        let mut window = [0.0_f64; TP_FIR_TAPS_PER_PHASE];
        for (j, slot) in window.iter_mut().enumerate() {
            let idx = base + j as isize;
            if idx >= 0 && (idx as usize) < frames {
                let raw = f64::from(samples[idx as usize * channels + channel]);
                *slot = flush_denormal_f64(raw);
            }
        }

        // Phase 0 is exact integer sample at window[5].
        let p0 = window[5].abs();
        if p0 > max_abs {
            max_abs = p0;
        }

        // Phases 1..4 compute inter-sample reconstructed values via polyphase FIR.
        for branch in self.coeffs.iter().skip(1) {
            let mut acc = 0.0_f64;
            for j in 0..TP_FIR_TAPS_PER_PHASE {
                acc += branch[j] * window[j];
            }
            let mag = flush_denormal_f64(acc).abs();
            if mag > max_abs {
                max_abs = mag;
            }
        }
        max_abs
    }
}

/// Computes the modified Bessel function of the first kind, order zero (`I0(x)`).
fn bessel_i0(x: f64) -> f64 {
    let half_x_sq = (x * 0.5) * (x * 0.5);
    let mut term = 1.0_f64;
    let mut sum = 1.0_f64;
    for k in 1..=32 {
        let kf = k as f64;
        term *= half_x_sq / (kf * kf);
        sum += term;
        if term < sum * 1e-16 {
            break;
        }
    }
    sum
}

/// Flushes subnormal/denormal magnitudes below [`TP_DENORMAL_FLUSH`] to exact `0.0`.
#[inline]
pub(crate) fn flush_denormal_f64(v: f64) -> f64 {
    if v.abs() < TP_DENORMAL_FLUSH { 0.0 } else { v }
}

/// Converts a linear peak amplitude to dBTP using [`TP_SILENCE_FLOOR_DBTP`] for silence.
#[inline]
pub(crate) fn linear_to_dbtp(linear_peak: f64) -> f64 {
    if linear_peak <= TP_DENORMAL_FLUSH {
        TP_SILENCE_FLOOR_DBTP
    } else {
        (20.0 * linear_peak.log10()).max(TP_SILENCE_FLOOR_DBTP)
    }
}

/// Validates channel count, interleaved buffer alignment, and finite samples.
pub(crate) fn validate_tp_buffer(samples: &[f32], channels: usize) -> AudioResult<()> {
    if channels == 0 || channels > MAX_TP_CHANNELS {
        let ch_u32 = u32::try_from(channels).unwrap_or(u32::MAX);
        return Err(AudioError::InvalidChannelCount(ch_u32));
    }
    if !samples.len().is_multiple_of(channels) {
        return Err(AudioError::InvalidBufferLayout(format!(
            "sample count {} is not divisible by channel count {channels}",
            samples.len()
        )));
    }
    if let Some((idx, val)) = samples.iter().enumerate().find(|(_, v)| !v.is_finite()) {
        return Err(AudioError::InvalidArgument(format!(
            "non-finite sample ({val}) at index {idx}"
        )));
    }
    Ok(())
}

/// Computes the multichannel-linked 4× polyphase FIR linear peak envelope per frame.
#[must_use]
pub(crate) fn linked_true_peak_envelope_4x(samples: &[f32], channels: usize) -> Vec<f64> {
    let frames = samples.len() / channels;
    if frames == 0 {
        return Vec::new();
    }
    let bank = TruePeakFirBank::kaiser_4x12();
    let mut envelope = Vec::with_capacity(frames);
    for frame_idx in 0..frames {
        let mut frame_peak = 0.0_f64;
        for ch in 0..channels {
            let ch_peak = bank.frame_channel_peak_4x(samples, frames, channels, frame_idx, ch);
            if ch_peak > frame_peak {
                frame_peak = ch_peak;
            }
        }
        envelope.push(flush_denormal_f64(frame_peak));
    }
    envelope
}

/// Measures ITU-R BS.1770-5 true peak in dBTP using a 4× oversampled
/// Kaiser-windowed (`beta = 6.0`, 48-tap) polyphase sinc FIR detector.
///
/// Digital silence (empty buffer or peak below [`TP_DENORMAL_FLUSH`]) returns
/// [`TP_SILENCE_FLOOR_DBTP`] (`-120.0` dBTP) as a finite, serialization-safe floor.
pub fn measure_true_peak_4x_bs1770(samples: &[f32], channels: usize) -> AudioResult<f64> {
    validate_tp_buffer(samples, channels)?;
    if samples.is_empty() {
        return Ok(TP_SILENCE_FLOOR_DBTP);
    }
    let envelope = linked_true_peak_envelope_4x(samples, channels);
    let max_peak = envelope.into_iter().fold(0.0_f64, f64::max);
    Ok(linear_to_dbtp(max_peak))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kaiser_4x12_phases_are_dc_unity_and_symmetric() {
        let bank = TruePeakFirBank::kaiser_4x12();
        let c = bank.coeffs();
        for (p, branch) in c.iter().enumerate() {
            let sum: f64 = branch.iter().sum();
            assert!((sum - 1.0).abs() < 1e-12, "phase {p} DC sum = {sum}");
        }
        // Phase 2 is self-symmetric; phase 1 and phase 3 are mirror reverses.
        for j in 0..TP_FIR_TAPS_PER_PHASE {
            let m = TP_FIR_TAPS_PER_PHASE - 1 - j;
            assert!((c[2][j] - c[2][m]).abs() < 1e-12);
            assert!((c[1][j] - c[3][m]).abs() < 1e-12);
        }
    }
}
