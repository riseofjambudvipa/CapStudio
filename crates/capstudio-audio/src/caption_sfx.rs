// SPDX-License-Identifier: Apache-2.0

//! Captiono-style live sound-synced kinetic caption SFX scheduler.
//!
//! Generates deterministic, humanized per-character or per-word sound-effect trigger events
//! (typewriter, mechanical keystroke, pop, whoosh) with non-repeating round-robin sample variants,
//! micro pitch/gain variation, and automatic voice-bed ducking.

use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};

/// Built-in kinetic caption sound-effect style presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptionSfxPreset {
    /// Crisp vintage typewriter clack.
    Typewriter,
    /// Tactile mechanical keyboard keystroke.
    MechanicalKeystroke,
    /// Soft bubble / UI pop on word reveal.
    SoftPop,
    /// Subtle air whoosh on kinetic emphasis entrance.
    Whoosh,
}

/// Granularity at which sound effects fire as captions animate onto screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptionTriggerMode {
    /// Fire a sound event for each visible (non-whitespace) character across the token window.
    PerCharacter,
    /// Fire a single sound event at the start of each spoken word token.
    PerWord,
}

/// Timed caption word/token aligned with ASR/timeline timestamps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptionTokenTiming {
    /// Spoken word or phrase segment.
    pub text: String,
    /// Inclusive start timestamp in milliseconds.
    pub start_ms: u64,
    /// Exclusive end timestamp in milliseconds.
    pub end_ms: u64,
}

/// Configuration for humanized sound-synced kinetic caption SFX scheduling.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CaptionSfxConfig {
    /// Sound preset to trigger.
    pub preset: CaptionSfxPreset,
    /// Whether to trigger per character or per word.
    pub trigger_mode: CaptionTriggerMode,
    /// Base playback gain for SFX relative to full scale (e.g. `-12.0 dB`).
    pub base_gain_db: f32,
    /// Symmetric random pitch micro-jitter in semitones (e.g. `0.75` => `[-0.75, +0.75]`).
    pub pitch_jitter_semitones: f32,
    /// Symmetric random gain micro-jitter in dB (e.g. `1.5` => `[-1.5, +1.5]`).
    pub gain_jitter_db: f32,
    /// Voice-over auto-ducking attenuation applied to the SFX bed when speech is active (negative dB).
    pub voice_duck_db: f32,
    /// Number of round-robin sample variants available for the preset (`>= 1`).
    pub round_robin_variants: u8,
    /// Deterministic PRNG seed for reproducible timeline renders.
    pub seed: u64,
}

impl Default for CaptionSfxConfig {
    fn default() -> Self {
        Self {
            preset: CaptionSfxPreset::MechanicalKeystroke,
            trigger_mode: CaptionTriggerMode::PerCharacter,
            base_gain_db: -14.0,
            pitch_jitter_semitones: 0.65,
            gain_jitter_db: 1.5,
            voice_duck_db: -4.0,
            round_robin_variants: 4,
            seed: 0xC495_70D1_0000_0001,
        }
    }
}

/// A single scheduled sound-effect event synchronized with a caption reveal.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScheduledSfxEvent {
    /// Exact trigger timestamp in milliseconds.
    pub timestamp_ms: u64,
    /// Active sound preset.
    pub preset: CaptionSfxPreset,
    /// Selected round-robin sample variant index (`0..round_robin_variants`).
    pub variant_index: u8,
    /// Pitch shift in semitones applied to this trigger.
    pub pitch_semitones: f32,
    /// Effective gain in dB (including `base_gain_db`, micro-jitter, and `voice_duck_db`).
    pub effective_gain_db: f32,
    /// Character or word label that triggered this event.
    pub label: String,
}

/// Generates humanized, sound-synced caption SFX triggers for `tokens`.
pub fn schedule_caption_sfx(
    tokens: &[CaptionTokenTiming],
    config: CaptionSfxConfig,
) -> AudioResult<Vec<ScheduledSfxEvent>> {
    validate_caption_sfx_config(config)?;

    let mut rng = XorShift64::new(config.seed);
    let mut last_variant: Option<u8> = None;
    let mut events = Vec::new();

    for token in tokens {
        if token.end_ms < token.start_ms {
            return Err(AudioError::InvalidArgument(format!(
                "caption token `{}` has end_ms ({}) < start_ms ({})",
                token.text, token.end_ms, token.start_ms
            )));
        }

        let trimmed = token.text.trim();
        if trimmed.is_empty() {
            continue;
        }

        match config.trigger_mode {
            CaptionTriggerMode::PerWord => {
                let event = build_event(
                    token.start_ms,
                    trimmed.to_string(),
                    config,
                    &mut rng,
                    &mut last_variant,
                );
                events.push(event);
            }
            CaptionTriggerMode::PerCharacter => {
                let visible_chars: Vec<char> = trimmed
                    .chars()
                    .filter(|ch| !ch.is_whitespace())
                    .collect();
                if visible_chars.is_empty() {
                    continue;
                }
                let span_ms = token.end_ms - token.start_ms;
                let count = visible_chars.len() as u64;
                for (idx, ch) in visible_chars.into_iter().enumerate() {
                    let offset_ms = if count <= 1 {
                        0
                    } else {
                        (span_ms * idx as u64) / count
                    };
                    let event = build_event(
                        token.start_ms + offset_ms,
                        ch.to_string(),
                        config,
                        &mut rng,
                        &mut last_variant,
                    );
                    events.push(event);
                }
            }
        }
    }

    Ok(events)
}

fn validate_caption_sfx_config(config: CaptionSfxConfig) -> AudioResult<()> {
    if config.round_robin_variants == 0 {
        return Err(AudioError::InvalidArgument(
            "round_robin_variants must be at least 1".to_string(),
        ));
    }
    if !config.pitch_jitter_semitones.is_finite() || config.pitch_jitter_semitones < 0.0 {
        return Err(AudioError::InvalidArgument(
            "pitch_jitter_semitones must be finite and non-negative".to_string(),
        ));
    }
    if !config.gain_jitter_db.is_finite() || config.gain_jitter_db < 0.0 {
        return Err(AudioError::InvalidArgument(
            "gain_jitter_db must be finite and non-negative".to_string(),
        ));
    }
    if !config.voice_duck_db.is_finite() || config.voice_duck_db > 0.0 {
        return Err(AudioError::InvalidArgument(
            "voice_duck_db must be finite and <= 0.0 dB".to_string(),
        ));
    }
    Ok(())
}

fn build_event(
    timestamp_ms: u64,
    label: String,
    config: CaptionSfxConfig,
    rng: &mut XorShift64,
    last_variant: &mut Option<u8>,
) -> ScheduledSfxEvent {
    let variant_index = pick_non_repeating_variant(config.round_robin_variants, rng, *last_variant);
    *last_variant = Some(variant_index);

    let pitch_semitones = rng.next_signed_unit() * config.pitch_jitter_semitones;
    let gain_jitter = rng.next_signed_unit() * config.gain_jitter_db;
    let effective_gain_db = config.base_gain_db + config.voice_duck_db + gain_jitter;

    ScheduledSfxEvent {
        timestamp_ms,
        preset: config.preset,
        variant_index,
        pitch_semitones,
        effective_gain_db,
        label,
    }
}

fn pick_non_repeating_variant(variants: u8, rng: &mut XorShift64, last: Option<u8>) -> u8 {
    if variants == 1 {
        return 0;
    }
    let raw = (rng.next_u64() % u64::from(variants)) as u8;
    if Some(raw) == last {
        (raw + 1) % variants
    } else {
        raw
    }
}

struct XorShift64 {
    state: u64,
}

impl XorShift64 {
    fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
        }
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    /// Returns a deterministic value in `[-1.0, 1.0]`.
    fn next_signed_unit(&mut self) -> f32 {
        let unit = (self.next_u64() >> 40) as f32 / ((1_u32 << 24) - 1) as f32;
        unit * 2.0 - 1.0
    }
}
