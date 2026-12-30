// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Sub-200ms Realtime Streaming Speech Live Caption Generator (`Voxtral Mini 4B Realtime`).
//!
//! Couples [`crate::realtime_speech_voxtral::RealtimeSpeechSession`] with deterministic
//! word-timed `.srt` and `.vtt` caption cue emission, `0-LSB` silence/bypass gating,
//! `<= 128 MiB` mobile RAM verification, and commercial-safe SPDX license enforcement.

use serde::{Deserialize, Serialize};

use crate::error::{OfflineAiError, OfflineAiResult};
use crate::realtime_speech_voxtral::{
    MAX_REALTIME_SPEECH_LATENCY_MS, RealtimeSpeechConfig, RealtimeSpeechModelKind,
    RealtimeSpeechSession, StreamingTranscriptDelta, validate_realtime_speech_model,
};

/// Mobile RAM budget ceiling for offline streaming speech models (`128 MiB`).
pub const MOBILE_SPEECH_RAM_CAP_MIB: u32 = 128;

/// Maximum streaming audio chunks accepted in one caption batch (`600` chunks).
pub const MAX_CAPTION_STREAM_CHUNKS: usize = 600;

/// Output subtitle wire format for live streaming speech captions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RealtimeCaptionFormat {
    /// SubRip (`.srt`) with `HH:MM:SS,mmm` timestamps.
    Srt,
    /// WebVTT (`.vtt`) with `WEBVTT` header and `HH:MM:SS.mmm` timestamps.
    WebVtt,
}

/// Configuration for streaming speech-to-caption evaluation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealtimeSpeechCaptionConfig {
    /// Commercial-safe model ID (`"voxtral-mini-4b-realtime-int8"` or `"whisper-large-v3-turbo-int8"`).
    pub model_id: String,
    /// SPDX license identifier (`"Apache-2.0"` or `"MIT"`).
    pub license: String,
    /// PCM sample rate in Hz (`8000..=48000`).
    pub sample_rate_hz: u32,
    /// Streaming chunk duration in milliseconds (`20..=160`).
    pub chunk_ms: u32,
    /// BCP-47 language code (`en`, `hi`, `ar`, `es`, etc.).
    pub language_code: String,
    /// RMS voice activity energy threshold (`0.001..=0.5`).
    pub vad_rms_threshold: f32,
    /// Maximum characters per rendered caption line (`16..=84`).
    pub max_chars_per_line: usize,
    /// Subtitle output format (`srt` or `web_vtt`).
    pub format: RealtimeCaptionFormat,
    /// Exact `0-LSB` bypass flag (emits zero cues without mutating timeline captions).
    pub bypass: bool,
}

impl Default for RealtimeSpeechCaptionConfig {
    fn default() -> Self {
        Self {
            model_id: RealtimeSpeechModelKind::VoxtralMini4bRealtime
                .model_id()
                .to_owned(),
            license: RealtimeSpeechModelKind::VoxtralMini4bRealtime
                .spdx_license()
                .to_owned(),
            sample_rate_hz: 16_000,
            chunk_ms: 80,
            language_code: "en".to_owned(),
            vad_rms_threshold: 0.015,
            max_chars_per_line: 42,
            format: RealtimeCaptionFormat::Srt,
            bypass: false,
        }
    }
}

/// One finalized timed caption cue emitted from the `< 200 ms` streaming speech pipeline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RealtimeCaptionCue {
    /// 1-based sequential cue index.
    pub index: u32,
    /// Cue start time in milliseconds.
    pub start_ms: u64,
    /// Cue end time in milliseconds.
    pub end_ms: u64,
    /// Caption text payload.
    pub text: String,
    /// Mean confidence score in `0.0..=1.0`.
    pub confidence: f32,
    /// End-to-end streaming latency in milliseconds.
    pub latency_ms: u32,
}

/// Complete report from evaluating streaming speech into timed live captions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RealtimeSpeechCaptionReport {
    /// Verified model identifier.
    pub model_id: String,
    /// Verified SPDX license identifier.
    pub spdx_license: String,
    /// Active BCP-47 language code.
    pub language_code: String,
    /// End-to-end streaming latency in milliseconds.
    pub end_to_end_latency_ms: u32,
    /// True when `end_to_end_latency_ms < 200`.
    pub meets_sub200ms_target: bool,
    /// Estimated peak RAM footprint in MiB.
    pub estimated_ram_mib: u32,
    /// True when `estimated_ram_mib <= 128`.
    pub within_mobile_ram_cap: bool,
    /// True when `0-LSB` bypass was active or all chunks were pure silence.
    pub bypass_zero_lsb: bool,
    /// Number of finalized caption cues.
    pub cue_count: usize,
    /// Finalized timed caption cues.
    pub cues: Vec<RealtimeCaptionCue>,
    /// Formatted `.srt` or `.vtt` subtitle text.
    pub formatted_captions: String,
}

fn resolve_model_kind(model_id: &str) -> OfflineAiResult<RealtimeSpeechModelKind> {
    let lower = model_id.trim().to_ascii_lowercase();
    if lower.contains("whisper") {
        Ok(RealtimeSpeechModelKind::WhisperLargeV3TurboInt8)
    } else if lower.contains("voxtral") {
        Ok(RealtimeSpeechModelKind::VoxtralMini4bRealtime)
    } else {
        Err(OfflineAiError::InvalidArgument(format!(
            "unsupported commercial realtime speech model: {model_id}"
        )))
    }
}

fn format_timestamp(ms: u64, decimal_sep: char) -> String {
    let hours = ms / 3_600_000;
    let mins = (ms % 3_600_000) / 60_000;
    let secs = (ms % 60_000) / 1_000;
    let millis = ms % 1_000;
    format!("{hours:02}:{mins:02}:{secs:02}{decimal_sep}{millis:03}")
}

fn wrap_caption_text(raw: &str, max_chars: usize) -> String {
    let limit = max_chars.clamp(16, 84);
    let mut out = String::new();
    let mut line_len = 0usize;
    for word in raw.split_whitespace() {
        let wlen = word.chars().count();
        if line_len > 0 && line_len + 1 + wlen > limit {
            out.push('\n');
            line_len = 0;
        } else if line_len > 0 {
            out.push(' ');
            line_len += 1;
        }
        out.push_str(word);
        line_len += wlen;
    }
    out
}

fn serialize_cues(cues: &[RealtimeCaptionCue], format: RealtimeCaptionFormat) -> String {
    let mut out = String::new();
    let sep = match format {
        RealtimeCaptionFormat::Srt => ',',
        RealtimeCaptionFormat::WebVtt => {
            out.push_str("WEBVTT\n\n");
            '.'
        }
    };
    for cue in cues {
        out.push_str(&format!(
            "{}\n{} --> {}\n{}\n\n",
            cue.index,
            format_timestamp(cue.start_ms, sep),
            format_timestamp(cue.end_ms, sep),
            cue.text
        ));
    }
    out
}

/// Evaluates streaming PCM audio chunks into `< 200 ms` finalized timed captions
/// with commercial-safe license enforcement, `<= 128 MiB` RAM check, and `0-LSB` bypass.
pub fn evaluate_realtime_speech_captions(
    chunks: &[&[f32]],
    cfg: &RealtimeSpeechCaptionConfig,
) -> OfflineAiResult<RealtimeSpeechCaptionReport> {
    validate_realtime_speech_model(&cfg.model_id, &cfg.license)?;
    let kind = resolve_model_kind(&cfg.model_id)?;
    if !(16..=84).contains(&cfg.max_chars_per_line) {
        return Err(OfflineAiError::InvalidArgument(
            "max_chars_per_line must be within 16..=84".to_owned(),
        ));
    }
    if chunks.len() > MAX_CAPTION_STREAM_CHUNKS {
        return Err(OfflineAiError::InvalidArgument(format!(
            "chunk batch size {} exceeds max {MAX_CAPTION_STREAM_CHUNKS}",
            chunks.len()
        )));
    }

    let speech_cfg = RealtimeSpeechConfig {
        model: kind,
        sample_rate_hz: cfg.sample_rate_hz,
        chunk_ms: cfg.chunk_ms,
        language_code: cfg.language_code.clone(),
        vad_rms_threshold: cfg.vad_rms_threshold,
    };
    speech_cfg.validate()?;

    let latency_ms = speech_cfg.end_to_end_latency_ms();
    let ram_mib = kind.estimated_ram_mib();
    if cfg.bypass || chunks.is_empty() {
        return Ok(RealtimeSpeechCaptionReport {
            model_id: kind.model_id().to_owned(),
            spdx_license: kind.spdx_license().to_owned(),
            language_code: cfg.language_code.clone(),
            end_to_end_latency_ms: latency_ms,
            meets_sub200ms_target: latency_ms < MAX_REALTIME_SPEECH_LATENCY_MS,
            estimated_ram_mib: ram_mib,
            within_mobile_ram_cap: ram_mib <= MOBILE_SPEECH_RAM_CAP_MIB,
            bypass_zero_lsb: true,
            cue_count: 0,
            cues: Vec::new(),
            formatted_captions: serialize_cues(&[], cfg.format),
        });
    }

    let mut session = RealtimeSpeechSession::new(speech_cfg)?;
    let mut cues: Vec<RealtimeCaptionCue> = Vec::new();
    let mut last_partial: Option<StreamingTranscriptDelta> = None;

    for pcm in chunks {
        let delta = session.push_audio_chunk(pcm)?;
        if delta.is_final && !delta.text.is_empty() {
            let idx = (cues.len() as u32).saturating_add(1);
            cues.push(RealtimeCaptionCue {
                index: idx,
                start_ms: delta.start_ms,
                end_ms: delta.end_ms,
                text: wrap_caption_text(&delta.text, cfg.max_chars_per_line),
                confidence: delta.confidence,
                latency_ms: delta.latency_ms,
            });
            last_partial = None;
        } else if delta.speech_active {
            last_partial = Some(delta);
        }
    }

    if let Some(pending) = last_partial {
        let idx = (cues.len() as u32).saturating_add(1);
        cues.push(RealtimeCaptionCue {
            index: idx,
            start_ms: pending.start_ms,
            end_ms: pending.end_ms,
            text: wrap_caption_text(&pending.text, cfg.max_chars_per_line),
            confidence: pending.confidence,
            latency_ms: pending.latency_ms,
        });
    }

    let formatted = serialize_cues(&cues, cfg.format);
    let bypass_zero_lsb = cues.is_empty();
    Ok(RealtimeSpeechCaptionReport {
        model_id: kind.model_id().to_owned(),
        spdx_license: kind.spdx_license().to_owned(),
        language_code: cfg.language_code.clone(),
        end_to_end_latency_ms: latency_ms,
        meets_sub200ms_target: latency_ms < MAX_REALTIME_SPEECH_LATENCY_MS,
        estimated_ram_mib: ram_mib,
        within_mobile_ram_cap: ram_mib <= MOBILE_SPEECH_RAM_CAP_MIB,
        bypass_zero_lsb,
        cue_count: cues.len(),
        cues,
        formatted_captions: formatted,
    })
}
