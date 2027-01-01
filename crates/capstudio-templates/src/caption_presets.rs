// SPDX-License-Identifier: Apache-2.0

//! Captiono-style live sound-synced kinetic caption presets with per-word / per-character
//! SFX triggers, round-robin variant humanization, and voice auto-ducking metadata.

use serde::{Deserialize, Serialize};

use crate::error::{TemplateError, TemplateResult};

/// Built-in Captiono-style kinetic caption preset identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CaptionPresetId {
    /// High-retention bold word-pop captions with subtle pop SFX and highlight color.
    HormoziPop,
    /// Investigative editorial typewriter reveal with humanized mechanical keystroke SFX.
    EditorialTypewriter,
    /// Neon karaoke sweep with soft whoosh accents on phrase beats.
    NeonKaraokePulse,
    /// Clean broadcast documentary lower-third with muted SFX.
    DocumentaryLowerThird,
    /// Oversized depth-layered display typography placed behind foreground subject matte.
    GiantBehindSubject,
}

/// Visual reveal animation style for kinetic captions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CaptionMotionStyle {
    /// Elastic spring pop on active word.
    SpringPop,
    /// Crisp character-by-character typewriter reveal.
    TypewriterReveal,
    /// Smooth horizontal karaoke fill sweep.
    KaraokeSweep,
    /// Subtle upward slide + fade.
    SlideFade,
    /// Depth-masked giant headline reveal.
    DepthMaskedScale,
}

/// Granularity at which sound-synced caption SFX triggers fire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CaptionSfxTriggerMode {
    /// Trigger one SFX event per spoken word onset.
    PerWord,
    /// Trigger one SFX event per non-whitespace character across the word span.
    PerCharacter,
    /// Visual kinetic captions only (no SFX emitted).
    Silent,
}

/// Sound palette associated with a kinetic caption preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CaptionSfxVoice {
    /// Crisp mechanical keyboard switch click.
    MechanicalKeystroke,
    /// Vintage investigative typewriter strike.
    TypewriterClick,
    /// Subtle low-pass UI bubble pop.
    SoftPop,
    /// Soft air whoosh for accent words.
    WhooshAccent,
    /// Silent / disabled.
    Mute,
}

/// Full specification for a Captiono-style kinetic caption preset.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CaptionPresetSpec {
    /// Preset identifier.
    pub id: CaptionPresetId,
    /// Human-readable display label.
    pub display_name: String,
    /// Visual animation style.
    pub motion: CaptionMotionStyle,
    /// SFX trigger granularity.
    pub trigger_mode: CaptionSfxTriggerMode,
    /// SFX sound voice.
    pub sfx_voice: CaptionSfxVoice,
    /// Base SFX gain in dBFS (kept softly under narration, e.g. `-18.0` dBFS).
    pub base_gain_db: f32,
    /// Voice auto-ducking attenuation applied to SFX when speech RMS is active (dB).
    pub voice_auto_duck_db: f32,
    /// Maximum words displayed simultaneously per caption line.
    pub max_words_per_line: usize,
    /// Primary active-word highlight color (`#RRGGBB`).
    pub highlight_hex: String,
}

/// A single timed spoken word fed into the kinetic caption scheduler.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimedCaptionWord {
    /// Spoken word text (must be non-empty after trim).
    pub text: String,
    /// Word start timestamp in milliseconds.
    pub start_ms: u64,
    /// Word end timestamp in milliseconds (must be strictly greater than `start_ms`).
    pub end_ms: u64,
    /// Optional emphasis flag (triggers louder accent / highlight).
    pub emphasized: bool,
}

/// Scheduled sound-synced caption SFX cue with deterministic humanization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CaptionSfxCue {
    /// Trigger timestamp in milliseconds.
    pub time_ms: u64,
    /// Sound voice to play.
    pub voice: CaptionSfxVoice,
    /// Round-robin sample variant index (`0..4`), never repeating consecutively.
    pub variant_index: u8,
    /// Humanized pitch multiplier (e.g. `0.96..=1.04`).
    pub pitch_ratio: f32,
    /// Effective gain in dBFS after emphasis and voice auto-ducking.
    pub effective_gain_db: f32,
}

/// Returns the built-in specification for `preset_id`.
#[must_use]
pub fn builtin_caption_preset(preset_id: CaptionPresetId) -> CaptionPresetSpec {
    match preset_id {
        CaptionPresetId::HormoziPop => CaptionPresetSpec {
            id: preset_id,
            display_name: "Hormozi Pop".to_owned(),
            motion: CaptionMotionStyle::SpringPop,
            trigger_mode: CaptionSfxTriggerMode::PerWord,
            sfx_voice: CaptionSfxVoice::SoftPop,
            base_gain_db: -18.0,
            voice_auto_duck_db: -4.0,
            max_words_per_line: 3,
            highlight_hex: "#FFE600".to_owned(),
        },
        CaptionPresetId::EditorialTypewriter => CaptionPresetSpec {
            id: preset_id,
            display_name: "Editorial Typewriter".to_owned(),
            motion: CaptionMotionStyle::TypewriterReveal,
            trigger_mode: CaptionSfxTriggerMode::PerCharacter,
            sfx_voice: CaptionSfxVoice::MechanicalKeystroke,
            base_gain_db: -20.0,
            voice_auto_duck_db: -5.0,
            max_words_per_line: 6,
            highlight_hex: "#FF5A36".to_owned(),
        },
        CaptionPresetId::NeonKaraokePulse => CaptionPresetSpec {
            id: preset_id,
            display_name: "Neon Karaoke Pulse".to_owned(),
            motion: CaptionMotionStyle::KaraokeSweep,
            trigger_mode: CaptionSfxTriggerMode::PerWord,
            sfx_voice: CaptionSfxVoice::WhooshAccent,
            base_gain_db: -19.0,
            voice_auto_duck_db: -4.5,
            max_words_per_line: 4,
            highlight_hex: "#00F5D4".to_owned(),
        },
        CaptionPresetId::DocumentaryLowerThird => CaptionPresetSpec {
            id: preset_id,
            display_name: "Documentary Lower-Third".to_owned(),
            motion: CaptionMotionStyle::SlideFade,
            trigger_mode: CaptionSfxTriggerMode::Silent,
            sfx_voice: CaptionSfxVoice::Mute,
            base_gain_db: -60.0,
            voice_auto_duck_db: 0.0,
            max_words_per_line: 8,
            highlight_hex: "#FFFFFF".to_owned(),
        },
        CaptionPresetId::GiantBehindSubject => CaptionPresetSpec {
            id: preset_id,
            display_name: "Giant Words Behind Subject".to_owned(),
            motion: CaptionMotionStyle::DepthMaskedScale,
            trigger_mode: CaptionSfxTriggerMode::PerWord,
            sfx_voice: CaptionSfxVoice::WhooshAccent,
            base_gain_db: -16.0,
            voice_auto_duck_db: -3.5,
            max_words_per_line: 2,
            highlight_hex: "#FFFFFF".to_owned(),
        },
    }
}

/// Schedules deterministic, humanized Captiono-style SFX cues for `words` under `preset`.
///
/// Guarantees:
/// - Rejects empty words, inverted timestamps (`end_ms <= start_ms`), or overlapping words.
/// - Round-robin `variant_index` (`0..4`) never repeats consecutively.
/// - Applies `voice_auto_duck_db` so caption SFX stays cleanly underneath narration.
pub fn schedule_caption_sfx_cues(
    preset: &CaptionPresetSpec,
    words: &[TimedCaptionWord],
) -> TemplateResult<Vec<CaptionSfxCue>> {
    validate_timed_words(words)?;

    if preset.trigger_mode == CaptionSfxTriggerMode::Silent
        || preset.sfx_voice == CaptionSfxVoice::Mute
    {
        return Ok(Vec::new());
    }

    let mut cues = Vec::new();
    let mut prev_variant: Option<u8> = None;
    let mut step_counter = 0u64;

    for word in words {
        let emphasis_boost = if word.emphasized { 2.0 } else { 0.0 };
        let effective_gain_db = preset.base_gain_db + preset.voice_auto_duck_db + emphasis_boost;

        match preset.trigger_mode {
            CaptionSfxTriggerMode::PerWord => {
                let (variant_index, pitch_ratio) = next_humanized_variant(step_counter, prev_variant);
                prev_variant = Some(variant_index);
                step_counter += 1;
                cues.push(CaptionSfxCue {
                    time_ms: word.start_ms,
                    voice: preset.sfx_voice,
                    variant_index,
                    pitch_ratio,
                    effective_gain_db,
                });
            }
            CaptionSfxTriggerMode::PerCharacter => {
                let chars: Vec<char> = word.text.chars().filter(|c| !c.is_whitespace()).collect();
                let count = chars.len().max(1) as u64;
                let span = word.end_ms - word.start_ms;
                for idx in 0..count {
                    let offset = ((u128::from(span) * u128::from(idx)) / u128::from(count)) as u64;
                    let (variant_index, pitch_ratio) =
                        next_humanized_variant(step_counter, prev_variant);
                    prev_variant = Some(variant_index);
                    step_counter += 1;
                    cues.push(CaptionSfxCue {
                        time_ms: word.start_ms + offset,
                        voice: preset.sfx_voice,
                        variant_index,
                        pitch_ratio,
                        effective_gain_db,
                    });
                }
            }
            CaptionSfxTriggerMode::Silent => {}
        }
    }

    Ok(cues)
}

fn validate_timed_words(words: &[TimedCaptionWord]) -> TemplateResult<()> {
    let mut last_end = 0u64;
    for (idx, word) in words.iter().enumerate() {
        if word.text.trim().is_empty() {
            return Err(TemplateError::InvalidCaptionTiming {
                reason: format!("word at index {idx} cannot be empty"),
            });
        }
        if word.end_ms <= word.start_ms {
            return Err(TemplateError::InvalidCaptionTiming {
                reason: format!(
                    "word `{}` has invalid span {}..={} ms",
                    word.text, word.start_ms, word.end_ms
                ),
            });
        }
        if idx > 0 && word.start_ms < last_end {
            return Err(TemplateError::InvalidCaptionTiming {
                reason: format!(
                    "word `{}` overlaps previous word (start {} < prev end {})",
                    word.text, word.start_ms, last_end
                ),
            });
        }
        last_end = word.end_ms;
    }
    Ok(())
}

fn next_humanized_variant(step: u64, prev: Option<u8>) -> (u8, f32) {
    // Deterministic 64-bit SplitMix step so pitch and variant feel natural yet reproducible.
    let mixed = step
        .wrapping_add(0x9e37_79b9_7f4a_7c15)
        .wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let mut variant = (mixed % 4) as u8;
    if prev == Some(variant) {
        variant = (variant + 1) % 4;
    }
    let norm = ((mixed >> 16) % 81) as f32 / 1000.0; // 0.000..=0.080
    let pitch_ratio = 0.96 + norm; // 0.96..=1.04
    (variant, pitch_ratio)
}
