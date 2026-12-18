// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust spectral-flux onset detection, autocorrelation BPM beat-grid estimation,
//! and beat-synced montage auto-cut snap planning.

use std::f32::consts::TAU;

use serde::{Deserialize, Serialize};

use crate::error::AudioError;

const FFT_SIZE: usize = 1024;
const MAX_SAMPLE_RATE_HZ: u32 = 192_000;
const SILENCE_PEAK_THRESHOLD: f32 = 1e-5;
const TEMPO_PRIOR_CENTER_BPM: f64 = 120.0;
const TEMPO_PRIOR_SIGMA_OCTAVES: f64 = 0.55;

/// Configuration for spectral-flux onset and BPM beat-grid detection.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BeatDetectConfig {
    /// Input mono PCM sample rate in Hz (`1..=192_000`).
    pub sample_rate: u32,
    /// Lower bound of the BPM search range (default `60.0`).
    pub min_bpm: f32,
    /// Upper bound of the BPM search range (default `190.0`).
    pub max_bpm: f32,
    /// Peak-picking sensitivity in `0.1..=2.0` (higher detects weaker onsets).
    pub sensitivity: f32,
    /// Number of beats per musical bar (default `4` for 4/4 time).
    pub beats_per_bar: u32,
}

impl Default for BeatDetectConfig {
    fn default() -> Self {
        Self { sample_rate: 48_000, min_bpm: 60.0, max_bpm: 190.0, sensitivity: 1.0, beats_per_bar: 4 }
    }
}

/// A single beat aligned to the estimated tempo grid.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BeatMarker {
    /// Beat timestamp in milliseconds from the start of the audio buffer.
    pub time_ms: u64,
    /// Normalized beat onset strength in `0.0..=1.0`.
    pub strength: f32,
    /// Whether this beat is the downbeat (beat 0) of its bar.
    pub is_downbeat: bool,
    /// Zero-based musical bar index.
    pub bar_index: u32,
    /// Zero-based beat index within the bar (`0..beats_per_bar`).
    pub beat_in_bar: u32,
}

/// Output report produced by [`detect_beat_grid`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BeatGridReport {
    /// Estimated tempo in beats per minute (`0.0` for silence or non-periodic audio).
    pub estimated_bpm: f32,
    /// Normalized tempo periodicity confidence in `0.0..=1.0`.
    pub confidence: f32,
    /// Total duration of the analyzed audio buffer in milliseconds.
    pub duration_ms: u64,
    /// Detected spectral-flux onset timestamps in milliseconds.
    pub onsets_ms: Vec<u64>,
    /// Phase-aligned beat grid markers with downbeat annotations.
    pub beats: Vec<BeatMarker>,
}

/// Configuration for snapping montage cut points onto a [`BeatGridReport`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CutSnapConfig {
    /// Minimum allowed spacing in milliseconds between consecutive snapped cuts.
    pub min_clip_ms: u64,
    /// Maximum distance in milliseconds a cut may move to snap onto a beat.
    pub max_snap_window_ms: u64,
    /// Prefer downbeats over regular beats when both lie within `max_snap_window_ms`.
    pub prefer_downbeats: bool,
}

impl Default for CutSnapConfig {
    fn default() -> Self {
        Self { min_clip_ms: 500, max_snap_window_ms: 150, prefer_downbeats: true }
    }
}

/// Result of snapping a single candidate cut timestamp against a beat grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnappedCut {
    /// Original requested cut timestamp in milliseconds.
    pub original_ms: u64,
    /// Final cut timestamp in milliseconds after beat snapping and clip-length enforcement.
    pub snapped_ms: u64,
    /// Signed offset `snapped_ms - original_ms` in milliseconds.
    pub delta_ms: i64,
    /// Whether the final timestamp landed on a beat marker from the grid.
    pub snapped_to_beat: bool,
    /// Whether the snapped beat marker is a bar downbeat.
    pub is_downbeat: bool,
}

/// Detects spectral-flux onsets, estimates musical BPM with octave stability,
/// and builds a downbeat-aligned beat grid from mono PCM audio.
pub fn detect_beat_grid(
    mono_pcm: &[f32],
    cfg: &BeatDetectConfig,
) -> Result<BeatGridReport, AudioError> {
    validate_beat_config(mono_pcm, cfg)?;
    let duration_ms = ((mono_pcm.len() as f64) * 1_000.0 / f64::from(cfg.sample_rate)).round() as u64;
    if mono_pcm.iter().fold(0.0_f32, |acc, &s| acc.max(s.abs())) < SILENCE_PEAK_THRESHOLD {
        return Ok(empty_report(duration_ms));
    }

    let hop_size = (cfg.sample_rate as usize / 200).clamp(32, 512);
    let flux = compute_spectral_flux(mono_pcm, hop_size);
    let max_flux = flux.iter().copied().fold(0.0_f32, f32::max);
    if max_flux <= 1e-6 || flux.len() < 4 {
        return Ok(empty_report(duration_ms));
    }

    let norm_flux: Vec<f32> = flux.iter().map(|&v| v / max_flux).collect();
    let frame_rate = f64::from(cfg.sample_rate) / hop_size as f64;
    let onsets_ms = pick_onset_peaks(&norm_flux, cfg.sensitivity, frame_rate);
    let envelope = build_onset_envelope(&norm_flux, frame_rate);

    let Some((estimated_bpm, confidence, period_frames)) =
        estimate_tempo_autocorr(&envelope, frame_rate, cfg.min_bpm, cfg.max_bpm)
    else {
        return Ok(BeatGridReport { estimated_bpm: 0.0, confidence: 0.0, duration_ms, onsets_ms, beats: Vec::new() });
    };

    let beats = build_beat_markers(&norm_flux, &envelope, period_frames, frame_rate, cfg.beats_per_bar);
    Ok(BeatGridReport { estimated_bpm, confidence, duration_ms, onsets_ms, beats })
}

/// Snaps candidate montage cut timestamps onto nearby beats or downbeats from `grid`,
/// strictly enforcing `cfg.min_clip_ms` monotonic spacing between consecutive cuts.
pub fn plan_beat_synced_cuts(
    target_cut_times_ms: &[u64],
    grid: &BeatGridReport,
    cfg: &CutSnapConfig,
) -> Result<Vec<SnappedCut>, AudioError> {
    if target_cut_times_ms.windows(2).any(|w| w[1] < w[0]) {
        return Err(AudioError::InvalidArgument("target_cut_times_ms must be non-decreasing".into()));
    }

    let mut result = Vec::with_capacity(target_cut_times_ms.len());
    let mut prev_snapped_ms: Option<u64> = None;

    for &original_ms in target_cut_times_ms {
        let min_allowed_ms = prev_snapped_ms.map_or(0, |prev| prev.saturating_add(cfg.min_clip_ms));
        let chosen = select_best_beat(&grid.beats, original_ms, min_allowed_ms, cfg.max_snap_window_ms, cfg.prefer_downbeats);
        let (snapped_ms, snapped_to_beat, is_downbeat) = match chosen {
            Some(beat) => (beat.time_ms, true, beat.is_downbeat),
            None => (original_ms.max(min_allowed_ms), false, false),
        };
        let delta_ms = (i128::from(snapped_ms) - i128::from(original_ms))
            .clamp(i128::from(i64::MIN), i128::from(i64::MAX)) as i64;
        prev_snapped_ms = Some(snapped_ms);
        result.push(SnappedCut { original_ms, snapped_ms, delta_ms, snapped_to_beat, is_downbeat });
    }
    Ok(result)
}

fn validate_beat_config(mono_pcm: &[f32], cfg: &BeatDetectConfig) -> Result<(), AudioError> {
    if cfg.sample_rate == 0 || cfg.sample_rate > MAX_SAMPLE_RATE_HZ {
        return Err(AudioError::InvalidSampleRate(cfg.sample_rate));
    }
    if mono_pcm.is_empty() {
        return Err(AudioError::InvalidArgument("mono PCM buffer must not be empty".into()));
    }
    if !mono_pcm.iter().all(|s| s.is_finite()) {
        return Err(AudioError::InvalidArgument("mono PCM buffer contains NaN or infinite samples".into()));
    }
    if !cfg.min_bpm.is_finite() || !cfg.max_bpm.is_finite() || cfg.min_bpm <= 0.0 || cfg.min_bpm >= cfg.max_bpm {
        return Err(AudioError::InvalidArgument("invalid BPM bounds: require 0 < min_bpm < max_bpm".into()));
    }
    if !cfg.sensitivity.is_finite() || !(0.1..=2.0).contains(&cfg.sensitivity) {
        return Err(AudioError::InvalidArgument("sensitivity must be finite and within 0.1..=2.0".into()));
    }
    if cfg.beats_per_bar == 0 {
        return Err(AudioError::InvalidArgument("beats_per_bar must be at least 1".into()));
    }
    Ok(())
}

fn empty_report(duration_ms: u64) -> BeatGridReport {
    BeatGridReport { estimated_bpm: 0.0, confidence: 0.0, duration_ms, onsets_ms: Vec::new(), beats: Vec::new() }
}

fn compute_spectral_flux(mono_pcm: &[f32], hop_size: usize) -> Vec<f32> {
    let num_frames = (mono_pcm.len() / hop_size).max(1);
    let hann: Vec<f32> = (0..FFT_SIZE)
        .map(|i| 0.5 * (1.0 - (TAU * i as f32 / (FFT_SIZE - 1) as f32).cos()))
        .collect();
    let mut prev_mag = vec![0.0_f32; FFT_SIZE / 2 + 1];
    let mut flux = Vec::with_capacity(num_frames);
    let (mut re, mut im) = ([0.0_f32; FFT_SIZE], [0.0_f32; FFT_SIZE]);

    for frame_idx in 0..num_frames {
        let start = frame_idx * hop_size;
        for i in 0..FFT_SIZE {
            re[i] = mono_pcm.get(start + i).copied().unwrap_or(0.0) * hann[i];
            im[i] = 0.0;
        }
        fft_radix2(&mut re, &mut im);
        let mut frame_flux = 0.0_f32;
        for (k, prev) in prev_mag.iter_mut().enumerate() {
            let mag = (1.0 + 10.0 * (re[k] * re[k] + im[k] * im[k]).sqrt()).ln();
            let diff = mag - *prev;
            if diff > 0.0 {
                frame_flux += diff;
            }
            *prev = mag;
        }
        flux.push(frame_flux);
    }
    flux
}

fn pick_onset_peaks(norm_flux: &[f32], sensitivity: f32, frame_rate: f64) -> Vec<u64> {
    let half_win = (0.075 * frame_rate).round().max(2.0) as usize;
    let min_gap = (0.055 * frame_rate).round().max(1.0) as usize;
    let (delta, floor) = (0.14 / sensitivity, 0.06 / sensitivity);
    let (mut onsets, mut last_peak) = (Vec::new(), None::<usize>);

    for (idx, &val) in norm_flux.iter().enumerate() {
        if val < floor {
            continue;
        }
        let (lo, hi) = (idx.saturating_sub(half_win), (idx + half_win + 1).min(norm_flux.len()));
        if val < norm_flux[lo..hi].iter().sum::<f32>() / (hi - lo) as f32 + delta {
            continue;
        }
        let (plo, phi) = (idx.saturating_sub(min_gap), (idx + min_gap + 1).min(norm_flux.len()));
        if !norm_flux[plo..phi].iter().enumerate().all(|(o, &v)| plo + o == idx || val >= v) {
            continue;
        }
        if let Some(prev) = last_peak
            && idx.saturating_sub(prev) < min_gap
        {
            continue;
        }
        last_peak = Some(idx);
        onsets.push(((idx as f64) * 1_000.0 / frame_rate).round() as u64);
    }
    onsets
}

fn build_onset_envelope(norm_flux: &[f32], frame_rate: f64) -> Vec<f64> {
    let half_win = (0.10 * frame_rate).round().max(2.0) as usize;
    norm_flux
        .iter()
        .enumerate()
        .map(|(i, &val)| {
            let (lo, hi) = (i.saturating_sub(half_win), (i + half_win + 1).min(norm_flux.len()));
            let mean = norm_flux[lo..hi].iter().sum::<f32>() / (hi - lo) as f32;
            f64::from((val - mean).max(0.0))
        })
        .collect()
}

fn estimate_tempo_autocorr(env: &[f64], frame_rate: f64, min_bpm: f32, max_bpm: f32) -> Option<(f32, f32, f64)> {
    let n = env.len();
    let energy: f64 = env.iter().map(|&x| x * x).sum();
    if energy <= 1e-12 || n < 8 {
        return None;
    }
    let min_lag = ((60.0 * frame_rate) / f64::from(max_bpm)).floor().max(1.0) as usize;
    let max_lag = (((60.0 * frame_rate) / f64::from(min_bpm)).ceil() as usize).min(n - 2);
    if min_lag >= max_lag {
        return None;
    }

    let mut acf = vec![0.0_f64; max_lag + 2];
    for (lag, slot) in acf.iter_mut().enumerate().take(max_lag + 1).skip(min_lag) {
        let count = n - lag;
        *slot = (0..count).map(|t| env[t] * env[t + lag]).sum::<f64>() / count as f64;
    }

    let (mut best_lag, mut best_score) = (min_lag, -1.0_f64);
    for (lag, &corr) in acf.iter().enumerate().take(max_lag + 1).skip(min_lag) {
        let bpm = 60.0 * frame_rate / lag as f64;
        let log_oct = (bpm / TEMPO_PRIOR_CENTER_BPM).ln() / std::f64::consts::LN_2;
        let score = corr * (-0.5 * (log_oct / TEMPO_PRIOR_SIGMA_OCTAVES).powi(2)).exp();
        if score > best_score {
            best_score = score;
            best_lag = lag;
        }
    }

    let confidence = (acf[best_lag] / (energy / n as f64)).clamp(0.0, 1.0) as f32;
    if confidence < 0.05 {
        return None;
    }
    let refined_lag = if best_lag > min_lag && best_lag < max_lag {
        let (y0, y1, y2) = (acf[best_lag - 1], acf[best_lag], acf[best_lag + 1]);
        let denom = y0 - 2.0 * y1 + y2;
        if denom.abs() > 1e-12 { best_lag as f64 + (0.5 * (y0 - y2) / denom).clamp(-0.5, 0.5) } else { best_lag as f64 }
    } else {
        best_lag as f64
    };
    let bpm = (60.0 * frame_rate / refined_lag).clamp(f64::from(min_bpm), f64::from(max_bpm)) as f32;
    Some((bpm, confidence, refined_lag))
}

fn build_beat_markers(
    norm_flux: &[f32],
    env: &[f64],
    period_frames: f64,
    frame_rate: f64,
    beats_per_bar: u32,
) -> Vec<BeatMarker> {
    let max_phase = (period_frames.round().max(1.0) as usize).min(env.len());
    let (mut best_phase, mut best_score) = (0usize, -1.0_f64);
    for phase in 0..max_phase {
        let (mut score, mut k) = (0.0_f64, 0usize);
        while let Some(idx) = Some((phase as f64 + k as f64 * period_frames).round() as usize).filter(|&i| i < env.len()) {
            let (lo, hi) = (idx.saturating_sub(1), (idx + 2).min(env.len()));
            score += env[lo..hi].iter().copied().fold(0.0_f64, f64::max);
            k += 1;
        }
        if score > best_score {
            best_score = score;
            best_phase = phase;
        }
    }

    let mut raw_beats: Vec<(u64, f32)> = Vec::new();
    let mut k = 0usize;
    loop {
        let pos = best_phase as f64 + k as f64 * period_frames;
        let idx = pos.round() as usize;
        if idx >= norm_flux.len() {
            break;
        }
        let (lo, hi) = (idx.saturating_sub(2), (idx + 3).min(norm_flux.len()));
        let strength = norm_flux[lo..hi].iter().copied().fold(0.0_f32, f32::max).clamp(0.0, 1.0);
        raw_beats.push(((pos * 1_000.0 / frame_rate).round() as u64, strength));
        k += 1;
    }

    let bpb = beats_per_bar as usize;
    let (mut downbeat_offset, mut best_mean) = (0usize, -1.0_f32);
    for offset in 0..bpb.min(raw_beats.len().max(1)) {
        let (mut sum, mut count) = (0.0_f32, 0usize);
        for (i, &(_, s)) in raw_beats.iter().enumerate() {
            if i % bpb == offset {
                sum += s;
                count += 1;
            }
        }
        let mean = if count > 0 { sum / count as f32 } else { 0.0 };
        if mean > best_mean + 1e-4 {
            best_mean = mean;
            downbeat_offset = offset;
        }
    }

    raw_beats
        .into_iter()
        .enumerate()
        .map(|(i, (time_ms, strength))| {
            let shifted = if downbeat_offset == 0 { i } else { i + bpb - downbeat_offset };
            let beat_in_bar = (shifted % bpb) as u32;
            BeatMarker { time_ms, strength, is_downbeat: beat_in_bar == 0, bar_index: (shifted / bpb) as u32, beat_in_bar }
        })
        .collect()
}

fn select_best_beat(
    beats: &[BeatMarker],
    original_ms: u64,
    min_allowed_ms: u64,
    max_snap_window_ms: u64,
    prefer_downbeats: bool,
) -> Option<BeatMarker> {
    let (mut best_any, mut best_downbeat) = (None, None);
    for &beat in beats {
        if beat.time_ms < min_allowed_ms || beat.time_ms.abs_diff(original_ms) > max_snap_window_ms {
            continue;
        }
        if is_better_candidate(beat, best_any, original_ms) {
            best_any = Some(beat);
        }
        if beat.is_downbeat && is_better_candidate(beat, best_downbeat, original_ms) {
            best_downbeat = Some(beat);
        }
    }
    if prefer_downbeats && best_downbeat.is_some() { best_downbeat } else { best_any }
}

fn is_better_candidate(cand: BeatMarker, cur: Option<BeatMarker>, target_ms: u64) -> bool {
    let Some(cur) = cur else { return true };
    let (cd, pd) = (cand.time_ms.abs_diff(target_ms), cur.time_ms.abs_diff(target_ms));
    cd < pd
        || (cd == pd
            && (cand.strength > cur.strength + 1e-4
                || ((cand.strength - cur.strength).abs() <= 1e-4 && cand.time_ms < cur.time_ms)))
}

fn fft_radix2(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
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
    let mut len = 2usize;
    while len <= n {
        let half = len >> 1;
        let (w_sin, w_cos) = (-TAU / len as f32).sin_cos();
        for start in (0..n).step_by(len) {
            let (mut u_re, mut u_im) = (1.0_f32, 0.0_f32);
            for k in 0..half {
                let (even, odd) = (start + k, start + k + half);
                let (t_re, t_im) = (u_re * re[odd] - u_im * im[odd], u_re * im[odd] + u_im * re[odd]);
                re[odd] = re[even] - t_re;
                im[odd] = im[even] - t_im;
                re[even] += t_re;
                im[even] += t_im;
                let next_re = u_re * w_cos - u_im * w_sin;
                u_im = u_re * w_sin + u_im * w_cos;
                u_re = next_re;
            }
        }
        len <<= 1;
    }
}
