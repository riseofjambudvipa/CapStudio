// SPDX-License-Identifier: Apache-2.0

//! Offline pure-Rust, Zero-GPL broadcast voice enhancer and spectral denoiser:
//! 2nd-order Butterworth high-pass biquad, overlap-add Hann-windowed radix-2 FFT
//! spectral-subtraction / Wiener denoiser, 3 kHz presence peaking EQ, and smooth
//! soft-knee voice compression with brickwall `[-1.0, 1.0]` safety clamping.

use std::f32::consts::{FRAC_1_SQRT_2, TAU};

use serde::{Deserialize, Serialize};

use crate::error::AudioError;

const PRESENCE_CENTER_HZ: f32 = 3_000.0;
const PRESENCE_Q: f32 = 1.0;
const SOFT_KNEE_WIDTH_DB: f32 = 6.0;
const SILENCE_FLOOR_DB: f32 = -120.0;

/// Broadcast voice enhancement presets tuned for common creator workflows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VoiceEnhancePreset {
    /// Warm podcast tone with moderate denoising and gentle 3:1 compression.
    PodcastWarm,
    /// Bright, punchy short-form vocal presence with firmer 4:1 compression.
    ShortsCrisp,
    /// Aggressive background noise suppression and higher rumble cutoff.
    NoiseGateClean,
    /// User-customized parameter profile.
    Custom,
}

/// Validated configuration for [`enhance_voice_mono`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct VoiceEnhanceConfig {
    /// Selected preset label associated with this configuration.
    pub preset: VoiceEnhancePreset,
    /// Input/output mono PCM sample rate in Hz (`8_000..=384_000`).
    pub sample_rate_hz: u32,
    /// Spectral noise reduction strength in `0.0..=1.0`.
    pub noise_reduction: f32,
    /// 2nd-order Butterworth high-pass cutoff frequency in Hz (`20.0..=250.0`).
    pub highpass_hz: f32,
    /// 3 kHz vocal presence peaking EQ gain in dB (`-6.0..=12.0`).
    pub presence_boost_db: f32,
    /// Soft-knee compressor threshold in dBFS (`-40.0..=0.0`).
    pub compressor_threshold_db: f32,
    /// Soft-knee compressor ratio (`1.0..=12.0`).
    pub compressor_ratio: f32,
}

impl Default for VoiceEnhanceConfig {
    fn default() -> Self {
        Self::from_preset(VoiceEnhancePreset::PodcastWarm, 48_000)
    }
}

impl VoiceEnhanceConfig {
    /// Builds a validated configuration from a [`VoiceEnhancePreset`] and sample rate.
    #[must_use]
    pub fn from_preset(preset: VoiceEnhancePreset, sample_rate_hz: u32) -> Self {
        let (nr, hp, eq, thr, ratio) = match preset {
            VoiceEnhancePreset::PodcastWarm => (0.65, 80.0, 2.5, -18.0, 3.0),
            VoiceEnhancePreset::ShortsCrisp => (0.75, 100.0, 4.5, -16.0, 4.0),
            VoiceEnhancePreset::NoiseGateClean => (0.90, 120.0, 1.0, -22.0, 2.5),
            VoiceEnhancePreset::Custom => (0.50, 85.0, 2.0, -18.0, 2.5),
        };
        Self {
            preset,
            sample_rate_hz,
            noise_reduction: nr,
            highpass_hz: hp,
            presence_boost_db: eq,
            compressor_threshold_db: thr,
            compressor_ratio: ratio,
        }
    }

    /// Validates all DSP parameters against safe broadcast bounds.
    pub fn validate(&self) -> Result<(), AudioError> {
        if !(8_000..=384_000).contains(&self.sample_rate_hz) {
            return Err(AudioError::InvalidSampleRate(self.sample_rate_hz));
        }
        let check = |v: f32, lo: f32, hi: f32, name: &str| -> Result<(), AudioError> {
            if !v.is_finite() || !(lo..=hi).contains(&v) {
                return Err(AudioError::InvalidArgument(format!(
                    "{name} must be within {lo}..={hi}, got {v}"
                )));
            }
            Ok(())
        };
        check(self.noise_reduction, 0.0, 1.0, "noise_reduction")?;
        check(self.highpass_hz, 20.0, 250.0, "highpass_hz")?;
        if self.highpass_hz >= 0.45 * self.sample_rate_hz as f32 {
            return Err(AudioError::InvalidArgument(
                "highpass_hz exceeds safe Nyquist limit".into(),
            ));
        }
        check(self.presence_boost_db, -6.0, 12.0, "presence_boost_db")?;
        check(self.compressor_threshold_db, -40.0, 0.0, "compressor_threshold_db")?;
        check(self.compressor_ratio, 1.0, 12.0, "compressor_ratio")?;
        Ok(())
    }
}

/// Summary telemetry produced by [`enhance_voice_mono`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct VoiceEnhanceReport {
    /// Input mono RMS level in dBFS.
    pub input_rms_db: f32,
    /// Output mono RMS level in dBFS after all DSP stages.
    pub output_rms_db: f32,
    /// Estimated signal-to-noise ratio improvement in dB from spectral denoising.
    pub estimated_snr_gain_db: f32,
    /// Output maximum absolute sample peak in dBFS (bounded `<= 0.0`).
    pub peak_dbfs: f32,
    /// Total number of mono samples processed.
    pub samples_processed: usize,
}

/// Enhances a mono f32 PCM voice buffer offline using high-pass rumble removal,
/// overlap-add Hann-windowed spectral Wiener denoising, 3 kHz presence peaking EQ,
/// and soft-knee compression with brickwall `[-1.0, 1.0]` safety clamping.
pub fn enhance_voice_mono(
    samples: &[f32],
    cfg: &VoiceEnhanceConfig,
) -> Result<(Vec<f32>, VoiceEnhanceReport), AudioError> {
    cfg.validate()?;
    const MAX_VOICE_ENHANCE_SAMPLES: usize = 2_880_000;
    if samples.is_empty() || samples.len() > MAX_VOICE_ENHANCE_SAMPLES {
        return Err(AudioError::InvalidArgument(format!(
            "audio sample count must be in 1..={MAX_VOICE_ENHANCE_SAMPLES}"
        )));
    }
    if !samples.iter().all(|s| s.is_finite()) {
        return Err(AudioError::InvalidArgument(
            "audio samples contain NaN or infinite values".into(),
        ));
    }

    let input_rms_db = measure_rms_dbfs(samples);

    // Stage 1: 2nd-order Butterworth high-pass biquad for DC / subsonic rumble removal.
    let mut buf = samples.to_vec();
    let mut hpf = Biquad::butterworth_highpass(cfg.sample_rate_hz as f64, f64::from(cfg.highpass_hz));
    hpf.process_in_place(&mut buf);

    // Stage 2: Overlap-add Hann-windowed radix-2 FFT spectral-subtraction / Wiener denoiser.
    let estimated_snr_gain_db = if cfg.noise_reduction > 0.0 {
        let (denoised, snr_gain) =
            spectral_wiener_denoise(&buf, cfg.sample_rate_hz, cfg.noise_reduction);
        buf = denoised;
        snr_gain
    } else {
        0.0
    };

    // Stage 3: 3 kHz vocal presence peaking EQ biquad.
    if cfg.presence_boost_db.abs() > 1e-4 {
        let center_hz = f64::from(PRESENCE_CENTER_HZ).min(0.42 * cfg.sample_rate_hz as f64);
        let mut eq = Biquad::peaking_eq(
            cfg.sample_rate_hz as f64,
            center_hz,
            f64::from(PRESENCE_Q),
            f64::from(cfg.presence_boost_db),
        );
        eq.process_in_place(&mut buf);
    }

    // Stage 4: Smooth-envelope soft-knee voice compressor + brickwall [-1.0, 1.0] clamp.
    apply_soft_knee_compressor(
        &mut buf,
        cfg.sample_rate_hz,
        cfg.compressor_threshold_db,
        cfg.compressor_ratio,
    );

    let report = VoiceEnhanceReport {
        input_rms_db,
        output_rms_db: measure_rms_dbfs(&buf),
        estimated_snr_gain_db,
        peak_dbfs: measure_peak_dbfs(&buf),
        samples_processed: buf.len(),
    };
    Ok((buf, report))
}

#[derive(Debug, Clone, Copy)]
struct Biquad {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    z1: f64,
    z2: f64,
}

impl Biquad {
    fn butterworth_highpass(sample_rate_hz: f64, cutoff_hz: f64) -> Self {
        let (sin_w0, cos_w0) = (std::f64::consts::TAU * cutoff_hz / sample_rate_hz).sin_cos();
        let alpha = sin_w0 / (2.0 * f64::from(FRAC_1_SQRT_2));
        let a0 = 1.0 + alpha;
        Self {
            b0: ((1.0 + cos_w0) * 0.5) / a0,
            b1: -(1.0 + cos_w0) / a0,
            b2: ((1.0 + cos_w0) * 0.5) / a0,
            a1: (-2.0 * cos_w0) / a0,
            a2: (1.0 - alpha) / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    fn peaking_eq(sample_rate_hz: f64, center_hz: f64, q: f64, gain_db: f64) -> Self {
        let a = 10.0_f64.powf(gain_db / 40.0);
        let (sin_w0, cos_w0) = (std::f64::consts::TAU * center_hz / sample_rate_hz).sin_cos();
        let alpha = sin_w0 / (2.0 * q);
        let a0 = 1.0 + alpha / a;
        Self {
            b0: (1.0 + alpha * a) / a0,
            b1: (-2.0 * cos_w0) / a0,
            b2: (1.0 - alpha * a) / a0,
            a1: (-2.0 * cos_w0) / a0,
            a2: (1.0 - alpha / a) / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    fn process_in_place(&mut self, samples: &mut [f32]) {
        for sample in samples.iter_mut() {
            let x = f64::from(*sample);
            let y = self.b0 * x + self.z1;
            self.z1 = self.b1 * x - self.a1 * y + self.z2;
            self.z2 = self.b2 * x - self.a2 * y;
            *sample = y as f32;
        }
    }
}

fn spectral_wiener_denoise(samples: &[f32], sample_rate_hz: u32, strength: f32) -> (Vec<f32>, f32) {
    let fft_size: usize = if sample_rate_hz >= 32_000 { 1024 } else { 512 };
    let hop = fft_size / 4;
    let bins = fft_size / 2 + 1;
    let hann: Vec<f32> = (0..fft_size)
        .map(|i| 0.5 * (1.0 - (TAU * i as f32 / fft_size as f32).cos()))
        .collect();

    let mut frame_starts = Vec::new();
    let mut pos = 0usize;
    while pos < samples.len() {
        frame_starts.push(pos);
        if pos + fft_size >= samples.len() {
            break;
        }
        pos += hop;
    }

    let mut spectra_re = Vec::with_capacity(frame_starts.len());
    let mut spectra_im = Vec::with_capacity(frame_starts.len());
    let mut frame_energies = Vec::with_capacity(frame_starts.len());
    for &start in &frame_starts {
        let mut re = vec![0.0_f32; fft_size];
        let mut im = vec![0.0_f32; fft_size];
        let end = (start + fft_size).min(samples.len());
        for (i, &s) in samples[start..end].iter().enumerate() {
            re[i] = s * hann[i];
        }
        fft_radix2_in_place(&mut re, &mut im, false);
        frame_energies.push((0..bins).map(|k| re[k] * re[k] + im[k] * im[k]).sum());
        spectra_re.push(re);
        spectra_im.push(im);
    }

    let noise_psd = estimate_noise_psd(&spectra_re, &spectra_im, &frame_energies, bins);
    let alpha = 1.0 + 2.0 * strength;
    let floor_gain = 1.0 - 0.92 * strength;
    let mut prev_gain = vec![1.0_f32; bins];
    let mut out = vec![0.0_f32; samples.len()];
    let mut norm = vec![0.0_f32; samples.len()];
    let (mut sig_in, mut noise_in, mut sig_out, mut noise_out) = (0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64);

    for (idx, &start) in frame_starts.iter().enumerate() {
        let (re, im) = (&mut spectra_re[idx], &mut spectra_im[idx]);
        for k in 0..bins {
            let psd = re[k] * re[k] + im[k] * im[k];
            let n_psd = noise_psd[k];
            let clean_psd = (psd - alpha * n_psd).max(0.0);
            let wiener = clean_psd / (clean_psd + n_psd + 1e-12);
            let gain = 0.7 * ((1.0 - strength) + strength * wiener.max(floor_gain)) + 0.3 * prev_gain[k];
            prev_gain[k] = gain;

            let (n_part, s_part, g2) = (
                f64::from(psd.min(n_psd)),
                f64::from((psd - n_psd).max(0.0)),
                f64::from(gain * gain),
            );
            noise_in += n_part;
            sig_in += s_part;
            noise_out += g2 * n_part;
            sig_out += g2 * s_part;

            re[k] *= gain;
            im[k] *= gain;
            if k > 0 && k < fft_size / 2 {
                re[fft_size - k] = re[k];
                im[fft_size - k] = -im[k];
            }
        }
        fft_radix2_in_place(re, im, true);
        let end = (start + fft_size).min(samples.len());
        for i in 0..(end - start) {
            let w = hann[i];
            out[start + i] += re[i] * w;
            norm[start + i] += w * w;
        }
    }

    for (y, &w_sum) in out.iter_mut().zip(norm.iter()) {
        if w_sum > 1e-6 {
            *y /= w_sum;
        }
    }
    let snr_gain_db = if noise_in > 1e-12 && sig_in > 1e-12 {
        let snr_in = 10.0 * ((sig_in + 1e-12) / (noise_in + 1e-12)).log10();
        let snr_out = 10.0 * ((sig_out + 1e-12) / (noise_out + 1e-12)).log10();
        (snr_out - snr_in).max(0.0) as f32
    } else {
        0.0
    };
    (out, snr_gain_db)
}

fn estimate_noise_psd(
    spectra_re: &[Vec<f32>],
    spectra_im: &[Vec<f32>],
    frame_energies: &[f32],
    bins: usize,
) -> Vec<f32> {
    let mut order: Vec<usize> = (0..frame_energies.len()).collect();
    order.sort_by(|&a, &b| frame_energies[a].total_cmp(&frame_energies[b]));
    let noise_count = ((order.len() as f32 * 0.20).ceil() as usize).clamp(1, order.len());

    let mut psd = vec![0.0_f32; bins];
    for &fi in &order[..noise_count] {
        for (k, slot) in psd.iter_mut().enumerate() {
            *slot += spectra_re[fi][k].powi(2) + spectra_im[fi][k].powi(2);
        }
    }
    let inv = 1.0 / noise_count as f32;
    psd.iter_mut().for_each(|v| *v *= inv);

    let min_e = frame_energies[order[0]].max(1e-12);
    let max_e = frame_energies[*order.last().unwrap_or(&0)].max(1e-12);
    if max_e / min_e < 4.0 && bins > 16 {
        let raw = psd.clone();
        let mut window = Vec::with_capacity(17);
        for (k, slot) in psd.iter_mut().enumerate() {
            window.clear();
            window.extend_from_slice(&raw[k.saturating_sub(8)..=(k + 8).min(bins - 1)]);
            window.sort_by(f32::total_cmp);
            *slot = (*slot).min(window[window.len() / 2] * 1.5);
        }
    }
    psd
}

fn fft_radix2_in_place(re: &mut [f32], im: &mut [f32], inverse: bool) {
    let n = re.len();
    debug_assert!(n.is_power_of_two() && n == im.len());
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while (j & bit) != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let sign = if inverse { 1.0_f32 } else { -1.0_f32 };
    let mut len = 2usize;
    while len <= n {
        let half = len >> 1;
        let step = sign * TAU / len as f32;
        for start in (0..n).step_by(len) {
            for k in 0..half {
                let (wi, wr) = (step * k as f32).sin_cos();
                let (u_re, u_im) = (re[start + k], im[start + k]);
                let v_re = re[start + k + half] * wr - im[start + k + half] * wi;
                let v_im = re[start + k + half] * wi + im[start + k + half] * wr;
                re[start + k] = u_re + v_re;
                im[start + k] = u_im + v_im;
                re[start + k + half] = u_re - v_re;
                im[start + k + half] = u_im - v_im;
            }
        }
        len <<= 1;
    }
    if inverse {
        let inv_n = 1.0 / n as f32;
        for (r, i) in re.iter_mut().zip(im.iter_mut()) {
            *r *= inv_n;
            *i *= inv_n;
        }
    }
}

fn apply_soft_knee_compressor(
    samples: &mut [f32],
    sample_rate_hz: u32,
    threshold_db: f32,
    ratio: f32,
) {
    let sr = sample_rate_hz as f32;
    let attack_coeff = (-1.0 / (0.005 * sr)).exp();
    let release_coeff = (-1.0 / (0.080 * sr)).exp();
    let (half_knee, slope) = (SOFT_KNEE_WIDTH_DB * 0.5, 1.0 - 1.0 / ratio);
    let mut env = 0.0_f32;

    for sample in samples.iter_mut() {
        let level = sample.abs();
        let coeff = if level > env { attack_coeff } else { release_coeff };
        env = coeff * env + (1.0 - coeff) * level;
        let level_db = if env <= 1e-9 { SILENCE_FLOOR_DB } else { 20.0 * env.log10() };
        let over = level_db - threshold_db;
        let reduction_db = if over <= -half_knee || ratio <= 1.0 {
            0.0
        } else if over >= half_knee {
            over * slope
        } else {
            let x = over + half_knee;
            slope * (x * x) / (2.0 * SOFT_KNEE_WIDTH_DB)
        };
        *sample = (*sample * 10.0_f32.powf(-reduction_db / 20.0)).clamp(-1.0, 1.0);
    }
}

fn measure_rms_dbfs(samples: &[f32]) -> f32 {
    let sq_sum: f64 = samples.iter().map(|&s| f64::from(s) * f64::from(s)).sum();
    let rms = (sq_sum / samples.len().max(1) as f64).sqrt() as f32;
    if rms <= 1e-9 { SILENCE_FLOOR_DB } else { 20.0 * rms.log10() }
}

fn measure_peak_dbfs(samples: &[f32]) -> f32 {
    let peak = samples.iter().fold(0.0_f32, |acc, &s| acc.max(s.abs()));
    if peak <= 1e-9 { SILENCE_FLOOR_DB } else { 20.0 * peak.log10() }
}
