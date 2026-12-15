// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Feature-gated ONNX (`ort` `load-dynamic`) Whisper STT session backing,
//! 16 kHz 30-second chunk framing, log-mel spectrogram extraction, and
//! Whisper `<|0.00|>`..`<|30.00|>` timestamp-token word decoder.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::{OfflineAiError, OfflineAiResult};
use crate::onnx_manager::{ActiveOnnxSession, ExecutionProvider, OnnxSessionManager};
use crate::subtitles::{SubtitleCue, WordHighlight};
use crate::vad_diarization::{WHISPER_SAMPLE_RATE_HZ, WhisperModelTier};

pub use crate::whisper_mel::{compute_log_mel_spectrogram, frame_whisper_chunks};

/// Duration of a single Whisper encoder input chunk in seconds.
pub const WHISPER_CHUNK_SECONDS: usize = 30;

/// Number of 16 kHz mono samples in one 30-second Whisper chunk (`480_000`).
pub const WHISPER_CHUNK_SAMPLES: usize = WHISPER_SAMPLE_RATE_HZ as usize * WHISPER_CHUNK_SECONDS;

/// Whisper STFT window length in samples (`400` = 25 ms at 16 kHz).
pub const WHISPER_N_FFT: usize = 400;

/// Whisper STFT hop length in samples (`160` = 10 ms at 16 kHz).
pub const WHISPER_HOP_LENGTH: usize = 160;

/// Standard Whisper mel-filterbank channel count (`80` for tiny/base/small/medium).
pub const WHISPER_N_MELS: usize = 80;

/// Number of 10 ms spectrogram frames in a 30-second Whisper chunk (`3_000`).
pub const WHISPER_FRAMES_PER_CHUNK: usize = WHISPER_CHUNK_SAMPLES / WHISPER_HOP_LENGTH;

/// Maximum Whisper timestamp token value in milliseconds (`30_000` ms = `<|30.00|>`).
pub const WHISPER_MAX_TIMESTAMP_MS: u64 = 30_000;

/// A single word with millisecond timestamps and Whisper token confidence.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WordTimestamp {
    /// Decoded word text (Unicode/Devanagari preserved).
    pub text: String,
    /// Inclusive start timestamp in milliseconds relative to stream start.
    pub start_ms: u64,
    /// Exclusive end timestamp in milliseconds (`> start_ms`).
    pub end_ms: u64,
    /// Mean token probability confidence in `[0.0, 1.0]`.
    pub confidence: f32,
}

impl WordTimestamp {
    /// Converts this timed word into a subtitle `WordHighlight`.
    #[must_use]
    pub fn to_word_highlight(&self) -> WordHighlight {
        WordHighlight {
            text: self.text.clone(),
            start_ms: self.start_ms,
            end_ms: self.end_ms,
        }
    }
}

/// A decoded Whisper token piece paired with its softmax probability.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WhisperTokenPiece {
    /// Token string (e.g. `"<|0.00|>"`, `"<|1.24|>"`, `"<|en|>"`, or `" CapStudio"`).
    pub token: String,
    /// Token probability in `[0.0, 1.0]`.
    pub probability: f32,
}

/// Log-mel spectrogram tensor ready for Whisper ONNX encoder `[1, n_mels, n_frames]`.
#[derive(Debug, Clone, PartialEq)]
pub struct WhisperMelChunk {
    /// Zero-based 30-second chunk index.
    pub chunk_index: usize,
    /// Stream offset in milliseconds (`chunk_index * 30_000`).
    pub offset_ms: u64,
    /// Number of mel frequency bins (typically `80` or `128`).
    pub n_mels: usize,
    /// Number of time frames (typically `3_000` for a 30-second chunk).
    pub n_frames: usize,
    /// Row-major normalized log-mel values of length `n_mels * n_frames`.
    pub data: Vec<f32>,
}

/// Configuration for loading a local Whisper ONNX model via `ort` (`load-dynamic`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WhisperSessionConfig {
    /// Whisper model tier (determines model ID and RAM budget).
    pub tier: WhisperModelTier,
    /// Local filesystem path to the quantized `.onnx` encoder/decoder file.
    pub model_path: PathBuf,
    /// Optional explicit path to `libonnxruntime.{so,dylib,dll}` for dynamic loading.
    pub runtime_library_path: Option<PathBuf>,
    /// Intra-op CPU thread count (`>= 1`).
    pub intra_threads: usize,
    /// Target language code (`"en"`, `"hi"`, or `"auto"`).
    pub language: String,
}

impl WhisperSessionConfig {
    /// Builds a default configuration for `tier` and `model_path`.
    #[must_use]
    pub fn new(tier: WhisperModelTier, model_path: impl Into<PathBuf>) -> Self {
        Self {
            tier,
            model_path: model_path.into(),
            runtime_library_path: None,
            intra_threads: tier.spec().max_recommended_threads.min(4),
            language: "auto".to_string(),
        }
    }
}

/// Parses a Whisper special timestamp token (`<|0.00|>` .. `<|30.00|>`) into milliseconds.
#[must_use]
pub fn parse_whisper_timestamp_token(token: &str) -> Option<u64> {
    let inner = token.trim().strip_prefix("<|")?.strip_suffix("|>")?;
    let (secs_str, frac_str) = inner.split_once('.')?;
    if secs_str.is_empty()
        || frac_str.len() != 2
        || !secs_str.bytes().all(|b| b.is_ascii_digit())
        || !frac_str.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let secs: u64 = secs_str.parse().ok()?;
    let centis: u64 = frac_str.parse().ok()?;
    let ms = secs.checked_mul(1_000)?.checked_add(centis * 10)?;
    (ms <= WHISPER_MAX_TIMESTAMP_MS).then_some(ms)
}

/// Decodes Whisper token pieces containing `<|SS.CC|>` timestamp markers into word-level
/// `WordTimestamp` entries with confidence scores, shifted by `chunk_offset_ms`.
pub fn decode_whisper_timestamp_tokens(
    tokens: &[WhisperTokenPiece],
    chunk_offset_ms: u64,
) -> OfflineAiResult<Vec<WordTimestamp>> {
    if tokens.is_empty() {
        return Err(OfflineAiError::InvalidArgument(
            "cannot decode empty Whisper token sequence".into(),
        ));
    }

    let mut words = Vec::new();
    let mut seg_start_ms: Option<u64> = None;
    let mut buf_text = String::new();
    let mut prob_sum = 0.0f32;
    let mut prob_count = 0usize;

    for piece in tokens {
        let trimmed = piece.token.trim();
        if let Some(ts_ms) = parse_whisper_timestamp_token(trimmed) {
            if let Some(start_ms) = seg_start_ms
                && !buf_text.trim().is_empty()
            {
                let end_ms = ts_ms.max(start_ms + 20);
                let conf = if prob_count > 0 {
                    (prob_sum / prob_count as f32).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                emit_span_words(
                    &buf_text,
                    chunk_offset_ms + start_ms,
                    chunk_offset_ms + end_ms,
                    conf,
                    &mut words,
                );
                buf_text.clear();
                prob_sum = 0.0;
                prob_count = 0;
            }
            seg_start_ms = Some(ts_ms);
            continue;
        }
        // Skip non-timestamp Whisper control tokens such as <|startoftranscript|>, <|en|>, <|endoftext|>.
        if trimmed.starts_with("<|") && trimmed.ends_with("|>") {
            continue;
        }
        buf_text.push_str(&piece.token);
        prob_sum += piece.probability.clamp(0.0, 1.0);
        prob_count += 1;
    }

    if !buf_text.trim().is_empty() {
        let start_ms = seg_start_ms.unwrap_or(0);
        let conf = if prob_count > 0 {
            (prob_sum / prob_count as f32).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let approx_dur = (buf_text.split_whitespace().count() as u64).max(1) * 250;
        emit_span_words(
            &buf_text,
            chunk_offset_ms + start_ms,
            chunk_offset_ms + start_ms + approx_dur,
            conf,
            &mut words,
        );
    }

    Ok(words)
}

/// Groups decoded `WordTimestamp` entries into validated `SubtitleCue` items with word highlights.
pub fn words_to_subtitle_cues(
    words: &[WordTimestamp],
    max_words_per_cue: usize,
    max_gap_ms: u64,
    speaker: Option<&str>,
) -> OfflineAiResult<Vec<SubtitleCue>> {
    if words.is_empty() {
        return Err(OfflineAiError::InvalidArgument(
            "cannot build subtitle cues from empty word list".into(),
        ));
    }
    if max_words_per_cue == 0 {
        return Err(OfflineAiError::InvalidArgument(
            "max_words_per_cue must be > 0".into(),
        ));
    }

    let mut cues = Vec::new();
    let mut bucket: Vec<&WordTimestamp> = Vec::new();

    for word in words {
        let should_flush = !bucket.is_empty()
            && (bucket.len() >= max_words_per_cue
                || word.start_ms.saturating_sub(bucket.last().map_or(0, |w| w.end_ms)) > max_gap_ms);
        if should_flush {
            cues.push(build_cue(cues.len() + 1, &bucket, speaker)?);
            bucket.clear();
        }
        bucket.push(word);
    }
    if !bucket.is_empty() {
        cues.push(build_cue(cues.len() + 1, &bucket, speaker)?);
    }
    Ok(cues)
}

/// Returns `true` when `capstudio-ai-offline` was compiled with the `onnx-runtime` feature.
#[must_use]
pub const fn is_onnx_runtime_compiled() -> bool {
    cfg!(feature = "onnx-runtime")
}

/// Feature-gated Whisper ONNX Runtime session backed by `ort` (`load-dynamic`).
pub struct WhisperOnnxSession {
    config: WhisperSessionConfig,
    active_session: ActiveOnnxSession,
    #[cfg(feature = "onnx-runtime")]
    session: ort::session::Session,
}

impl std::fmt::Debug for WhisperOnnxSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WhisperOnnxSession")
            .field("config", &self.config)
            .field("active_session", &self.active_session)
            .finish_non_exhaustive()
    }
}

impl WhisperOnnxSession {
    /// Loads a local Whisper `.onnx` model through `OnnxSessionManager` and `ort` (`load-dynamic`).
    ///
    /// Returns structured `ModelNotFound` when the `.onnx` file is absent, or `RuntimeNotLoaded`
    /// when the dynamic ONNX Runtime library is unavailable or the `onnx-runtime` feature is disabled.
    pub fn load(
        config: WhisperSessionConfig,
        manager: &mut OnnxSessionManager,
        available_providers: &[ExecutionProvider],
    ) -> OfflineAiResult<Self> {
        let spec = config.tier.spec();
        if config.intra_threads == 0 {
            return Err(OfflineAiError::InvalidArgument(
                "intra_threads must be greater than zero".into(),
            ));
        }
        if !config.model_path.exists() {
            return Err(OfflineAiError::ModelNotFound {
                model_id: spec.model_id.to_string(),
                path: config.model_path.display().to_string(),
            });
        }

        let active_session = manager.acquire_session(spec.model_id, available_providers)?;

        #[cfg(feature = "onnx-runtime")]
        {
            let lib_path = config
                .runtime_library_path
                .clone()
                .or_else(|| std::env::var_os("ORT_DYLIB_PATH").map(PathBuf::from))
                .ok_or_else(|| {
                    OfflineAiError::RuntimeNotLoaded(
                        "no ONNX Runtime dynamic library path provided (set runtime_library_path or ORT_DYLIB_PATH)".into(),
                    )
                })?;
            if !lib_path.exists() {
                return Err(OfflineAiError::RuntimeNotLoaded(format!(
                    "ONNX Runtime dynamic library not found at `{}`",
                    lib_path.display()
                )));
            }
            let env = ort::init_from(&lib_path)
                .map_err(|e| OfflineAiError::RuntimeNotLoaded(e.to_string()))?
                .with_name("capstudio-whisper")
                .build()
                .map_err(|e| OfflineAiError::RuntimeNotLoaded(e.to_string()))?;
            let session = ort::session::Session::builder(&env)
                .map_err(|e| OfflineAiError::InferenceFailed(e.to_string()))?
                .with_intra_threads(config.intra_threads)
                .map_err(|e| OfflineAiError::InferenceFailed(e.to_string()))?
                .commit_from_file(&config.model_path)
                .map_err(|e| OfflineAiError::InferenceFailed(e.to_string()))?;
            Ok(Self {
                config,
                active_session,
                session,
            })
        }

        #[cfg(not(feature = "onnx-runtime"))]
        {
            let _ = active_session;
            Err(OfflineAiError::RuntimeNotLoaded(
                "capstudio-ai-offline compiled without `onnx-runtime` feature".into(),
            ))
        }
    }

    /// Returns the RAM-budgeted `ActiveOnnxSession` handle associated with this Whisper session.
    #[must_use]
    pub const fn active_session(&self) -> &ActiveOnnxSession {
        &self.active_session
    }

    /// Runs the loaded Whisper ONNX encoder on a `WhisperMelChunk` tensor `[1, n_mels, n_frames]`.
    pub fn run_encoder_mel(&mut self, mel: &WhisperMelChunk) -> OfflineAiResult<Vec<f32>> {
        if mel.data.len() != mel.n_mels * mel.n_frames {
            return Err(OfflineAiError::InvalidArgument(
                "mel chunk tensor size does not match n_mels * n_frames".into(),
            ));
        }

        #[cfg(feature = "onnx-runtime")]
        {
            let input_name = self
                .session
                .inputs()
                .first()
                .map(|outlet| outlet.name().to_string())
                .unwrap_or_else(|| "input_features".to_string());
            let tensor = ort::value::Tensor::from_array((
                [1usize, mel.n_mels, mel.n_frames],
                mel.data.clone(),
            ))
            .map_err(|e| OfflineAiError::InferenceFailed(e.to_string()))?;
            let outputs = self
                .session
                .run(ort::inputs![input_name.as_str() => tensor])
                .map_err(|e| OfflineAiError::InferenceFailed(e.to_string()))?;
            let (_, first_out) = outputs
                .iter()
                .next()
                .ok_or_else(|| OfflineAiError::InferenceFailed("encoder returned no outputs".into()))?;
            let (_, slice) = first_out
                .try_extract_tensor::<f32>()
                .map_err(|e| OfflineAiError::InferenceFailed(e.to_string()))?;
            Ok(slice.to_vec())
        }

        #[cfg(not(feature = "onnx-runtime"))]
        {
            Err(OfflineAiError::RuntimeNotLoaded(
                "capstudio-ai-offline compiled without `onnx-runtime` feature".into(),
            ))
        }
    }
}

fn emit_span_words(
    raw_text: &str,
    start_ms: u64,
    end_ms: u64,
    confidence: f32,
    out: &mut Vec<WordTimestamp>,
) {
    let tokens: Vec<&str> = raw_text.split_whitespace().collect();
    if tokens.is_empty() {
        return;
    }
    let span_ms = end_ms.saturating_sub(start_ms).max(tokens.len() as u64);
    let total_weight: usize = tokens.iter().map(|w| w.chars().count().max(1)).sum();
    let mut cursor = start_ms;

    for (idx, word) in tokens.iter().enumerate() {
        let weight = word.chars().count().max(1);
        let word_end = if idx + 1 == tokens.len() {
            (start_ms + span_ms).max(cursor + 1)
        } else {
            let dur = ((span_ms * weight as u64) / total_weight as u64).max(1);
            (cursor + dur).min(start_ms + span_ms)
        };
        out.push(WordTimestamp {
            text: (*word).to_string(),
            start_ms: cursor,
            end_ms: word_end.max(cursor + 1),
            confidence,
        });
        cursor = word_end;
    }
}

fn build_cue(
    index: usize,
    bucket: &[&WordTimestamp],
    speaker: Option<&str>,
) -> OfflineAiResult<SubtitleCue> {
    let start_ms = bucket.first().map_or(0, |w| w.start_ms);
    let end_ms = bucket.last().map_or(start_ms + 1, |w| w.end_ms).max(start_ms + 1);
    let text = bucket.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ");
    let words = bucket.iter().map(|w| w.to_word_highlight()).collect();
    let cue = SubtitleCue {
        index,
        start_ms,
        end_ms,
        text,
        speaker: speaker.map(str::to_string),
        words,
    };
    cue.validate()?;
    Ok(cue)
}
