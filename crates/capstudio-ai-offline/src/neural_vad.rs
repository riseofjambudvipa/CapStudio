// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Pure-Rust neural Voice Activity Detection (VAD) powered by `earshot` (Apache-2.0 / MIT).
//!
//! Operates on 16 kHz mono PCM (`i16` or `f32`) in 256-sample (16 ms) frames with
//! configurable aggressiveness thresholds, hangover smoothing, silence-gap bridging,
//! minimum speech duration filtering, and safety padding.

use earshot::{Detector, FRAME_SIZE as EARSHOT_FRAME_SIZE, SAMPLE_RATE as EARSHOT_SAMPLE_RATE};
use serde::{Deserialize, Serialize};

use crate::error::{OfflineAiError, OfflineAiResult};
use crate::vad_diarization::{TimeSegment, WHISPER_SAMPLE_RATE_HZ};

/// Required sample rate in Hz for `earshot` neural VAD (`16_000`).
pub const NEURAL_VAD_SAMPLE_RATE_HZ: u32 = EARSHOT_SAMPLE_RATE as u32;

/// Number of mono samples per neural VAD frame (`256` samples = 16 ms at 16 kHz).
pub const NEURAL_VAD_FRAME_SAMPLES: usize = EARSHOT_FRAME_SIZE;

/// Frame duration in milliseconds (`16` ms at 16 kHz).
pub const NEURAL_VAD_FRAME_MS: u64 = 16;

/// Aggressiveness profile controlling the speech-probability decision threshold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum NeuralVadAggressiveness {
    /// Most permissive mode (highest recall for soft or distant speech, threshold `0.35`).
    Quality,
    /// Balanced default mode matching `earshot`'s native `0.50` decision boundary.
    #[default]
    LowBitrate,
    /// Stricter background-noise rejection (threshold `0.65`).
    Aggressive,
    /// Highest non-speech rejection for noisy environments (threshold `0.80`).
    VeryAggressive,
}

impl NeuralVadAggressiveness {
    /// Returns the speech probability threshold in `(0.0, 1.0)` for this profile.
    #[must_use]
    pub const fn probability_threshold(self) -> f32 {
        match self {
            Self::Quality => 0.35,
            Self::LowBitrate => 0.50,
            Self::Aggressive => 0.65,
            Self::VeryAggressive => 0.80,
        }
    }
}

/// Configuration for `earshot`-backed pure-Rust neural VAD segmentation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NeuralVadConfig {
    /// Aggressiveness profile determining the per-frame speech probability threshold.
    pub aggressiveness: NeuralVadAggressiveness,
    /// Optional explicit threshold override in `(0.0, 1.0)`. When `None`, uses `aggressiveness`.
    pub threshold_override: Option<f32>,
    /// Minimum contiguous speech segment duration in milliseconds (default `120`).
    pub min_speech_ms: u64,
    /// Minimum silence duration in milliseconds required to split speech segments (default `300`).
    pub min_silence_ms: u64,
    /// Trailing hangover duration in milliseconds kept active after speech drops (default `96`).
    pub hangover_ms: u64,
    /// Safety padding in milliseconds added around each kept speech segment (default `48`).
    pub padding_ms: u64,
}

impl Default for NeuralVadConfig {
    fn default() -> Self {
        Self {
            aggressiveness: NeuralVadAggressiveness::LowBitrate,
            threshold_override: None,
            min_speech_ms: 120,
            min_silence_ms: 300,
            hangover_ms: 96,
            padding_ms: 48,
        }
    }
}

impl NeuralVadConfig {
    /// Returns the effective probability threshold in `(0.0, 1.0)` after validating config fields.
    pub fn effective_threshold(&self) -> OfflineAiResult<f32> {
        let thresh = self
            .threshold_override
            .unwrap_or_else(|| self.aggressiveness.probability_threshold());
        if !thresh.is_finite() || !(0.0..=1.0).contains(&thresh) {
            return Err(OfflineAiError::InvalidArgument(format!(
                "neural VAD threshold must be in [0.0, 1.0], got {thresh}"
            )));
        }
        Ok(thresh)
    }
}

/// Frame-level neural VAD decision produced for a single 16 ms (256-sample) chunk.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct NeuralVadFrame {
    /// Zero-based frame index in the analyzed stream.
    pub frame_index: usize,
    /// Inclusive start timestamp in milliseconds.
    pub start_ms: u64,
    /// Exclusive end timestamp in milliseconds.
    pub end_ms: u64,
    /// Neural speech probability in `[0.0, 1.0]`.
    pub probability: f32,
    /// Whether this frame exceeded the active speech threshold.
    pub is_speech: bool,
}

/// Streaming & batch pure-Rust neural VAD engine wrapping `earshot::Detector`.
pub struct NeuralVadEngine {
    detector: Box<Detector>,
    config: NeuralVadConfig,
    threshold: f32,
}

impl std::fmt::Debug for NeuralVadEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NeuralVadEngine")
            .field("config", &self.config)
            .field("threshold", &self.threshold)
            .finish_non_exhaustive()
    }
}

impl NeuralVadEngine {
    /// Creates a new heap-backed `earshot` neural VAD engine with validated configuration.
    pub fn new(config: NeuralVadConfig) -> OfflineAiResult<Self> {
        let threshold = config.effective_threshold()?;
        Ok(Self {
            detector: Detector::default_boxed(),
            config,
            threshold,
        })
    }

    /// Returns the active configuration.
    #[must_use]
    pub const fn config(&self) -> &NeuralVadConfig {
        &self.config
    }

    /// Resets the internal neural recurrent/filter state for a new audio stream.
    pub fn reset(&mut self) {
        self.detector.reset();
    }

    /// Runs neural VAD on a single exact 256-sample (16 ms) 16 kHz `i16` frame.
    pub fn predict_frame_i16(&mut self, frame: &[i16]) -> OfflineAiResult<f32> {
        if frame.len() != NEURAL_VAD_FRAME_SAMPLES {
            return Err(OfflineAiError::InvalidArgument(format!(
                "neural VAD frame must be exactly {NEURAL_VAD_FRAME_SAMPLES} samples, got {}",
                frame.len()
            )));
        }
        Ok(self.detector.predict(frame).as_f32())
    }

    /// Runs neural VAD on a single exact 256-sample (16 ms) 16 kHz `f32` frame in `[-1.0, 1.0]`.
    pub fn predict_frame_f32(&mut self, frame: &[f32]) -> OfflineAiResult<f32> {
        if frame.len() != NEURAL_VAD_FRAME_SAMPLES {
            return Err(OfflineAiError::InvalidArgument(format!(
                "neural VAD frame must be exactly {NEURAL_VAD_FRAME_SAMPLES} samples, got {}",
                frame.len()
            )));
        }
        Ok(self.detector.predict(frame).as_f32())
    }

    /// Scores an arbitrary-length 16 kHz mono `i16` PCM stream frame-by-frame.
    pub fn analyze_frames_i16(&mut self, pcm_16k: &[i16]) -> OfflineAiResult<Vec<NeuralVadFrame>> {
        if pcm_16k.is_empty() {
            return Err(OfflineAiError::InvalidArgument(
                "neural VAD requires non-empty 16 kHz PCM samples".into(),
            ));
        }
        self.reset();
        let total_ms = samples_to_ms(pcm_16k.len());
        let mut frames = Vec::with_capacity(pcm_16k.len().div_ceil(NEURAL_VAD_FRAME_SAMPLES));
        let mut scratch = [0i16; NEURAL_VAD_FRAME_SAMPLES];

        for (idx, chunk) in pcm_16k.chunks(NEURAL_VAD_FRAME_SAMPLES).enumerate() {
            let prob = if chunk.len() == NEURAL_VAD_FRAME_SAMPLES {
                self.detector.predict(chunk).as_f32()
            } else {
                scratch.fill(0);
                scratch[..chunk.len()].copy_from_slice(chunk);
                self.detector.predict(scratch.as_slice()).as_f32()
            };
            let start_ms = idx as u64 * NEURAL_VAD_FRAME_MS;
            let end_ms = ((idx as u64 + 1) * NEURAL_VAD_FRAME_MS).min(total_ms).max(start_ms + 1);
            frames.push(NeuralVadFrame {
                frame_index: idx,
                start_ms,
                end_ms,
                probability: prob,
                is_speech: prob >= self.threshold,
            });
        }
        Ok(frames)
    }

    /// Scores an arbitrary-length 16 kHz mono `f32` PCM stream frame-by-frame.
    pub fn analyze_frames_f32(&mut self, pcm_16k: &[f32]) -> OfflineAiResult<Vec<NeuralVadFrame>> {
        if pcm_16k.is_empty() {
            return Err(OfflineAiError::InvalidArgument(
                "neural VAD requires non-empty 16 kHz PCM samples".into(),
            ));
        }
        self.reset();
        let total_ms = samples_to_ms(pcm_16k.len());
        let mut frames = Vec::with_capacity(pcm_16k.len().div_ceil(NEURAL_VAD_FRAME_SAMPLES));
        let mut scratch = [0.0f32; NEURAL_VAD_FRAME_SAMPLES];

        for (idx, chunk) in pcm_16k.chunks(NEURAL_VAD_FRAME_SAMPLES).enumerate() {
            let prob = if chunk.len() == NEURAL_VAD_FRAME_SAMPLES {
                self.detector.predict(chunk).as_f32()
            } else {
                scratch.fill(0.0);
                scratch[..chunk.len()].copy_from_slice(chunk);
                self.detector.predict(scratch.as_slice()).as_f32()
            };
            let start_ms = idx as u64 * NEURAL_VAD_FRAME_MS;
            let end_ms = ((idx as u64 + 1) * NEURAL_VAD_FRAME_MS).min(total_ms).max(start_ms + 1);
            frames.push(NeuralVadFrame {
                frame_index: idx,
                start_ms,
                end_ms,
                probability: prob,
                is_speech: prob >= self.threshold,
            });
        }
        Ok(frames)
    }

    /// Detects merged speech segments from a 16 kHz mono `i16` PCM stream.
    pub fn detect_speech_segments_i16(
        &mut self,
        pcm_16k: &[i16],
    ) -> OfflineAiResult<Vec<TimeSegment>> {
        let frames = self.analyze_frames_i16(pcm_16k)?;
        let f32_samples: Vec<f32> = pcm_16k.iter().map(|&s| f32::from(s) / 32_768.0).collect();
        let total_ms = samples_to_ms(pcm_16k.len());
        Ok(merge_frames_to_segments(&frames, &f32_samples, total_ms, &self.config))
    }

    /// Detects merged speech segments from a 16 kHz mono `f32` PCM stream.
    pub fn detect_speech_segments_f32(
        &mut self,
        pcm_16k: &[f32],
    ) -> OfflineAiResult<Vec<TimeSegment>> {
        let frames = self.analyze_frames_f32(pcm_16k)?;
        let total_ms = samples_to_ms(pcm_16k.len());
        Ok(merge_frames_to_segments(&frames, pcm_16k, total_ms, &self.config))
    }
}

/// Detects active speech segments on a 16 kHz `f32` PCM stream using `earshot` neural VAD.
pub fn detect_neural_speech_segments(
    samples: &[f32],
    sample_rate_hz: u32,
    config: &NeuralVadConfig,
) -> OfflineAiResult<Vec<TimeSegment>> {
    validate_sample_rate(sample_rate_hz)?;
    let mut engine = NeuralVadEngine::new(config.clone())?;
    engine.detect_speech_segments_f32(samples)
}

/// Detects active speech segments on a 16 kHz `i16` PCM stream using `earshot` neural VAD.
pub fn detect_neural_speech_segments_i16(
    samples: &[i16],
    sample_rate_hz: u32,
    config: &NeuralVadConfig,
) -> OfflineAiResult<Vec<TimeSegment>> {
    validate_sample_rate(sample_rate_hz)?;
    let mut engine = NeuralVadEngine::new(config.clone())?;
    engine.detect_speech_segments_i16(samples)
}

/// Merges frame-level VAD decisions using hangover, silence bridging, min-speech filtering,
/// and safety padding into `TimeSegment` spans.
#[must_use]
pub fn merge_neural_vad_frames(
    frames: &[NeuralVadFrame],
    total_ms: u64,
    config: &NeuralVadConfig,
) -> Vec<(u64, u64)> {
    let hangover_frames = config.hangover_ms.div_ceil(NEURAL_VAD_FRAME_MS) as usize;
    let mut raw: Vec<(u64, u64)> = Vec::new();
    let mut active_start: Option<u64> = None;
    let mut last_speech_end: u64 = 0;
    let mut silent_streak: usize = 0;

    for frame in frames {
        if frame.is_speech {
            active_start.get_or_insert(frame.start_ms);
            last_speech_end = frame.end_ms;
            silent_streak = 0;
        } else if let Some(start) = active_start {
            silent_streak += 1;
            if silent_streak > hangover_frames {
                let end = (last_speech_end + config.hangover_ms).min(frame.start_ms).max(start + 1);
                raw.push((start, end));
                active_start = None;
                silent_streak = 0;
            }
        }
    }
    if let Some(start) = active_start {
        let end = (last_speech_end + config.hangover_ms).min(total_ms).max(start + 1);
        raw.push((start, end));
    }

    let mut bridged: Vec<(u64, u64)> = Vec::new();
    for (s, e) in raw {
        if let Some(last) = bridged.last_mut()
            && s.saturating_sub(last.1) < config.min_silence_ms
        {
            last.1 = last.1.max(e);
        } else {
            bridged.push((s, e));
        }
    }

    let mut padded: Vec<(u64, u64)> = Vec::new();
    for (s, e) in bridged {
        if e.saturating_sub(s) < config.min_speech_ms {
            continue;
        }
        let ps = s.saturating_sub(config.padding_ms);
        let pe = e.saturating_add(config.padding_ms).min(total_ms);
        if let Some(last) = padded.last_mut()
            && ps <= last.1
        {
            last.1 = last.1.max(pe);
        } else if pe > ps {
            padded.push((ps, pe));
        }
    }
    padded
}

fn merge_frames_to_segments(
    frames: &[NeuralVadFrame],
    pcm_f32: &[f32],
    total_ms: u64,
    config: &NeuralVadConfig,
) -> Vec<TimeSegment> {
    merge_neural_vad_frames(frames, total_ms, config)
        .into_iter()
        .map(|(start_ms, end_ms)| {
            let sl = slice_ms_16k(pcm_f32, start_ms, end_ms);
            TimeSegment {
                start_ms,
                end_ms,
                rms_dbfs: compute_rms_dbfs(sl),
                zcr: compute_zcr(sl),
            }
        })
        .collect()
}

fn validate_sample_rate(sample_rate_hz: u32) -> OfflineAiResult<()> {
    if sample_rate_hz != WHISPER_SAMPLE_RATE_HZ {
        return Err(OfflineAiError::InvalidArgument(format!(
            "earshot neural VAD requires {WHISPER_SAMPLE_RATE_HZ} Hz audio, got {sample_rate_hz} Hz"
        )));
    }
    Ok(())
}

fn samples_to_ms(sample_count: usize) -> u64 {
    ((sample_count as u64) * 1_000) / u64::from(NEURAL_VAD_SAMPLE_RATE_HZ)
}

fn slice_ms_16k(samples: &[f32], start_ms: u64, end_ms: u64) -> &[f32] {
    let s = (((start_ms * u64::from(NEURAL_VAD_SAMPLE_RATE_HZ)) / 1_000) as usize).min(samples.len());
    let e = (((end_ms * u64::from(NEURAL_VAD_SAMPLE_RATE_HZ)) / 1_000) as usize)
        .min(samples.len())
        .max(s);
    &samples[s..e]
}

fn compute_rms_dbfs(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return -120.0;
    }
    let msq = samples.iter().map(|&x| f64::from(x) * f64::from(x)).sum::<f64>() / samples.len() as f64;
    (20.0 * msq.sqrt().max(1e-6).log10()) as f32
}

fn compute_zcr(samples: &[f32]) -> f32 {
    if samples.len() < 2 {
        return 0.0;
    }
    let c = samples
        .windows(2)
        .filter(|w| (w[0] >= 0.0 && w[1] < 0.0) || (w[0] < 0.0 && w[1] >= 0.0))
        .count();
    c as f32 / (samples.len() - 1) as f32
}
