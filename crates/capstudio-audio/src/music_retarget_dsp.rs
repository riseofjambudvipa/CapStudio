// SPDX-License-Identifier: Apache-2.0

//! Acoustic feature extraction (12-bin chroma, 13-bin MFCC, RMS), self-similarity
//! matrix, zero-crossing snap, and bounded linear resampling helpers for
//! [`crate::music_retarget`] (`M38.3`, `#149`).

use std::f64::consts::PI;

use crate::error::{AudioError, AudioResult};
use crate::music_retarget::{
    BeatFeatureVector, CHROMA_BINS, MAX_RETARGET_BEATS, MFCC_BINS,
};

const MEL_BANDS: usize = 20;

/// Extracts beat-aligned 12-bin chroma, 13-bin MFCC, and RMS features.
pub fn extract_beat_features(
    mono: &[f32],
    beat_samples: &[usize],
    sample_rate: u32,
    beats_per_bar: usize,
) -> AudioResult<Vec<BeatFeatureVector>> {
    if !(8_000..=384_000).contains(&sample_rate) {
        return Err(AudioError::InvalidSampleRate(sample_rate));
    }
    if !(1..=12).contains(&beats_per_bar) {
        return Err(AudioError::InvalidArgument(
            "beats_per_bar must be in 1..=12".into(),
        ));
    }
    if beat_samples.len() < 2 || beat_samples.len() > MAX_RETARGET_BEATS + 1 {
        return Err(AudioError::InvalidArgument(
            "beat_samples must contain between 2 and 4097 monotonic boundaries".into(),
        ));
    }
    for pair in beat_samples.windows(2) {
        if pair[0] >= pair[1] || pair[1] > mono.len() {
            return Err(AudioError::InvalidArgument(
                "beat_samples must be strictly increasing and within mono length".into(),
            ));
        }
    }

    let mut out = Vec::with_capacity(beat_samples.len() - 1);
    for (idx, pair) in beat_samples.windows(2).enumerate() {
        let slice = &mono[pair[0]..pair[1]];
        out.push(BeatFeatureVector {
            beat_index: idx,
            start_sample: pair[0],
            end_sample: pair[1],
            bar_phase: idx % beats_per_bar,
            chroma: compute_chroma_12(slice, sample_rate),
            mfcc: compute_mfcc_13(slice, sample_rate),
            rms: compute_rms(slice),
        });
    }
    Ok(out)
}

/// Computes the symmetric `[N x N]` beat self-similarity matrix in `[0.0, 1.0]`.
#[must_use]
pub fn compute_beat_similarity_matrix(features: &[BeatFeatureVector]) -> Vec<Vec<f32>> {
    let n = features.len();
    let mut ssm = vec![vec![0.0_f32; n]; n];
    for i in 0..n {
        ssm[i][i] = 1.0;
        for j in (i + 1)..n {
            let chroma_sim = cosine_sim(&features[i].chroma, &features[j].chroma);
            let mfcc_sim = (cosine_sim(&features[i].mfcc, &features[j].mfcc) + 1.0) * 0.5;
            let rms_diff = (features[i].rms - features[j].rms).abs();
            let rms_sim =
                (1.0 - rms_diff / (features[i].rms.max(features[j].rms) + 1e-4)).clamp(0.0, 1.0);
            let score = (0.45 * chroma_sim + 0.40 * mfcc_sim + 0.15 * rms_sim).clamp(0.0, 1.0);
            ssm[i][j] = score;
            ssm[j][i] = score;
        }
    }
    ssm
}

pub(crate) fn find_zero_crossing_offset(mono: &[f32], start: usize, window: usize) -> usize {
    let end = (start + window).min(mono.len().saturating_sub(1));
    for pos in start..end {
        if (mono[pos] <= 0.0 && mono[pos + 1] >= 0.0) || (mono[pos] >= 0.0 && mono[pos + 1] <= 0.0)
        {
            return pos - start;
        }
    }
    0
}

pub(crate) fn resample_linear(input: &[f32], out_len: usize) -> Vec<f32> {
    if input.is_empty() || out_len == 0 {
        return Vec::new();
    }
    if input.len() == out_len {
        return input.to_vec();
    }
    let mut out = Vec::with_capacity(out_len);
    let scale = (input.len() - 1) as f64 / (out_len.saturating_sub(1).max(1)) as f64;
    for i in 0..out_len {
        let pos = i as f64 * scale;
        let idx = (pos.floor() as usize).min(input.len() - 1);
        let frac = (pos - idx as f64) as f32;
        let a = input[idx];
        let b = input[(idx + 1).min(input.len() - 1)];
        out.push(a + (b - a) * frac);
    }
    out
}

fn compute_rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum_sq: f64 = samples.iter().map(|&s| f64::from(s) * f64::from(s)).sum();
    (sum_sq / samples.len() as f64).sqrt() as f32
}

fn goertzel_power(samples: &[f32], freq_hz: f64, sample_rate: u32) -> f64 {
    let len = samples.len().min(2048);
    if len == 0 {
        return 0.0;
    }
    let omega = 2.0 * PI * freq_hz / f64::from(sample_rate);
    let coeff = 2.0 * omega.cos();
    let (mut s1, mut s2) = (0.0_f64, 0.0_f64);
    for &x in &samples[..len] {
        let s0 = f64::from(x) + coeff * s1 - s2;
        s2 = s1;
        s1 = s0;
    }
    (s1 * s1 + s2 * s2 - coeff * s1 * s2).max(0.0) / (len as f64 * len as f64)
}

fn compute_chroma_12(samples: &[f32], sample_rate: u32) -> [f32; CHROMA_BINS] {
    let mut chroma = [0.0_f64; CHROMA_BINS];
    for octave in 2..=5 {
        for (pc, slot) in chroma.iter_mut().enumerate() {
            let midi = 12 * (octave + 1) + pc as i32;
            let freq = 440.0 * 2.0_f64.powf(f64::from(midi - 69) / 12.0);
            if freq < f64::from(sample_rate) * 0.45 {
                *slot += goertzel_power(samples, freq, sample_rate);
            }
        }
    }
    let norm = chroma.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-12);
    let mut out = [0.0_f32; CHROMA_BINS];
    for i in 0..CHROMA_BINS {
        out[i] = (chroma[i] / norm) as f32;
    }
    out
}

fn compute_mfcc_13(samples: &[f32], sample_rate: u32) -> [f32; MFCC_BINS] {
    let mel_min = 2595.0 * (1.0 + 80.0 / 700.0_f64).log10();
    let max_hz = (f64::from(sample_rate) * 0.45).min(8000.0);
    let mel_max = 2595.0 * (1.0 + max_hz / 700.0_f64).log10();
    let mut log_mel = [0.0_f64; MEL_BANDS];
    for (m, slot) in log_mel.iter_mut().enumerate() {
        let frac = (m as f64 + 0.5) / MEL_BANDS as f64;
        let mel = mel_min + frac * (mel_max - mel_min);
        let hz = 700.0 * (10.0_f64.powf(mel / 2595.0) - 1.0);
        *slot = (goertzel_power(samples, hz, sample_rate) + 1e-12).ln();
    }
    let mut mfcc = [0.0_f32; MFCC_BINS];
    for (k, slot) in mfcc.iter_mut().enumerate() {
        let sum: f64 = log_mel
            .iter()
            .enumerate()
            .map(|(m, &val)| val * (PI * k as f64 * (m as f64 + 0.5) / MEL_BANDS as f64).cos())
            .sum();
        *slot = sum as f32;
    }
    mfcc
}

fn cosine_sim(a: &[f32], b: &[f32]) -> f32 {
    let mut dot = 0.0_f64;
    let mut na = 0.0_f64;
    let mut nb = 0.0_f64;
    for (&x, &y) in a.iter().zip(b.iter()) {
        let fx = f64::from(x);
        let fy = f64::from(y);
        dot += fx * fy;
        na += fx * fx;
        nb += fy * fy;
    }
    let denom = (na * nb).sqrt();
    if denom < 1e-12 {
        0.0
    } else {
        (dot / denom).clamp(-1.0, 1.0) as f32
    }
}
