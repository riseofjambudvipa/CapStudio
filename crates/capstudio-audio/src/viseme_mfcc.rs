// SPDX-License-Identifier: Apache-2.0

//! Milestone 12.4: Pure-Rust `<1 MB` radix-2 Cooley-Tukey FFT + Mel-filterbank + Type-II DCT
//! MFCC acoustic 60fps viseme classifier for audio-driven lip-sync.

use std::f32::consts::{PI, TAU};

use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};

/// Target acoustic viseme extraction cadence in frames per second.
pub const ACOUSTIC_VISEME_FPS: u32 = 60;
/// Power-of-two radix-2 FFT window length (`512` samples).
pub const MFCC_FFT_SIZE: usize = 512;
/// Number of triangular Mel filterbank bands.
pub const MFCC_MEL_BANDS: usize = 26;
/// Number of cepstral MFCC coefficients computed per 60fps frame.
pub const MFCC_COEFFS: usize = 13;

/// Preston-Blair 10-shape acoustic viseme class aligned with `capstudio-ai-offline`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AcousticVisemeId {
    /// Silence or sub-threshold background noise.
    Rest,
    /// Bilabial closure / low-energy plosive onset (`m`, `b`, `p`).
    Mbp,
    /// Labiodental fricative (`f`, `v`).
    Fv,
    /// High-frequency dental fricative (`th`).
    Th,
    /// Alveolar liquid / nasal transition (`l`, `n`, `r`).
    L,
    /// Tightly rounded low-centroid glide (`w`, `q`).
    Wq,
    /// Front spread vowel / mid-high formant (`e`, `i`).
    E,
    /// Open jaw central vowel formant (`a`).
    A,
    /// Mid-back rounded vowel formant (`o`).
    O,
    /// High-back rounded vowel formant (`u`).
    U,
}

/// Configuration parameters for 60fps MFCC acoustic viseme extraction.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AcousticVisemeConfig {
    /// RMS energy floor in dBFS below which frames classify as `AcousticVisemeId::Rest`.
    pub silence_threshold_dbfs: f32,
    /// First-order high-pass pre-emphasis coefficient in `[0.0, 1.0]`.
    pub pre_emphasis: f32,
}

impl Default for AcousticVisemeConfig {
    fn default() -> Self {
        Self {
            silence_threshold_dbfs: -45.0,
            pre_emphasis: 0.97,
        }
    }
}

/// Single 60fps acoustic viseme frame with energy and 13-coefficient MFCC vector.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AcousticVisemeFrame {
    /// Zero-based 60fps frame index.
    pub frame_index: u64,
    /// Frame timestamp in milliseconds (`frame_index * 1000.0 / 60.0`).
    pub timestamp_ms: f64,
    /// Classified Preston-Blair viseme shape.
    pub viseme: AcousticVisemeId,
    /// Frame RMS energy in dBFS.
    pub energy_dbfs: f32,
    /// 13-element Mel-Frequency Cepstral Coefficient vector (`c0..c12`).
    pub mfcc: [f32; MFCC_COEFFS],
}

/// Extracts a 60fps acoustic viseme timeline from mono PCM `samples` using pure-Rust
/// radix-2 Cooley-Tukey FFT, 26-band triangular Mel filterbank, and Type-II DCT MFCCs.
pub fn extract_acoustic_visemes_60fps(
    samples: &[f32],
    sample_rate_hz: u32,
    config: AcousticVisemeConfig,
) -> AudioResult<Vec<AcousticVisemeFrame>> {
    if !(8_000..=384_000).contains(&sample_rate_hz) {
        return Err(AudioError::InvalidSampleRate(sample_rate_hz));
    }
    if samples.is_empty() {
        return Err(AudioError::InvalidArgument("audio samples must not be empty".into()));
    }
    if !samples.iter().all(|s| s.is_finite()) {
        return Err(AudioError::InvalidArgument("audio samples contain NaN or infinite values".into()));
    }
    if !config.silence_threshold_dbfs.is_finite()
        || !config.pre_emphasis.is_finite()
        || !(0.0..=1.0).contains(&config.pre_emphasis)
    {
        return Err(AudioError::InvalidArgument("invalid AcousticVisemeConfig parameters".into()));
    }

    let hann: Vec<f32> = (0..MFCC_FFT_SIZE)
        .map(|i| 0.5 * (1.0 - (TAU * i as f32 / (MFCC_FFT_SIZE - 1) as f32).cos()))
        .collect();
    let mel_bins = build_mel_filterbank_bins(sample_rate_hz, MFCC_FFT_SIZE, MFCC_MEL_BANDS);
    let hop = (f64::from(sample_rate_hz) / f64::from(ACOUSTIC_VISEME_FPS)).max(1.0);
    let step_ms = 1_000.0 / f64::from(ACOUSTIC_VISEME_FPS);
    let total_frames = ((samples.len() as f64) / hop).ceil().max(1.0) as u64;

    let mut frames = Vec::with_capacity(total_frames as usize);
    let mut re = [0.0_f32; MFCC_FFT_SIZE];
    let mut im = [0.0_f32; MFCC_FFT_SIZE];
    let mut power = [0.0_f32; MFCC_FFT_SIZE / 2 + 1];
    let mut log_mel = [0.0_f32; MFCC_MEL_BANDS];
    let bin_hz = sample_rate_hz as f32 / MFCC_FFT_SIZE as f32;

    for frame_index in 0..total_frames {
        let start = (frame_index as f64 * hop).round() as usize;
        if start >= samples.len() {
            break;
        }
        let slice = &samples[start..(start + MFCC_FFT_SIZE).min(samples.len())];
        let mut sq_sum = 0.0_f32;
        let mut zcr_hits = 0usize;
        for (i, &s) in slice.iter().enumerate() {
            sq_sum += s * s;
            if i > 0 && ((slice[i - 1] >= 0.0) != (s >= 0.0)) {
                zcr_hits += 1;
            }
        }
        let rms = (sq_sum / (slice.len().max(1) as f32)).sqrt();
        let energy_dbfs = if rms <= 1e-9 { -120.0 } else { 20.0 * rms.log10() };
        let zcr = zcr_hits as f32 / slice.len().max(1) as f32;

        re.fill(0.0);
        im.fill(0.0);
        let mut prev = 0.0_f32;
        for (i, &s) in slice.iter().enumerate() {
            re[i] = (s - config.pre_emphasis * prev) * hann[i];
            prev = s;
        }
        fft_radix2_in_place(&mut re, &mut im);

        let (mut w_freq, mut mag_sum) = (0.0_f32, 0.0_f32);
        for (k, p) in power.iter_mut().enumerate() {
            let p_val = re[k] * re[k] + im[k] * im[k];
            *p = p_val;
            let mag = p_val.sqrt();
            w_freq += (k as f32 * bin_hz) * mag;
            mag_sum += mag;
        }
        let centroid_hz = if mag_sum > 1e-9 { w_freq / mag_sum } else { 0.0 };

        apply_mel_filterbank(&power, &mel_bins, &mut log_mel);
        let mfcc = dct_type_ii(&log_mel);
        let viseme = classify_acoustic_viseme(energy_dbfs, config.silence_threshold_dbfs, centroid_hz, zcr, &mfcc);
        frames.push(AcousticVisemeFrame {
            frame_index,
            timestamp_ms: frame_index as f64 * step_ms,
            viseme,
            energy_dbfs,
            mfcc,
        });
    }
    Ok(frames)
}

fn fft_radix2_in_place(re: &mut [f32], im: &mut [f32]) {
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
    let mut len = 2usize;
    while len <= n {
        let half = len >> 1;
        let step = -TAU / len as f32;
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
}

fn build_mel_filterbank_bins(sample_rate_hz: u32, fft_size: usize, num_bands: usize) -> Vec<usize> {
    let hz_to_mel = |hz: f32| 2_595.0 * (1.0 + hz / 700.0).log10();
    let mel_to_hz = |mel: f32| 700.0 * (10.0_f32.powf(mel / 2_595.0) - 1.0);
    let low_mel = hz_to_mel(80.0);
    let high_mel = hz_to_mel((sample_rate_hz as f32 * 0.5).min(8_000.0));
    let max_bin = fft_size / 2;
    let points = num_bands + 2;
    (0..points)
        .map(|m| {
            let mel = low_mel + (high_mel - low_mel) * (m as f32 / (points - 1) as f32);
            (((fft_size as f32 + 1.0) * mel_to_hz(mel) / sample_rate_hz as f32).floor() as usize).min(max_bin)
        })
        .collect()
}

fn apply_mel_filterbank(power: &[f32], bins: &[usize], out_log_mel: &mut [f32]) {
    for (m, slot) in out_log_mel.iter_mut().enumerate() {
        let (left, center, right) = (bins[m], bins[m + 1], bins[m + 2]);
        let mut energy = 0.0_f32;
        if center > left {
            for (k, &p) in power.iter().enumerate().take(center).skip(left) {
                energy += p * ((k - left) as f32 / (center - left) as f32);
            }
        }
        if right > center {
            for (k, &p) in power.iter().enumerate().take(right + 1).skip(center) {
                energy += p * ((right - k) as f32 / (right - center) as f32);
            }
        } else if center < power.len() {
            energy += power[center];
        }
        *slot = energy.max(1e-10).ln();
    }
}

fn dct_type_ii(log_mel: &[f32]) -> [f32; MFCC_COEFFS] {
    let n = log_mel.len() as f32;
    let mut coeffs = [0.0_f32; MFCC_COEFFS];
    for (k, slot) in coeffs.iter_mut().enumerate() {
        *slot = log_mel
            .iter()
            .enumerate()
            .map(|(m, &val)| val * (PI * k as f32 * (m as f32 + 0.5) / n).cos())
            .sum();
    }
    coeffs
}

fn classify_acoustic_viseme(
    energy_dbfs: f32,
    silence_threshold_dbfs: f32,
    centroid_hz: f32,
    zcr: f32,
    mfcc: &[f32; MFCC_COEFFS],
) -> AcousticVisemeId {
    if energy_dbfs < silence_threshold_dbfs {
        return AcousticVisemeId::Rest;
    }
    if energy_dbfs < silence_threshold_dbfs + 4.0 && centroid_hz < 500.0 {
        return AcousticVisemeId::Mbp;
    }
    if centroid_hz >= 4_200.0 || zcr >= 0.42 {
        return if mfcc[1] < 0.0 { AcousticVisemeId::Fv } else { AcousticVisemeId::Th };
    }
    match centroid_hz {
        c if c >= 2_900.0 => AcousticVisemeId::Th,
        c if c < 280.0 => AcousticVisemeId::Wq,
        c if c < 480.0 => AcousticVisemeId::U,
        c if c < 820.0 => AcousticVisemeId::O,
        c if c < 1_450.0 => AcousticVisemeId::A,
        c if c < 2_400.0 => AcousticVisemeId::E,
        _ => AcousticVisemeId::L,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synth_mono_sine(freq_hz: f32, amp: f32, duration_ms: u64, sr: u32) -> Vec<f32> {
        let n = ((duration_ms * u64::from(sr)) / 1_000) as usize;
        (0..n).map(|i| amp * (TAU * freq_hz * i as f32 / sr as f32).sin()).collect()
    }

    #[test]
    fn radix2_fft_locates_pure_sine_peak_bin_accurately() {
        let (sr, freq) = (16_000.0_f32, 1_000.0_f32);
        let mut re = [0.0_f32; MFCC_FFT_SIZE];
        let mut im = [0.0_f32; MFCC_FFT_SIZE];
        for (i, slot) in re.iter_mut().enumerate() {
            *slot = (TAU * freq * i as f32 / sr).sin();
        }
        fft_radix2_in_place(&mut re, &mut im);
        let expected_bin = ((freq * MFCC_FFT_SIZE as f32) / sr).round() as usize;
        let (peak_bin, _) = (0..MFCC_FFT_SIZE / 2)
            .map(|k| (k, re[k] * re[k] + im[k] * im[k]))
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .expect("non-empty spectrum");
        assert_eq!(peak_bin, expected_bin);
    }

    #[test]
    fn acoustic_viseme_classifier_separates_silence_and_formant_sines_at_60fps() {
        let (sr, cfg) = (16_000, AcousticVisemeConfig::default());
        let silence = vec![0.0_f32; sr as usize / 2];
        let rest_frames = extract_acoustic_visemes_60fps(&silence, sr, cfg).expect("silence");
        assert!(rest_frames.len() >= 29 && rest_frames.len() <= 31);
        assert!(rest_frames.iter().all(|f| f.viseme == AcousticVisemeId::Rest));

        for (freq, expected) in [
            (360.0_f32, AcousticVisemeId::U),
            (650.0_f32, AcousticVisemeId::O),
            (1_050.0_f32, AcousticVisemeId::A),
            (1_900.0_f32, AcousticVisemeId::E),
        ] {
            let pcm = synth_mono_sine(freq, 0.5, 250, sr);
            let frames = extract_acoustic_visemes_60fps(&pcm, sr, cfg).expect("extract");
            assert!(frames.len() >= 14);
            assert_eq!(frames[frames.len() / 2].viseme, expected);
            for pair in frames.windows(2) {
                assert!(pair[0].timestamp_ms < pair[1].timestamp_ms);
                assert!(pair[0].mfcc.iter().all(|c| c.is_finite()));
            }
        }
    }

    #[test]
    fn acoustic_viseme_guards_reject_empty_nan_inf_and_zero_rate() {
        let cfg = AcousticVisemeConfig::default();
        assert!(matches!(extract_acoustic_visemes_60fps(&[], 16_000, cfg), Err(AudioError::InvalidArgument(_))));
        assert!(matches!(extract_acoustic_visemes_60fps(&[0.1, 0.2], 0, cfg), Err(AudioError::InvalidSampleRate(0))));
        assert!(matches!(extract_acoustic_visemes_60fps(&[0.1, f32::NAN], 16_000, cfg), Err(AudioError::InvalidArgument(_))));
        assert!(matches!(extract_acoustic_visemes_60fps(&[0.1, f32::INFINITY], 16_000, cfg), Err(AudioError::InvalidArgument(_))));
        let bad_cfg = AcousticVisemeConfig { silence_threshold_dbfs: -45.0, pre_emphasis: 1.5 };
        assert!(matches!(extract_acoustic_visemes_60fps(&[0.1; 512], 16_000, bad_cfg), Err(AudioError::InvalidArgument(_))));
    }
}
