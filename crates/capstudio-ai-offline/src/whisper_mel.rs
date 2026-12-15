// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! 16 kHz 30-second Whisper audio chunk framing and Whisper-normalized log-mel spectrogram DSP.

use std::f32::consts::PI;

use crate::error::{OfflineAiError, OfflineAiResult};
use crate::vad_diarization::WHISPER_SAMPLE_RATE_HZ;
use crate::whisper_onnx::{
    WHISPER_CHUNK_SAMPLES, WHISPER_HOP_LENGTH, WHISPER_MAX_TIMESTAMP_MS, WHISPER_N_FFT,
    WhisperMelChunk,
};

/// Splits an arbitrary-length 16 kHz mono PCM buffer into 30-second (`480_000` sample) chunks,
/// zero-padding the trailing chunk to exact Whisper encoder length.
pub fn frame_whisper_chunks(pcm_16k: &[f32]) -> OfflineAiResult<Vec<Vec<f32>>> {
    if pcm_16k.is_empty() {
        return Err(OfflineAiError::InvalidArgument(
            "Whisper framing requires non-empty 16 kHz PCM audio".into(),
        ));
    }
    let mut chunks = Vec::with_capacity(pcm_16k.len().div_ceil(WHISPER_CHUNK_SAMPLES));
    for slice in pcm_16k.chunks(WHISPER_CHUNK_SAMPLES) {
        let mut padded = vec![0.0f32; WHISPER_CHUNK_SAMPLES];
        padded[..slice.len()].copy_from_slice(slice);
        chunks.push(padded);
    }
    Ok(chunks)
}

/// Computes a Whisper-normalized log-mel spectrogram `[n_mels, n_frames]` for a 16 kHz PCM chunk.
pub fn compute_log_mel_spectrogram(
    chunk_pcm: &[f32],
    chunk_index: usize,
    n_mels: usize,
) -> OfflineAiResult<WhisperMelChunk> {
    if chunk_pcm.is_empty() {
        return Err(OfflineAiError::InvalidArgument(
            "cannot compute mel spectrogram on empty PCM chunk".into(),
        ));
    }
    if n_mels == 0 || n_mels > 256 {
        return Err(OfflineAiError::InvalidArgument(format!(
            "n_mels must be in 1..=256, got {n_mels}"
        )));
    }
    const FFT_N: usize = 512;
    const N_BINS: usize = FFT_N / 2 + 1;
    let n_frames = (chunk_pcm.len() / WHISPER_HOP_LENGTH).max(1);
    let hann = build_hann_window(WHISPER_N_FFT);
    let filters = build_mel_filterbank(n_mels, N_BINS, WHISPER_SAMPLE_RATE_HZ as f32);

    let mut data = vec![0.0f32; n_mels * n_frames];
    let mut max_log = f32::NEG_INFINITY;
    let mut re = [0.0f32; FFT_N];
    let mut im = [0.0f32; FFT_N];
    let mut power = [0.0f32; N_BINS];

    for frame_idx in 0..n_frames {
        re.fill(0.0);
        im.fill(0.0);
        let start = frame_idx * WHISPER_HOP_LENGTH;
        for (i, &w) in hann.iter().enumerate() {
            let sample = chunk_pcm.get(start + i).copied().unwrap_or(0.0);
            re[i] = sample * w;
        }
        fft_radix2(&mut re, &mut im);
        for k in 0..N_BINS {
            power[k] = re[k] * re[k] + im[k] * im[k];
        }
        for (m, filter) in filters.iter().enumerate() {
            let mut energy = 0.0f32;
            for &(bin, weight) in filter {
                energy += power[bin] * weight;
            }
            let log_spec = energy.max(1e-10).log10();
            if log_spec > max_log {
                max_log = log_spec;
            }
            data[m * n_frames + frame_idx] = log_spec;
        }
    }

    let floor = max_log - 8.0;
    for val in &mut data {
        *val = (val.max(floor) + 4.0) / 4.0;
    }

    Ok(WhisperMelChunk {
        chunk_index,
        offset_ms: chunk_index as u64 * WHISPER_MAX_TIMESTAMP_MS,
        n_mels,
        n_frames,
        data,
    })
}

fn build_hann_window(len: usize) -> Vec<f32> {
    (0..len)
        .map(|i| 0.5 * (1.0 - (2.0 * PI * i as f32 / len as f32).cos()))
        .collect()
}

fn hz_to_mel(hz: f32) -> f32 {
    2595.0 * (1.0 + hz / 700.0).log10()
}

fn mel_to_hz(mel: f32) -> f32 {
    700.0 * (10.0f32.powf(mel / 2595.0) - 1.0)
}

fn build_mel_filterbank(n_mels: usize, n_bins: usize, sample_rate: f32) -> Vec<Vec<(usize, f32)>> {
    let mel_min = hz_to_mel(0.0);
    let mel_max = hz_to_mel(sample_rate / 2.0);
    let points: Vec<f32> = (0..=(n_mels + 1))
        .map(|i| mel_to_hz(mel_min + (mel_max - mel_min) * i as f32 / (n_mels + 1) as f32))
        .collect();
    let bin_hz = (sample_rate / 2.0) / (n_bins - 1) as f32;

    (0..n_mels)
        .map(|m| {
            let (left, center, right) = (points[m], points[m + 1], points[m + 2]);
            let norm = 2.0 / (right - left).max(1e-6);
            let mut weights = Vec::new();
            for bin in 0..n_bins {
                let f = bin as f32 * bin_hz;
                let w = if f >= left && f <= center {
                    (f - left) / (center - left).max(1e-6)
                } else if f > center && f <= right {
                    (right - f) / (right - center).max(1e-6)
                } else {
                    0.0
                };
                if w > 0.0 {
                    weights.push((bin, w * norm));
                }
            }
            weights
        })
        .collect()
}

fn fft_radix2(re: &mut [f32], im: &mut [f32]) {
    let (n, mut j) = (re.len(), 0usize);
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
        let ang = -2.0 * PI / len as f32;
        let (wl_re, wl_im, half) = (ang.cos(), ang.sin(), len / 2);
        for i in (0..n).step_by(len) {
            let (mut w_re, mut w_im) = (1.0f32, 0.0f32);
            for k in 0..half {
                let (u_re, u_im) = (re[i + k], im[i + k]);
                let v_re = re[i + k + half] * w_re - im[i + k + half] * w_im;
                let v_im = re[i + k + half] * w_im + im[i + k + half] * w_re;
                re[i + k] = u_re + v_re;
                im[i + k] = u_im + v_im;
                re[i + k + half] = u_re - v_re;
                im[i + k + half] = u_im - v_im;
                (w_re, w_im) = (w_re * wl_re - w_im * wl_im, w_re * wl_im + w_im * wl_re);
            }
        }
        len <<= 1;
    }
}
