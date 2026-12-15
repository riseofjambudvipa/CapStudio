// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! On-device 16 kHz mono PCM WAV RIFF parser, RMS/ZCR energy-based Voice Activity
//! Detection (VAD), spectral-centroid speaker diarization, and Whisper model tier planner.

use std::f32::consts::PI;

use serde::{Deserialize, Serialize};

use crate::error::{OfflineAiError, OfflineAiResult};
use crate::onnx_manager::QuantizationKind;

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

/// On-device Whisper model tier options with deterministic RAM and thread budgets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WhisperModelTier {
    /// Ultra-light quantized model (~128 MiB).
    Tiny,
    /// Balanced mobile default (~256 MiB).
    Base,
    /// High-accuracy multilingual model (~512 MiB).
    Small,
    /// Studio-grade multilingual model (~1200 MiB).
    Medium,
    /// Flagship high-speed large-v3-turbo model (~1800 MiB).
    LargeV3Turbo,
}

/// Static capability and RAM specification for a `WhisperModelTier`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WhisperModelSpec {
    /// Model tier enum.
    pub tier: WhisperModelTier,
    /// Stable model identifier for `OnnxSessionManager`.
    pub model_id: &'static str,
    /// Weight quantization format.
    pub quantization: QuantizationKind,
    /// Permissive SPDX license string.
    pub license_spdx: &'static str,
    /// Estimated peak RAM footprint in MiB.
    pub estimated_ram_mb: u32,
    /// Maximum recommended CPU inference threads.
    pub max_recommended_threads: usize,
}

/// Computed thread and memory execution plan for Whisper inference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WhisperThreadPlan {
    /// Selected Whisper model tier.
    pub tier: WhisperModelTier,
    /// Planned inference worker thread count.
    pub worker_threads: usize,
    /// Required RAM footprint in MiB.
    pub estimated_ram_mb: u32,
    /// Device RAM ceiling in MiB.
    pub ram_budget_mb: u32,
}

impl WhisperModelTier {
    /// Returns the static RAM, license, and threading specification for this tier.
    #[must_use]
    pub const fn spec(self) -> WhisperModelSpec {
        let (model_id, estimated_ram_mb, max_recommended_threads) = match self {
            Self::Tiny => ("whisper_tiny_int8", 128, 4),
            Self::Base => ("whisper_base_int8", 256, 4),
            Self::Small => ("whisper_small_int8", 512, 6),
            Self::Medium => ("whisper_medium_int8", 1_200, 8),
            Self::LargeV3Turbo => ("whisper_large_v3_turbo_int8", 1_800, 12),
        };
        WhisperModelSpec { tier: self, model_id, quantization: QuantizationKind::Int8, license_spdx: "MIT", estimated_ram_mb, max_recommended_threads }
    }

    /// Selects the highest-accuracy Whisper tier that fits within `ram_budget_mb`.
    pub fn select_best_for_ram(ram_budget_mb: u32) -> OfflineAiResult<Self> {
        for tier in [Self::LargeV3Turbo, Self::Medium, Self::Small, Self::Base, Self::Tiny] {
            if tier.spec().estimated_ram_mb <= ram_budget_mb { return Ok(tier); }
        }
        let tiny = Self::Tiny.spec();
        Err(OfflineAiError::MemoryBudgetExceeded { model_id: tiny.model_id.into(), required_mb: tiny.estimated_ram_mb, limit_mb: ram_budget_mb })
    }

    /// Plans worker threads for this tier while enforcing the device `ram_budget_mb` guard.
    pub fn plan_execution(self, available_cpu_cores: usize, ram_budget_mb: u32) -> OfflineAiResult<WhisperThreadPlan> {
        if available_cpu_cores == 0 { return Err(inv("available_cpu_cores must be > 0")); }
        let spec = self.spec();
        if spec.estimated_ram_mb > ram_budget_mb {
            return Err(OfflineAiError::MemoryBudgetExceeded { model_id: spec.model_id.into(), required_mb: spec.estimated_ram_mb, limit_mb: ram_budget_mb });
        }
        let usable = if available_cpu_cores > 2 { available_cpu_cores - 1 } else { available_cpu_cores };
        Ok(WhisperThreadPlan { tier: self, worker_threads: usable.min(spec.max_recommended_threads).max(1), estimated_ram_mb: spec.estimated_ram_mb, ram_budget_mb })
    }
}

fn inv(msg: impl Into<String>) -> OfflineAiError {
    OfflineAiError::InvalidArgument(msg.into())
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

fn slice_ms(samples: &[f32], sr: u32, start_ms: u64, end_ms: u64) -> &[f32] {
    let s = (((start_ms * u64::from(sr)) / 1_000) as usize).min(samples.len());
    let e = (((end_ms * u64::from(sr)) / 1_000) as usize).min(samples.len()).max(s);
    &samples[s..e]
}

fn rms_dbfs(samples: &[f32]) -> f32 {
    if samples.is_empty() { return -120.0; }
    let msq = samples.iter().map(|&x| f64::from(x) * f64::from(x)).sum::<f64>() / samples.len() as f64;
    (20.0 * msq.sqrt().max(1e-6).log10()) as f32
}

fn zcr(samples: &[f32]) -> f32 {
    if samples.len() < 2 { return 0.0; }
    let c = samples.windows(2).filter(|w| (w[0] >= 0.0 && w[1] < 0.0) || (w[0] < 0.0 && w[1] >= 0.0)).count();
    c as f32 / (samples.len() - 1) as f32
}

fn feat_dist(a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dhz, ddb) = ((a.0 - b.0) / 500.0, (a.1 - b.1) / 24.0);
    (dhz * dhz + 0.25 * ddb * ddb).sqrt()
}

fn spectral_centroid_hz(samples: &[f32], sr: u32) -> f32 {
    const N: usize = 256;
    if samples.len() < 16 { return 0.0; }
    let (mut num, mut den, mut off, bin_hz) = (0.0f64, 0.0f64, 0usize, f64::from(sr) / N as f64);
    loop {
        let (mut re, mut im) = ([0.0f32; N], [0.0f32; N]);
        let len = (off + N).min(samples.len()) - off;
        for i in 0..len {
            re[i] = samples[off + i] * 0.5 * (1.0 - (2.0 * PI * i as f32 / (N - 1) as f32).cos());
        }
        fft_radix2(&mut re, &mut im);
        for k in 1..(N / 2) {
            let mag = (f64::from(re[k]).powi(2) + f64::from(im[k]).powi(2)).sqrt();
            num += (k as f64 * bin_hz) * mag;
            den += mag;
        }
        if off + N >= samples.len() { break; }
        off += N / 2;
    }
    if den > 1e-9 { (num / den) as f32 } else { 0.0 }
}

fn fft_radix2(re: &mut [f32], im: &mut [f32]) {
    let (n, mut j) = (re.len(), 0usize);
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 { j ^= bit; bit >>= 1; }
        j ^= bit;
        if i < j { re.swap(i, j); im.swap(i, j); }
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
