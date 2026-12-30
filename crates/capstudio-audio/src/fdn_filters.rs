// SPDX-License-Identifier: Apache-2.0

//! Low-level DSP building blocks for the M25.3 True-Stereo 8-Line Householder FDN Reverb:
//! - Mutually prime delay-line length selection
//! - Circular delay lines with linear fractional interpolation and denormal flush
//! - Jot (1991) 1-pole per-line absorption damping filters for independent low/high RT60
//! - Orthogonal 8x8 Householder feedback mixing matrix (`O(N)` per sample)
//! - Stereo tapped early-reflection network
//! - ISO 3382 Schroeder `T30`-extrapolated `RT60` and stereo decorrelation analyzer

use std::f64::consts::TAU;
use crate::error::{AudioError, AudioResult};
/// Number of parallel feedback delay lines in the Householder FDN.
pub const FDN_LINE_COUNT: usize = 8;

/// Denormal flush threshold (`|x| < 1e-24 => 0.0`) preventing subnormal CPU stalls.
pub const FDN_DENORMAL_THRESHOLD: f64 = 1e-24;

/// Maximum single delay-line length in samples (~420 ms at 192 kHz).
pub const MAX_DELAY_LINE_SAMPLES: usize = 81_920;

/// Base delay times (ms) at `room_size = 1.0`, logarithmically spaced to maximize modal density.
pub const BASE_DELAY_MS: [f64; FDN_LINE_COUNT] = [29.7, 34.1, 39.3, 45.7, 52.3, 59.9, 66.1, 73.9];

/// Early-reflection tap times (ms) for Left channel at `room_size = 1.0`.
const ER_TAPS_L_MS: [f64; 6] = [4.3, 9.7, 15.1, 21.7, 28.3, 35.9];

/// Early-reflection tap times (ms) for Right channel at `room_size = 1.0`.
const ER_TAPS_R_MS: [f64; 6] = [5.1, 11.3, 17.9, 24.1, 31.7, 39.1];

/// Early-reflection tap gains (alternating polarity, exponentially decaying).
const ER_TAP_GAINS: [f64; 6] = [0.42, -0.34, 0.27, -0.22, 0.17, -0.13];

/// Mutually orthogonal L/R output tap sign matrices (dot product == 0).
pub const FDN_OUT_SIGNS_L: [f64; FDN_LINE_COUNT] = [1.0, 1.0, -1.0, -1.0, 1.0, -1.0, 1.0, -1.0];
/// Right-channel output sign pattern orthogonal to [`FDN_OUT_SIGNS_L`].
pub const FDN_OUT_SIGNS_R: [f64; FDN_LINE_COUNT] = [1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, -1.0];

/// Flushes subnormal/denormal floating-point values to exact zero.
#[inline]
pub fn flush_denormal(x: f64) -> f64 {
    if !x.is_finite() || x.abs() < FDN_DENORMAL_THRESHOLD {
        0.0
    } else {
        x
    }
}

/// Checks primality for positive integers used in delay-line length selection.
pub fn is_prime(n: usize) -> bool {
    if n < 2 {
        return false;
    }
    if n == 2 || n == 3 {
        return true;
    }
    if n.is_multiple_of(2) || n.is_multiple_of(3) {
        return false;
    }
    let mut d = 5usize;
    while d * d <= n {
        if n.is_multiple_of(d) || n.is_multiple_of(d + 2) {
            return false;
        }
        d += 6;
    }
    true
}

/// Computes 8 distinct mutually prime delay-line lengths in samples for `(sample_rate, room_size)`.
pub fn compute_prime_delay_lengths(
    sample_rate: u32,
    room_size: f64,
) -> [usize; FDN_LINE_COUNT] {
    let mut lengths = [0usize; FDN_LINE_COUNT];
    for (i, &base_ms) in BASE_DELAY_MS.iter().enumerate() {
        let target = ((base_ms * room_size * f64::from(sample_rate)) / 1_000.0)
            .round()
            .clamp(17.0, (MAX_DELAY_LINE_SAMPLES - 16) as f64) as usize;
        let mut candidate = if target.is_multiple_of(2) {
            target + 1
        } else {
            target
        };
        while candidate < MAX_DELAY_LINE_SAMPLES - 16 {
            if is_prime(candidate) && !lengths[..i].contains(&candidate) {
                break;
            }
            candidate += 2;
        }
        lengths[i] = candidate;
    }
    lengths
}

/// Applies the orthogonal 8x8 Householder reflection matrix `H = I - (2/N) 11^T` in `O(N)`.
#[inline]
pub fn apply_householder_8(v: &[f64; FDN_LINE_COUNT]) -> [f64; FDN_LINE_COUNT] {
    let sum: f64 = v.iter().sum();
    let scale = (2.0 / FDN_LINE_COUNT as f64) * sum;
    let mut out = [0.0f64; FDN_LINE_COUNT];
    for i in 0..FDN_LINE_COUNT {
        out[i] = flush_denormal(v[i] - scale);
    }
    out
}

/// Jot (1991) 1-pole absorption damping filter: `H(z) = g * (1 - p) / (1 - p * z^-1)`.
///
/// Guarantees `|H(1)| = g_dc` (low-frequency `RT60`) and `|H(-1)| = g_nyq` (high-frequency `RT60`),
/// with `0 <= p < 1` and `0 < g < 1` for unconditional BIBO stability.
#[derive(Debug, Clone, Copy)]
pub struct OnePoleAbsorption {
    gain: f64,
    pole: f64,
    state: f64,
}

impl OnePoleAbsorption {
    /// Designs the filter for a delay line of `delay_samples` at `sample_rate`.
    pub fn design(
        delay_samples: usize,
        sample_rate: u32,
        rt60_low_s: f64,
        rt60_high_s: f64,
    ) -> Self {
        let delay_sec = delay_samples as f64 / f64::from(sample_rate.max(1));
        let rt_low = if rt60_low_s.is_finite() && rt60_low_s > 0.0 { rt60_low_s } else { 1.0 };
        let rt_high = if rt60_high_s.is_finite() && rt60_high_s > 0.0 { rt60_high_s } else { rt_low };
        let g_dc_raw = 10.0_f64.powf(-3.0 * delay_sec / rt_low);
        let g_dc = if g_dc_raw.is_finite() { g_dc_raw.clamp(1e-6, 0.99999) } else { 1e-6 };
        let g_nyq_raw = 10.0_f64.powf(-3.0 * delay_sec / rt_high);
        let g_nyq = if g_nyq_raw.is_finite() { g_nyq_raw.clamp(1e-6, g_dc) } else { 1e-6 };
        let ratio = (g_nyq / g_dc).clamp(1e-4, 1.0);
        let pole = ((1.0 - ratio) / (1.0 + ratio)).clamp(0.0, 0.98);
        Self {
            gain: g_dc,
            pole,
            state: 0.0,
        }
    }

    /// Processes one sample with denormal flush.
    #[inline]
    pub fn process(&mut self, input: f64) -> f64 {
        let one_minus_p = 1.0 - self.pole;
        let y = flush_denormal(one_minus_p * (self.gain * input) + self.pole * self.state);
        self.state = y;
        y
    }

    /// Resets internal filter state to zero.
    pub fn reset(&mut self) {
        self.state = 0.0;
    }
}

/// Circular delay line supporting both integer and linearly-interpolated fractional reads.
#[derive(Debug, Clone)]
pub struct DelayLine {
    buf: Vec<f64>,
    write_idx: usize,
}

impl DelayLine {
    /// Allocates a zero-initialized delay line with capacity `max_delay + 4`.
    pub fn new(max_delay: usize) -> Self {
        let len = max_delay.clamp(4, 1_048_576) + 4;
        Self {
            buf: vec![0.0; len],
            write_idx: 0,
        }
    }

    /// Writes a sample (flushed for denormals) and advances the write cursor.
    #[inline]
    pub fn push(&mut self, sample: f64) {
        self.buf[self.write_idx] = flush_denormal(sample);
        self.write_idx += 1;
        if self.write_idx >= self.buf.len() {
            self.write_idx = 0;
        }
    }

    /// Reads at an exact integer delay (`1 <= delay < buf.len()`).
    #[inline]
    pub fn read_int(&self, delay: usize) -> f64 {
        let len = self.buf.len();
        let clamped = delay.clamp(1, len - 1);
        let idx = (self.write_idx + len - clamped) % len;
        self.buf[idx]
    }

    /// Reads at a fractional sample delay using 4-point Catmull-Rom cubic interpolation.
    #[inline]
    pub fn read_frac(&self, delay: f64) -> f64 {
        let len = self.buf.len();
        let max_d = (len - 3) as f64;
        let d = delay.clamp(2.0, max_d);
        let d0 = d.floor() as usize;
        let t = d - d0 as f64;
        let y1 = self.read_int(d0);
        if t <= 1e-9 {
            return y1;
        }
        let y0 = self.read_int(d0 - 1);
        let y2 = self.read_int(d0 + 1);
        let y3 = self.read_int(d0 + 2);
        let c0 = y1;
        let c1 = 0.5 * (y2 - y0);
        let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
        let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
        flush_denormal(((c3 * t + c2) * t + c1) * t + c0)
    }

    /// Clears all buffered samples.
    pub fn reset(&mut self) {
        self.buf.fill(0.0);
        self.write_idx = 0;
    }
}

/// Stereo tapped delay-line early reflections processor.
#[derive(Debug, Clone)]
pub struct StereoEarlyReflections {
    line_l: DelayLine,
    line_r: DelayLine,
    taps_l: [usize; 6],
    taps_r: [usize; 6],
}

impl StereoEarlyReflections {
    /// Constructs a stereo early-reflection network scaled by `room_size`.
    pub fn new(sample_rate: u32, room_size: f64) -> Self {
        let (mut taps_l, mut taps_r, mut max_tap) = ([1usize; 6], [1usize; 6], 4usize);
        for i in 0..6 {
            let tl = ((ER_TAPS_L_MS[i] * room_size * f64::from(sample_rate)) / 1_000.0)
                .round()
                .clamp(1.0, (MAX_DELAY_LINE_SAMPLES / 2) as f64) as usize;
            let tr = ((ER_TAPS_R_MS[i] * room_size * f64::from(sample_rate)) / 1_000.0)
                .round()
                .clamp(1.0, (MAX_DELAY_LINE_SAMPLES / 2) as f64) as usize;
            taps_l[i] = tl;
            taps_r[i] = tr;
            max_tap = max_tap.max(tl).max(tr);
        }
        Self {
            line_l: DelayLine::new(max_tap + 8),
            line_r: DelayLine::new(max_tap + 8),
            taps_l,
            taps_r,
        }
    }

    /// Processes one stereo pair and returns `(early_l, early_r)`.
    #[inline]
    pub fn process(&mut self, in_l: f64, in_r: f64) -> (f64, f64) {
        self.line_l.push(in_l);
        self.line_r.push(in_r);
        let (mut sum_l, mut sum_r) = (0.0, 0.0);
        for i in 0..6 {
            let g = ER_TAP_GAINS[i];
            let l_tap = self.line_l.read_int(self.taps_l[i]);
            let r_tap = self.line_r.read_int(self.taps_r[i]);
            // Subtle cross-channel room bounce (85% direct wall, 15% opposite wall).
            sum_l += g * (0.85 * l_tap + 0.15 * r_tap);
            sum_r += g * (0.85 * r_tap + 0.15 * l_tap);
        }
        (flush_denormal(sum_l), flush_denormal(sum_r))
    }

    /// Resets early-reflection delay buffers.
    pub fn reset(&mut self) {
        self.line_l.reset();
        self.line_r.reset();
    }
}

/// Modulated LFO bank for gentle delay-tap chorus inside the FDN.
#[derive(Debug, Clone)]
pub struct FdnLfoBank {
    phases: [f64; FDN_LINE_COUNT],
    phase_incs: [f64; FDN_LINE_COUNT],
    depth_samples: f64,
}

impl FdnLfoBank {
    /// Initializes 8 spread-phase LFOs with prime-like rate spread around `mod_rate_hz`.
    pub fn new(sample_rate: u32, mod_rate_hz: f64, mod_depth_ms: f64) -> Self {
        let mut phases = [0.0f64; FDN_LINE_COUNT];
        let mut phase_incs = [0.0f64; FDN_LINE_COUNT];
        for i in 0..FDN_LINE_COUNT {
            phases[i] = (i as f64 / FDN_LINE_COUNT as f64) * TAU;
            let rate = mod_rate_hz * (0.79 + 0.06 * i as f64);
            phase_incs[i] = TAU * rate / f64::from(sample_rate);
        }
        let depth_samples = (mod_depth_ms * f64::from(sample_rate)) / 1_000.0;
        Self {
            phases,
            phase_incs,
            depth_samples,
        }
    }

    /// Advances line `i` LFO and returns signed sample modulation offset.
    #[inline]
    pub fn next_offset(&mut self, line_idx: usize) -> f64 {
        if self.depth_samples <= 1e-9 {
            return 0.0;
        }
        let p = self.phases[line_idx];
        let next_p = p + self.phase_incs[line_idx];
        self.phases[line_idx] = if next_p >= TAU { next_p - TAU } else { next_p };
        p.sin() * self.depth_samples
    }

    /// Resets LFO phases to deterministic initial spread.
    pub fn reset(&mut self) {
        for (i, phase) in self.phases.iter_mut().enumerate() {
            *phase = (i as f64 / FDN_LINE_COUNT as f64) * TAU;
        }
    }
}

/// Measured impulse-response acoustic metrics (ISO 3382 Schroeder `T30` & L/R decorrelation).
#[derive(Debug, Clone, PartialEq)]
pub struct ImpulseReverbMetrics {
    /// Extrapolated `RT60` (seconds) via OLS regression over the `[-5 dB, -35 dB]` EDC window.
    pub measured_rt60_s: f64,
    /// Absolute Pearson correlation `|r(L, R)|` over the late reverb tail (`>= tail_start_ms`).
    pub late_tail_lr_correlation: f64,
    /// Whether the Schroeder backward-integrated energy curve is strictly non-increasing.
    pub monotonic_energy_decay: bool,
    /// Count of non-finite (`NaN`/`±Inf`) samples found in the IR.
    pub non_finite_count: usize,
    /// Count of subnormal (`0 < |x| < 1e-30`) samples found in the IR.
    pub denormal_count: usize,
}

/// Analyzes an interleaved stereo impulse response for Schroeder `T30`-extrapolated `RT60`
/// and late-tail stereo decorrelation.
pub fn analyze_reverb_impulse_response(
    interleaved_stereo: &[f32],
    sample_rate: u32,
    tail_start_ms: f64,
) -> AudioResult<ImpulseReverbMetrics> {
    if !(8_000..=192_000).contains(&sample_rate) {
        return Err(AudioError::InvalidSampleRate(sample_rate));
    }
    if interleaved_stereo.is_empty() || !interleaved_stereo.len().is_multiple_of(2) {
        return Err(AudioError::InvalidBufferLayout(
            "impulse response must be non-empty interleaved stereo".into(),
        ));
    }
    let frames = interleaved_stereo.len() / 2;
    let (mut non_finite_count, mut denormal_count) = (0usize, 0usize);
    let mut energy = vec![0.0f64; frames];
    for f in 0..frames {
        let l = interleaved_stereo[f * 2];
        let r = interleaved_stereo[f * 2 + 1];
        for s in [l, r] {
            if !s.is_finite() {
                non_finite_count += 1;
            } else if s != 0.0 && s.abs() < 1e-30 {
                denormal_count += 1;
            }
        }
        let lf = f64::from(l);
        let rf = f64::from(r);
        energy[f] = lf * lf + rf * rf;
    }
    // Backward Schroeder integration: EDC[n] = sum_{k=n..N} energy[k].
    let mut edc = vec![0.0f64; frames];
    let mut acc = 0.0f64;
    for f in (0..frames).rev() {
        acc += energy[f];
        edc[f] = acc;
    }
    let total_e = edc[0];
    if total_e <= 1e-24 || !total_e.is_finite() {
        return Err(AudioError::InvalidArgument(
            "impulse response has zero energy".into(),
        ));
    }
    let mut monotonic = true;
    for f in 1..frames {
        if edc[f] > edc[f - 1] + 1e-18 {
            monotonic = false;
            break;
        }
    }
    // OLS linear fit of EDC (dB) over [-5 dB, -35 dB] per ISO 3382 T30.
    let (mut sum_t, mut sum_db, mut sum_tt, mut sum_tdb, mut count) = (0.0, 0.0, 0.0, 0.0, 0usize);
    let inv_sr = 1.0 / f64::from(sample_rate);
    for (f, &e) in edc.iter().enumerate() {
        if e <= 0.0 {
            break;
        }
        let db = 10.0 * (e / total_e).log10();
        if (-35.0..=-5.0).contains(&db) {
            let t = f as f64 * inv_sr;
            sum_t += t;
            sum_db += db;
            sum_tt += t * t;
            sum_tdb += t * db;
            count += 1;
        }
    }
    let measured_rt60_s = if count >= 2 {
        let n = count as f64;
        let denom = n * sum_tt - sum_t * sum_t;
        let slope = if denom.abs() > 1e-18 {
            (n * sum_tdb - sum_t * sum_db) / denom
        } else {
            -60.0
        };
        if slope < -1e-6 {
            (-60.0 / slope).clamp(0.0, 60.0)
        } else {
            0.0
        }
    } else {
        0.0
    };
    // Late-tail L/R Pearson correlation.
    let start_frame = ((tail_start_ms.max(0.0) * f64::from(sample_rate)) / 1_000.0) as usize;
    let corr_start = start_frame.min(frames);
    let (mut sum_lr, mut sum_ll, mut sum_rr) = (0.0f64, 0.0f64, 0.0f64);
    for f in corr_start..frames {
        let l = f64::from(interleaved_stereo[f * 2]);
        let r = f64::from(interleaved_stereo[f * 2 + 1]);
        sum_lr += l * r;
        sum_ll += l * l;
        sum_rr += r * r;
    }
    let denom = (sum_ll * sum_rr).sqrt();
    let late_tail_lr_correlation = if denom > 1e-18 {
        (sum_lr / denom).abs().clamp(0.0, 1.0)
    } else {
        0.0
    };
    Ok(ImpulseReverbMetrics {
        measured_rt60_s,
        late_tail_lr_correlation,
        monotonic_energy_decay: monotonic,
        non_finite_count,
        denormal_count,
    })
}
