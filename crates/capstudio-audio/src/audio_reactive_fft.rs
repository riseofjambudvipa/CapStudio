// SPDX-License-Identifier: Apache-2.0

//! Milestone 21.3: Audio-Reactive Motion Graphics FFT Spectrum Visualizer.
//!
//! Computes Hann-windowed radix-2 Cooley-Tukey FFT frames at a target video frame rate,
//! projects magnitudes onto log-spaced perceptual bands with fractional bin interpolation
//! (so narrow low-frequency bands never drop to zero), applies configurable pink-noise dB
//! tilt and exponential attack/release ballistics, and emits `bass`/`mid`/`high`
//! motion-driver scalars in `[0.0, 1.0]`.

use std::f32::consts::TAU;

use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};

/// Minimum supported power-of-two FFT window size.
pub const MIN_FFT_SIZE: usize = 256;
/// Maximum supported power-of-two FFT window size.
pub const MAX_FFT_SIZE: usize = 4_096;
/// Minimum number of log-spaced perceptual spectrum bands.
pub const MIN_SPECTRUM_BANDS: usize = 4;
/// Maximum number of log-spaced perceptual spectrum bands.
pub const MAX_SPECTRUM_BANDS: usize = 128;
/// Maximum output frames per single analysis call (bounds memory & CPU).
pub const MAX_SPECTRUM_FRAMES: usize = 4_096;
/// Default lower frequency bound in Hz.
pub const DEFAULT_MIN_FREQ_HZ: f32 = 20.0;
/// Default upper frequency bound in Hz.
pub const DEFAULT_MAX_FREQ_HZ: f32 = 20_000.0;
/// Default noise floor in dBFS mapped to `0.0`.
pub const DEFAULT_DB_FLOOR: f32 = -72.0;
/// Default ceiling in dBFS mapped to `1.0`.
pub const DEFAULT_DB_CEILING: f32 = 0.0;
/// Default pink-noise perceptual tilt in dB/octave anchored at `1000 Hz`.
pub const DEFAULT_PINK_TILT_DB_PER_OCTAVE: f32 = 3.0;
/// Default attack time constant in milliseconds.
pub const DEFAULT_ATTACK_MS: f32 = 15.0;
/// Default release time constant in milliseconds.
pub const DEFAULT_RELEASE_MS: f32 = 180.0;

const SILENCE_MAG_FLOOR: f32 = 1e-9;
const BASS_UPPER_HZ: f32 = 250.0;
const MID_UPPER_HZ: f32 = 4_000.0;

/// Configuration for the audio-reactive FFT spectrum visualizer.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AudioReactiveFftConfig {
    /// Power-of-two FFT window length in `256..=4096`.
    pub fft_size: usize,
    /// Number of log-spaced perceptual bands in `4..=128`.
    pub num_bands: usize,
    /// Analysis frame rate in frames per second (`1.0..=240.0`).
    pub fps: f32,
    /// Lowest analyzed frequency in Hz (`>= 10.0`).
    pub min_freq_hz: f32,
    /// Highest analyzed frequency in Hz (clamped to Nyquist at runtime).
    pub max_freq_hz: f32,
    /// Magnitude floor in dBFS mapped to `0.0`.
    pub db_floor: f32,
    /// Magnitude ceiling in dBFS mapped to `1.0`.
    pub db_ceiling: f32,
    /// Perceptual tilt in dB/octave anchored at `1000 Hz` (`-6.0..=12.0`).
    pub pink_tilt_db_per_octave: f32,
    /// Exponential envelope attack time constant in milliseconds (`0.0..=2000.0`).
    pub attack_ms: f32,
    /// Exponential envelope release time constant in milliseconds (`0.0..=5000.0`).
    pub release_ms: f32,
}

impl Default for AudioReactiveFftConfig {
    fn default() -> Self {
        Self {
            fft_size: 1_024,
            num_bands: 32,
            fps: 60.0,
            min_freq_hz: DEFAULT_MIN_FREQ_HZ,
            max_freq_hz: DEFAULT_MAX_FREQ_HZ,
            db_floor: DEFAULT_DB_FLOOR,
            db_ceiling: DEFAULT_DB_CEILING,
            pink_tilt_db_per_octave: DEFAULT_PINK_TILT_DB_PER_OCTAVE,
            attack_ms: DEFAULT_ATTACK_MS,
            release_ms: DEFAULT_RELEASE_MS,
        }
    }
}

/// Frequency boundaries of a single log-spaced perceptual band.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SpectrumBandInfo {
    /// Zero-based band index.
    pub index: usize,
    /// Lower band edge in Hz.
    pub low_hz: f32,
    /// Geometric center frequency in Hz.
    pub center_hz: f32,
    /// Upper band edge in Hz.
    pub high_hz: f32,
}

/// Single video-rate audio-reactive spectrum frame with normalized band envelopes
/// and `bass` / `mid` / `high` motion-driver scalars.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioReactiveFrame {
    /// Zero-based analysis frame index.
    pub frame_index: u64,
    /// Frame timestamp in milliseconds (`frame_index * 1000.0 / fps`).
    pub timestamp_ms: f64,
    /// Smoothed band amplitudes normalized to `[0.0, 1.0]`.
    pub bands: Vec<f32>,
    /// Bass motion-driver scalar (`< 250 Hz`) in `[0.0, 1.0]`.
    pub bass: f32,
    /// Midrange motion-driver scalar (`250..4000 Hz`) in `[0.0, 1.0]`.
    pub mid: f32,
    /// High-frequency motion-driver scalar (`>= 4000 Hz`) in `[0.0, 1.0]`.
    pub high: f32,
    /// Mean energy across all bands in `[0.0, 1.0]`.
    pub overall_energy: f32,
    /// Index of the strongest band in this frame.
    pub peak_band_index: usize,
    /// Geometric center frequency of the strongest band in Hz.
    pub peak_freq_hz: f32,
}

/// Complete audio-reactive FFT analysis report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioReactiveSpectrumReport {
    /// Input audio sample rate in Hz.
    pub sample_rate_hz: u32,
    /// Input audio channel count.
    pub channels: u16,
    /// Power-of-two FFT window size used.
    pub fft_size: usize,
    /// Number of log-spaced perceptual bands.
    pub num_bands: usize,
    /// Analysis frame rate in frames per second.
    pub fps: f32,
    /// Input audio duration in milliseconds.
    pub duration_ms: u64,
    /// Band frequency metadata (`len == num_bands`).
    pub bands_meta: Vec<SpectrumBandInfo>,
    /// Chronological audio-reactive frames.
    pub frames: Vec<AudioReactiveFrame>,
    /// Maximum `bass` scalar observed across all frames.
    pub peak_bass: f32,
    /// Maximum `mid` scalar observed across all frames.
    pub peak_mid: f32,
    /// Maximum `high` scalar observed across all frames.
    pub peak_high: f32,
    /// True when the entire signal is below the dB floor (digital silence).
    pub is_silent: bool,
}

/// Computes an audio-reactive log-spaced FFT spectrum timeline from interleaved `f32` PCM.
///
/// Fails closed on invalid sample rates, channel counts, non-finite samples, non-power-of-two
/// FFT sizes, invalid frequency/dB/ballistics parameters, or frame counts exceeding
/// [`MAX_SPECTRUM_FRAMES`].
pub fn analyze_audio_reactive_fft(
    samples: &[f32],
    channels: u16,
    sample_rate_hz: u32,
    config: AudioReactiveFftConfig,
) -> AudioResult<AudioReactiveSpectrumReport> {
    let effective_max_hz = validate_inputs(samples, channels, sample_rate_hz, config)?;
    let mono = downmix_to_mono(samples, channels as usize);
    let duration_ms = ((mono.len() as u128 * 1_000) / u128::from(sample_rate_hz)) as u64;

    let hop_samples = (f64::from(sample_rate_hz) / f64::from(config.fps)).max(1.0);
    let total_frames = ((mono.len() as f64) / hop_samples).ceil().max(1.0) as usize;
    if total_frames > MAX_SPECTRUM_FRAMES {
        return Err(AudioError::InvalidArgument(format!(
            "analysis produces {total_frames} frames, exceeding MAX_SPECTRUM_FRAMES ({MAX_SPECTRUM_FRAMES})"
        )));
    }

    let hann = build_hann_window(config.fft_size);
    let bands_meta = build_log_bands(config.min_freq_hz, effective_max_hz, config.num_bands);
    let (bass_idx, mid_idx, high_idx) = partition_driver_bands(&bands_meta);

    let dt_ms = 1_000.0 / config.fps;
    let alpha_attack = smoothing_alpha(dt_ms, config.attack_ms);
    let alpha_release = smoothing_alpha(dt_ms, config.release_ms);
    let bin_hz = sample_rate_hz as f32 / config.fft_size as f32;
    let db_span = config.db_ceiling - config.db_floor;

    let (mut re, mut im) = (vec![0.0_f32; config.fft_size], vec![0.0_f32; config.fft_size]);
    let mut mag = vec![0.0_f32; config.fft_size / 2 + 1];
    let mut prev_env = vec![0.0_f32; config.num_bands];
    let mut frames = Vec::with_capacity(total_frames);
    let (mut peak_bass, mut peak_mid, mut peak_high, mut any_energy) = (0.0_f32, 0.0_f32, 0.0_f32, false);

    for frame_idx in 0..total_frames {
        let start = (frame_idx as f64 * hop_samples).round() as usize;
        fill_windowed_frame(&mono, start, &hann, &mut re, &mut im);
        radix2_fft_in_place(&mut re, &mut im);
        compute_single_sided_magnitudes(&re, &im, &mut mag);

        let mut bands = Vec::with_capacity(config.num_bands);
        let (mut energy_sum, mut peak_band_index, mut peak_band_val) = (0.0_f32, 0_usize, -1.0_f32);

        for (b, info) in bands_meta.iter().enumerate() {
            let band_mag = sample_band_magnitude(&mag, info.low_hz, info.high_hz, bin_hz);
            let tilted_db = 20.0 * band_mag.max(SILENCE_MAG_FLOOR).log10()
                + config.pink_tilt_db_per_octave * (info.center_hz / 1_000.0).log2();
            let raw_norm = ((tilted_db - config.db_floor) / db_span).clamp(0.0, 1.0);
            let prev = prev_env[b];
            let alpha = if raw_norm >= prev { alpha_attack } else { alpha_release };
            let smoothed = (prev + alpha * (raw_norm - prev)).clamp(0.0, 1.0);
            prev_env[b] = smoothed;
            bands.push(smoothed);
            energy_sum += smoothed;
            if smoothed > peak_band_val {
                peak_band_val = smoothed;
                peak_band_index = b;
            }
            if smoothed > 1e-4 {
                any_energy = true;
            }
        }

        let (bass, mid, high) = (
            mean_selected(&bands, &bass_idx),
            mean_selected(&bands, &mid_idx),
            mean_selected(&bands, &high_idx),
        );
        peak_bass = peak_bass.max(bass);
        peak_mid = peak_mid.max(mid);
        peak_high = peak_high.max(high);

        frames.push(AudioReactiveFrame {
            frame_index: frame_idx as u64,
            timestamp_ms: (frame_idx as f64) * 1_000.0 / f64::from(config.fps),
            bands,
            bass,
            mid,
            high,
            overall_energy: (energy_sum / config.num_bands as f32).clamp(0.0, 1.0),
            peak_band_index,
            peak_freq_hz: bands_meta[peak_band_index].center_hz,
        });
    }

    Ok(AudioReactiveSpectrumReport {
        sample_rate_hz,
        channels,
        fft_size: config.fft_size,
        num_bands: config.num_bands,
        fps: config.fps,
        duration_ms,
        bands_meta,
        frames,
        peak_bass,
        peak_mid,
        peak_high,
        is_silent: !any_energy,
    })
}

fn req(cond: bool, msg: &'static str) -> AudioResult<()> {
    if cond { Ok(()) } else { Err(AudioError::InvalidArgument(msg.into())) }
}

fn validate_inputs(
    samples: &[f32],
    channels: u16,
    sample_rate_hz: u32,
    cfg: AudioReactiveFftConfig,
) -> AudioResult<f32> {
    if !(8_000..=384_000).contains(&sample_rate_hz) {
        return Err(AudioError::InvalidSampleRate(sample_rate_hz));
    }
    if !(1..=8).contains(&channels) {
        return Err(AudioError::InvalidChannelCount(u32::from(channels)));
    }
    if samples.is_empty() || !samples.len().is_multiple_of(channels as usize) {
        return Err(AudioError::InvalidBufferLayout(format!(
            "invalid sample buffer len {} for {channels} channels",
            samples.len()
        )));
    }
    req(samples.iter().all(|s| s.is_finite()), "audio samples contain NaN or infinite values")?;
    req(
        (MIN_FFT_SIZE..=MAX_FFT_SIZE).contains(&cfg.fft_size) && cfg.fft_size.is_power_of_two(),
        "fft_size must be a power of two in 256..=4096",
    )?;
    req(
        (MIN_SPECTRUM_BANDS..=MAX_SPECTRUM_BANDS).contains(&cfg.num_bands),
        "num_bands must be in 4..=128",
    )?;
    req(cfg.fps.is_finite() && (1.0..=240.0).contains(&cfg.fps), "fps must be in 1.0..=240.0")?;
    req(
        cfg.min_freq_hz.is_finite() && cfg.max_freq_hz.is_finite() && cfg.min_freq_hz >= 10.0,
        "min_freq_hz must be finite and >= 10.0 Hz",
    )?;
    let effective_max_hz = cfg.max_freq_hz.min(sample_rate_hz as f32 * 0.5);
    req(
        cfg.max_freq_hz > cfg.min_freq_hz && effective_max_hz > cfg.min_freq_hz,
        "max_freq_hz (and Nyquist) must be > min_freq_hz",
    )?;
    req(
        cfg.db_floor.is_finite()
            && cfg.db_ceiling.is_finite()
            && cfg.db_floor < cfg.db_ceiling
            && cfg.db_floor >= -140.0
            && cfg.db_ceiling <= 24.0,
        "db_floor must be < db_ceiling within [-140.0, 24.0] dBFS",
    )?;
    req(
        cfg.pink_tilt_db_per_octave.is_finite() && (-6.0..=12.0).contains(&cfg.pink_tilt_db_per_octave),
        "pink_tilt_db_per_octave must be in -6.0..=12.0",
    )?;
    req(
        cfg.attack_ms.is_finite()
            && (0.0..=2_000.0).contains(&cfg.attack_ms)
            && cfg.release_ms.is_finite()
            && (0.0..=5_000.0).contains(&cfg.release_ms),
        "attack_ms must be in 0..=2000 and release_ms in 0..=5000",
    )?;
    Ok(effective_max_hz)
}

fn downmix_to_mono(samples: &[f32], channels: usize) -> Vec<f32> {
    if channels == 1 {
        return samples.to_vec();
    }
    let inv = 1.0 / channels as f32;
    samples.chunks_exact(channels).map(|f| f.iter().copied().sum::<f32>() * inv).collect()
}

fn build_hann_window(fft_size: usize) -> Vec<f32> {
    let n = fft_size as f32;
    (0..fft_size).map(|i| 0.5 * (1.0 - (TAU * i as f32 / n).cos())).collect()
}

fn build_log_bands(min_hz: f32, max_hz: f32, num_bands: usize) -> Vec<SpectrumBandInfo> {
    let (ratio, inv_bands) = (max_hz / min_hz, 1.0 / num_bands as f32);
    (0..num_bands)
        .map(|index| {
            let low_hz = min_hz * ratio.powf(index as f32 * inv_bands);
            let high_hz = min_hz * ratio.powf((index + 1) as f32 * inv_bands);
            SpectrumBandInfo { index, low_hz, center_hz: (low_hz * high_hz).sqrt(), high_hz }
        })
        .collect()
}

fn partition_driver_bands(bands: &[SpectrumBandInfo]) -> (Vec<usize>, Vec<usize>, Vec<usize>) {
    let (mut bass, mut mid, mut high) = (Vec::new(), Vec::new(), Vec::new());
    for b in bands {
        if b.center_hz < BASS_UPPER_HZ {
            bass.push(b.index);
        } else if b.center_hz < MID_UPPER_HZ {
            mid.push(b.index);
        } else {
            high.push(b.index);
        }
    }
    if bass.is_empty() { bass.push(0); }
    if mid.is_empty() { mid.push(bands.len() / 2); }
    if high.is_empty() { high.push(bands.len() - 1); }
    (bass, mid, high)
}

fn smoothing_alpha(dt_ms: f32, time_constant_ms: f32) -> f32 {
    if time_constant_ms <= 0.0 { 1.0 } else { (1.0 - (-dt_ms / time_constant_ms).exp()).clamp(0.0, 1.0) }
}

fn fill_windowed_frame(mono: &[f32], start: usize, hann: &[f32], re: &mut [f32], im: &mut [f32]) {
    for i in 0..hann.len() {
        re[i] = mono.get(start + i).copied().unwrap_or(0.0) * hann[i];
        im[i] = 0.0;
    }
}

fn radix2_fft_in_place(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0_usize;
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
    let mut len = 2_usize;
    while len <= n {
        let half = len >> 1;
        let (w_sin, w_cos) = (-TAU / len as f32).sin_cos();
        for start in (0..n).step_by(len) {
            let (mut wr, mut wi) = (1.0_f32, 0.0_f32);
            for k in 0..half {
                let (u, v) = (start + k, start + k + half);
                let tr = wr * re[v] - wi * im[v];
                let ti = wr * im[v] + wi * re[v];
                re[v] = re[u] - tr;
                im[v] = im[u] - ti;
                re[u] += tr;
                im[u] += ti;
                let next_wr = wr * w_cos - wi * w_sin;
                wi = wr * w_sin + wi * w_cos;
                wr = next_wr;
            }
        }
        len <<= 1;
    }
}

fn compute_single_sided_magnitudes(re: &[f32], im: &[f32], mag: &mut [f32]) {
    // Hann coherent gain = 0.5; single-sided scale = 2 / (N * 0.5) = 4 / N.
    let scale = 4.0 / re.len() as f32;
    let last = mag.len() - 1;
    for (k, slot) in mag.iter_mut().enumerate() {
        let raw = re[k].hypot(im[k]) * scale;
        *slot = if k == 0 || k == last { raw * 0.5 } else { raw };
    }
}

fn sample_interpolated_bin(mag: &[f32], bin: f32) -> f32 {
    let clamped = bin.clamp(0.0, (mag.len() - 1) as f32);
    let lo = clamped.floor() as usize;
    let hi = (lo + 1).min(mag.len() - 1);
    let frac = clamped - lo as f32;
    mag[lo] * (1.0 - frac) + mag[hi] * frac
}

fn sample_band_magnitude(mag: &[f32], low_hz: f32, high_hz: f32, bin_hz: f32) -> f32 {
    let (low_bin, high_bin) = (low_hz / bin_hz, high_hz / bin_hz);
    if high_bin - low_bin < 1.0 {
        let a = sample_interpolated_bin(mag, low_bin);
        let b = sample_interpolated_bin(mag, 0.5 * (low_bin + high_bin));
        let c = sample_interpolated_bin(mag, high_bin);
        return ((a * a + b * b + c * c) / 3.0).sqrt();
    }
    let first_int = (low_bin.ceil() as usize).min(mag.len() - 1);
    let last_int = (high_bin.floor() as usize).min(mag.len() - 1);
    let (elo, ehi) = (sample_interpolated_bin(mag, low_bin), sample_interpolated_bin(mag, high_bin));
    let (mut sum_sq, mut count) = (elo * elo + ehi * ehi, 2_usize);
    if first_int <= last_int {
        for &m in &mag[first_int..=last_int] {
            sum_sq += m * m;
            count += 1;
        }
    }
    (sum_sq / count as f32).sqrt()
}

fn mean_selected(bands: &[f32], indices: &[usize]) -> f32 {
    if indices.is_empty() {
        return 0.0;
    }
    (indices.iter().map(|&i| bands[i]).sum::<f32>() / indices.len() as f32).clamp(0.0, 1.0)
}
