// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! On-device 16 kHz mono PCM WAV RIFF parser, RMS/ZCR energy-based Voice Activity
//! Detection (VAD), spectral-centroid speaker diarization, and Whisper model tier planner.

use serde::{Deserialize, Serialize};

use crate::error::OfflineAiResult;

mod dsp_and_planner;

use self::dsp_and_planner::{feat_dist, inv, rms_dbfs, slice_ms, spectral_centroid_hz, zcr};
pub use self::dsp_and_planner::{WhisperModelSpec, WhisperModelTier, WhisperThreadPlan};

/// Required Whisper PCM sample rate in Hz.
pub const WHISPER_SAMPLE_RATE_HZ: u32 = 16_000;

/// Decoded 16 kHz mono 16-bit PCM WAV audio normalized to `[-1.0, 1.0]`.
#[derive(Debug, Clone, PartialEq)]
pub struct WavPcm16kMono {
    /// Sample rate in Hz (always `16_000`).
    pub sample_rate_hz: u32,
    /// Channel count (always `1`).
    pub channels: u16,
    /// Bits per sample (always `16`).
    pub bits_per_sample: u16,
    /// Normalized mono PCM samples in `[-1.0, 1.0]`.
    pub samples: Vec<f32>,
}

/// Parses and validates a 16 kHz mono 16-bit PCM WAV buffer with RIFF odd-byte chunk alignment.
pub fn parse_wav_16khz_mono(bytes: &[u8]) -> OfflineAiResult<WavPcm16kMono> {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(inv("invalid WAV header: missing RIFF/WAVE signature"));
    }
    if u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) < 4 {
        return Err(inv("corrupt WAV header: RIFF size too small"));
    }
    let (mut offset, mut fmt_found, mut data_samples) = (12usize, false, None);
    while offset + 8 <= bytes.len() {
        let id = &bytes[offset..offset + 4];
        let sz = u32::from_le_bytes([bytes[offset + 4], bytes[offset + 5], bytes[offset + 6], bytes[offset + 7]]) as usize;
        let start = offset + 8;
        let end = start.checked_add(sz).ok_or_else(|| inv("WAV chunk size overflow"))?;
        if end > bytes.len() {
            return Err(inv(format!("truncated WAV chunk ({end} > {})", bytes.len())));
        }
        let payload = &bytes[start..end];
        if id == b"fmt " {
            if payload.len() < 16 { return Err(inv("corrupt WAV fmt chunk")); }
            let (fmt, ch) = (u16::from_le_bytes([payload[0], payload[1]]), u16::from_le_bytes([payload[2], payload[3]]));
            let sr = u32::from_le_bytes([payload[4], payload[5], payload[6], payload[7]]);
            let bps = u16::from_le_bytes([payload[14], payload[15]]);
            if fmt != 1 || ch != 1 || sr != WHISPER_SAMPLE_RATE_HZ || bps != 16 {
                return Err(inv(format!("unsupported WAV fmt: pcm={fmt} ch={ch} sr={sr} bps={bps}")));
            }
            fmt_found = true;
        } else if id == b"data" {
            if payload.is_empty() || !payload.len().is_multiple_of(2) {
                return Err(inv("invalid WAV data chunk: must be non-empty 16-bit PCM"));
            }
            let (pairs, _) = payload.as_chunks::<2>();
            data_samples = Some(pairs.iter().map(|p| f32::from(i16::from_le_bytes(*p)) / 32_768.0).collect());
        }
        // RIFF chunks are word-aligned: odd-sized chunks carry a 1-byte pad.
        offset = match start.checked_add(sz + (sz & 1)) { Some(n) => n, None => break };
    }
    if !fmt_found { return Err(inv("WAV missing required fmt chunk")); }
    let samples = data_samples.ok_or_else(|| inv("WAV missing required data chunk"))?;
    Ok(WavPcm16kMono { sample_rate_hz: WHISPER_SAMPLE_RATE_HZ, channels: 1, bits_per_sample: 16, samples })
}

/// Encodes normalized mono `[-1.0, 1.0]` samples into a 16 kHz 16-bit PCM WAV buffer.
pub fn encode_wav_16khz_mono(samples: &[f32]) -> OfflineAiResult<Vec<u8>> {
    if samples.is_empty() { return Err(inv("cannot encode empty PCM sample buffer")); }
    let data_bytes = u32::try_from(samples.len().saturating_mul(2)).map_err(|_| inv("PCM exceeds RIFF limit"))?;
    let riff_size = data_bytes.checked_add(36).ok_or_else(|| inv("WAV exceeds RIFF limit"))?;
    let mut out = Vec::with_capacity(44 + data_bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_size.to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&WHISPER_SAMPLE_RATE_HZ.to_le_bytes());
    out.extend_from_slice(&(WHISPER_SAMPLE_RATE_HZ * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());
    for &s in samples {
        out.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32_767.0).round() as i16).to_le_bytes());
    }
    Ok(out)
}

/// Configuration for RMS/ZCR energy-based Voice Activity Detection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VadConfig {
    /// Analysis frame window in milliseconds (default `20`).
    pub frame_ms: u32,
    /// Minimum RMS threshold in dBFS to classify a frame as speech (default `-38.0`).
    pub threshold_dbfs: f32,
    /// Minimum zero-crossing rate for speech (default `0.002`).
    pub min_zcr: f32,
    /// Maximum zero-crossing rate before treating frame as static (default `0.55`).
    pub max_zcr: f32,
    /// Minimum speech segment duration in milliseconds (default `120`).
    pub min_speech_ms: u64,
    /// Minimum silence duration in milliseconds to split/cut silence (default `300`).
    pub min_silence_ms: u64,
    /// Safety padding in milliseconds around detected speech (default `60`).
    pub padding_ms: u64,
}

impl Default for VadConfig {
    fn default() -> Self {
        Self { frame_ms: 20, threshold_dbfs: -38.0, min_zcr: 0.002, max_zcr: 0.55, min_speech_ms: 120, min_silence_ms: 300, padding_ms: 60 }
    }
}

/// A detected speech or silence time interval with acoustic metrics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimeSegment {
    /// Inclusive start timestamp in milliseconds.
    pub start_ms: u64,
    /// Exclusive end timestamp in milliseconds.
    pub end_ms: u64,
    /// Segment RMS level in dBFS.
    pub rms_dbfs: f32,
    /// Segment zero-crossing rate in `[0.0, 1.0]`.
    pub zcr: f32,
}

/// Detects active speech segments using RMS energy (dBFS) and zero-crossing rate (ZCR).
pub fn detect_speech_segments(samples: &[f32], sample_rate_hz: u32, config: &VadConfig) -> OfflineAiResult<Vec<TimeSegment>> {
    validate_vad(samples, sample_rate_hz, config)?;
    let frame_len = ((u64::from(sample_rate_hz) * u64::from(config.frame_ms)) / 1_000).max(1) as usize;
    let total_ms = (samples.len() as u64 * 1_000) / u64::from(sample_rate_hz);
    let total_frames = samples.chunks(frame_len).len();

    let (mut raw, mut active_start) = (Vec::new(), None);
    for (idx, chunk) in samples.chunks(frame_len).enumerate() {
        let s_ms = (idx as u64 * frame_len as u64 * 1_000) / u64::from(sample_rate_hz);
        let e_ms = (((idx as u64 * frame_len as u64) + chunk.len() as u64) * 1_000) / u64::from(sample_rate_hz);
        let (db, z) = (rms_dbfs(chunk), zcr(chunk));
        if db >= config.threshold_dbfs && z >= config.min_zcr && z <= config.max_zcr {
            active_start.get_or_insert(s_ms);
        } else if let Some(s) = active_start.take() {
            raw.push((s, s_ms.max(s + 1)));
        }
        if idx + 1 == total_frames && let Some(s) = active_start.take() {
            raw.push((s, e_ms.max(s + 1)));
        }
    }

    let mut bridged: Vec<(u64, u64)> = Vec::new();
    for (s, e) in raw {
        if let Some(last) = bridged.last_mut() && s.saturating_sub(last.1) < config.min_silence_ms {
            last.1 = last.1.max(e);
        } else {
            bridged.push((s, e));
        }
    }

    let mut padded: Vec<(u64, u64)> = Vec::new();
    for (s, e) in bridged {
        if e.saturating_sub(s) < config.min_speech_ms { continue; }
        let (ps, pe) = (s.saturating_sub(config.padding_ms), e.saturating_add(config.padding_ms).min(total_ms));
        if let Some(last) = padded.last_mut() && ps <= last.1 {
            last.1 = last.1.max(pe);
        } else {
            padded.push((ps, pe));
        }
    }
    Ok(padded.into_iter().filter(|(s, e)| e > s).map(|(s, e)| make_segment(samples, sample_rate_hz, s, e)).collect())
}

/// Computes removable silence intervals (`>= config.min_silence_ms`) between speech segments.
pub fn compute_silence_cut_list(samples: &[f32], sample_rate_hz: u32, config: &VadConfig) -> OfflineAiResult<Vec<TimeSegment>> {
    validate_vad(samples, sample_rate_hz, config)?;
    let total_ms = (samples.len() as u64 * 1_000) / u64::from(sample_rate_hz);
    let speech = detect_speech_segments(samples, sample_rate_hz, config)?;
    let (mut cuts, mut cursor) = (Vec::new(), 0u64);
    for seg in &speech {
        if seg.start_ms.saturating_sub(cursor) >= config.min_silence_ms {
            cuts.push(make_segment(samples, sample_rate_hz, cursor, seg.start_ms));
        }
        cursor = cursor.max(seg.end_ms);
    }
    if total_ms.saturating_sub(cursor) >= config.min_silence_ms {
        cuts.push(make_segment(samples, sample_rate_hz, cursor, total_ms));
    }
    Ok(cuts)
}


/// Computes removable silence intervals using `earshot` neural VAD speech segments.
pub fn compute_neural_silence_cut_list(
    samples: &[f32],
    sample_rate_hz: u32,
    config: &crate::neural_vad::NeuralVadConfig,
) -> OfflineAiResult<Vec<TimeSegment>> {
    let speech = crate::neural_vad::detect_neural_speech_segments(samples, sample_rate_hz, config)?;
    let total_ms = (samples.len() as u64 * 1_000) / u64::from(sample_rate_hz);
    let (mut cuts, mut cursor) = (Vec::new(), 0u64);
    for seg in &speech {
        if seg.start_ms.saturating_sub(cursor) >= config.min_silence_ms {
            cuts.push(make_segment(samples, sample_rate_hz, cursor, seg.start_ms));
        }
        cursor = cursor.max(seg.end_ms);
    }
    if total_ms.saturating_sub(cursor) >= config.min_silence_ms {
        cuts.push(make_segment(samples, sample_rate_hz, cursor, total_ms));
    }
    Ok(cuts)
}

/// Configuration for spectral-centroid and energy-profile speaker diarization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiarizationConfig {
    /// Maximum number of distinct speakers to cluster (`1..=8`, default `2`).
    pub max_speakers: usize,
    /// Maximum pause in ms to merge adjacent same-speaker segments (default `850`).
    pub merge_gap_ms: u64,
    /// Minimum spectral centroid separation in Hz to allocate a new speaker (default `250.0`).
    pub centroid_separation_hz: f32,
}

impl Default for DiarizationConfig {
    fn default() -> Self {
        Self { max_speakers: 2, merge_gap_ms: 850, centroid_separation_hz: 250.0 }
    }
}

/// Speaker-attributed timeline segment produced by `diarize_segments`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiarizedSegment {
    /// Deterministic speaker label (`"Speaker 1"`, `"Speaker 2"`, ...).
    pub speaker: String,
    /// Zero-based speaker index.
    pub speaker_index: usize,
    /// Inclusive start timestamp in milliseconds.
    pub start_ms: u64,
    /// Exclusive end timestamp in milliseconds.
    pub end_ms: u64,
    /// Mean spectral centroid in Hz for this segment.
    pub spectral_centroid_hz: f32,
    /// Mean RMS level in dBFS for this segment.
    pub rms_dbfs: f32,
}

/// Assigns deterministic speaker labels (`Speaker 1`, `Speaker 2`, ...) using spectral-centroid
/// and energy-profile clustering, then merges adjacent same-speaker segments.
pub fn diarize_segments(
    samples: &[f32],
    sample_rate_hz: u32,
    speech_segments: &[TimeSegment],
    config: &DiarizationConfig,
) -> OfflineAiResult<Vec<DiarizedSegment>> {
    if sample_rate_hz == 0 || samples.is_empty() {
        return Err(inv("diarization requires non-empty samples and sample_rate_hz > 0"));
    }
    if !(1..=8).contains(&config.max_speakers) {
        return Err(inv(format!("max_speakers must be in 1..=8, got {}", config.max_speakers)));
    }
    if speech_segments.is_empty() { return Ok(Vec::new()); }

    let feats: Vec<(f32, f32)> = speech_segments
        .iter()
        .map(|seg| {
            let sl = slice_ms(samples, sample_rate_hz, seg.start_ms, seg.end_ms);
            (spectral_centroid_hz(sl, sample_rate_hz), rms_dbfs(sl))
        })
        .collect();

    let mut centers = vec![feats[0]];
    while centers.len() < config.max_speakers && centers.len() < feats.len() {
        let next = feats
            .iter()
            .enumerate()
            .filter_map(|(i, &f)| {
                let gap = centers.iter().map(|&c| (f.0 - c.0).abs()).fold(f32::INFINITY, f32::min);
                let dist = centers.iter().map(|&c| feat_dist(f, c)).fold(f32::INFINITY, f32::min);
                (gap >= config.centroid_separation_hz).then_some((i, dist))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1));
        match next { Some((idx, _)) => centers.push(feats[idx]), None => break }
    }

    let mut assign = vec![0usize; feats.len()];
    for _ in 0..12 {
        let mut changed = false;
        for (i, &f) in feats.iter().enumerate() {
            let best = centers.iter().enumerate().min_by(|(_, a), (_, b)| feat_dist(f, **a).total_cmp(&feat_dist(f, **b))).map_or(0, |(c, _)| c);
            if assign[i] != best { assign[i] = best; changed = true; }
        }
        if !changed { break; }
        for (c, center) in centers.iter_mut().enumerate() {
            let (mut shz, mut sdb, mut cnt) = (0.0f32, 0.0f32, 0usize);
            for (i, _) in assign.iter().enumerate().filter(|(_, a)| **a == c) {
                shz += feats[i].0; sdb += feats[i].1; cnt += 1;
            }
            if cnt > 0 { *center = (shz / cnt as f32, sdb / cnt as f32); }
        }
    }

    let (mut remap, mut next_id, mut merged) = (vec![None; centers.len()], 0usize, Vec::<DiarizedSegment>::new());
    for (idx, seg) in speech_segments.iter().enumerate() {
        let speaker_index = *remap[assign[idx]].get_or_insert_with(|| { let id = next_id; next_id += 1; id });
        let (hz, db) = feats[idx];
        if let Some(last) = merged.last_mut()
            && last.speaker_index == speaker_index
            && seg.start_ms.saturating_sub(last.end_ms) <= config.merge_gap_ms
        {
            let (d1, d2) = (last.end_ms.saturating_sub(last.start_ms).max(1) as f32, seg.end_ms.saturating_sub(seg.start_ms).max(1) as f32);
            last.end_ms = last.end_ms.max(seg.end_ms);
            last.spectral_centroid_hz = (last.spectral_centroid_hz * d1 + hz * d2) / (d1 + d2);
            last.rms_dbfs = (last.rms_dbfs * d1 + db * d2) / (d1 + d2);
            continue;
        }
        merged.push(DiarizedSegment {
            speaker: format!("Speaker {}", speaker_index + 1),
            speaker_index, start_ms: seg.start_ms, end_ms: seg.end_ms, spectral_centroid_hz: hz, rms_dbfs: db,
        });
    }
    Ok(merged)
}

fn validate_vad(samples: &[f32], sr: u32, cfg: &VadConfig) -> OfflineAiResult<()> {
    if samples.is_empty() || sr == 0 || cfg.frame_ms == 0 {
        return Err(inv("VAD requires non-empty samples, sample_rate_hz > 0, and frame_ms > 0"));
    }
    Ok(())
}

fn make_segment(samples: &[f32], sr: u32, start_ms: u64, end_ms: u64) -> TimeSegment {
    let sl = slice_ms(samples, sr, start_ms, end_ms);
    TimeSegment { start_ms, end_ms, rms_dbfs: rms_dbfs(sl), zcr: zcr(sl) }
}
