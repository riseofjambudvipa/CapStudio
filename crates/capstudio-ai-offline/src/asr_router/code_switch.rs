// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Hindi/Hinglish code-switched ASR token normalization, script classification,
//! and Devanagari-to-Roman transliteration.

use serde::{Deserialize, Serialize};

use super::ScriptOutputMode;
use crate::error::{OfflineAiError, OfflineAiResult};

/// Script classification tag assigned to each normalized code-switched ASR token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TokenScriptTag {
    /// Token consists of Devanagari script characters.
    Devanagari,
    /// Token is a Romanized Hindi/Hinglish lexical item in Latin script.
    RomanHinglish,
    /// Token is standard Latin/English text.
    LatinEnglish,
    /// Token mixes Devanagari and Latin characters within a single word.
    Mixed,
    /// Token contains only digits or punctuation.
    NumericOrPunct,
}

/// Raw timed ASR token prior to code-switching normalization and validation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RawAsrToken {
    /// Raw recognized token text.
    pub text: String,
    /// Inclusive start timestamp in milliseconds.
    pub start_ms: u64,
    /// Exclusive end timestamp in milliseconds (`> start_ms`).
    pub end_ms: u64,
    /// Token recognition confidence in `[0.0, 1.0]`.
    pub confidence: f32,
}

/// Normalized code-switched ASR token with verified monotonic timestamps and script tag.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CodeSwitchedToken {
    /// Normalized token text.
    pub text: String,
    /// Inclusive start timestamp in milliseconds.
    pub start_ms: u64,
    /// Exclusive end timestamp in milliseconds (`> start_ms`).
    pub end_ms: u64,
    /// Token recognition confidence in `[0.0, 1.0]`.
    pub confidence: f32,
    /// Classified script tag for dual-script / Hinglish caption styling.
    pub script: TokenScriptTag,
}

const ROMAN_HINGLISH_LEXICON: &[&str] = &[
    "namaste", "yaar", "bhai", "kya", "hai", "hain", "nahi", "nahin", "acha", "accha", "theek",
    "thik", "bahut", "bohot", "kaise", "kaisa", "kahan", "kyun", "kyunki", "aur", "lekin", "mein",
    "hum", "tum", "aap", "woh", "yeh", "karo", "karna", "kiya", "hoga", "chalo", "dekho", "suno",
    "bolo", "samajh", "dosto", "doston", "shuru", "karte", "karta", "karti", "aaj", "kal", "abhi",
    "phir", "bilkul", "zaroor", "shukriya", "dhanyavaad", "mast", "badhiya", "sahi", "galat",
    "paisa", "paise", "waqt", "raha", "rahi", "rahe", "gaya", "gayi", "gaye", "wala", "wali",
    "wale", "bhi", "toh", "haan", "sab", "kuch", "ghar", "kaam", "baat", "duniya", "swagat",
];

/// Normalizes and tags Hindi/Hinglish code-switched ASR tokens while strictly enforcing
/// non-empty text, valid confidence, non-inverted intervals, and monotonic timestamps.
pub fn normalize_code_switched_tokens(
    tokens: &[RawAsrToken],
    script_mode: ScriptOutputMode,
) -> OfflineAiResult<Vec<CodeSwitchedToken>> {
    if tokens.is_empty() {
        return Err(OfflineAiError::InvalidArgument(
            "code-switching token slice must not be empty".to_string(),
        ));
    }

    let mut out = Vec::with_capacity(tokens.len());
    let mut prev_end_ms: Option<u64> = None;

    for (idx, tok) in tokens.iter().enumerate() {
        let trimmed = tok.text.trim();
        if trimmed.is_empty() {
            return Err(OfflineAiError::InvalidArgument(format!(
                "token at index {idx} has empty text"
            )));
        }
        if tok.end_ms <= tok.start_ms {
            return Err(OfflineAiError::InvalidArgument(format!(
                "token `{trimmed}` at index {idx} has inverted or zero-length timestamp ({}..{})",
                tok.start_ms, tok.end_ms
            )));
        }
        if let Some(prev_end) = prev_end_ms
            && tok.start_ms < prev_end
        {
            return Err(OfflineAiError::InvalidArgument(format!(
                "token `{trimmed}` at index {idx} violates monotonic timestamps ({} < prev end {prev_end})",
                tok.start_ms
            )));
        }
        if !tok.confidence.is_finite() || !(0.0..=1.0).contains(&tok.confidence) {
            return Err(OfflineAiError::InvalidArgument(format!(
                "token `{trimmed}` at index {idx} has out-of-range confidence {}",
                tok.confidence
            )));
        }

        let initial_tag = classify_token_script(trimmed);
        let (final_text, final_tag) = match (script_mode, initial_tag) {
            (ScriptOutputMode::RomanHinglish, TokenScriptTag::Devanagari) => (
                transliterate_devanagari_to_roman(trimmed),
                TokenScriptTag::RomanHinglish,
            ),
            (ScriptOutputMode::Latin, TokenScriptTag::Devanagari) => (
                transliterate_devanagari_to_roman(trimmed),
                TokenScriptTag::LatinEnglish,
            ),
            (ScriptOutputMode::RomanHinglish | ScriptOutputMode::Latin, TokenScriptTag::Mixed) => (
                transliterate_devanagari_to_roman(trimmed),
                TokenScriptTag::RomanHinglish,
            ),
            _ => (trimmed.to_string(), initial_tag),
        };

        out.push(CodeSwitchedToken {
            text: final_text,
            start_ms: tok.start_ms,
            end_ms: tok.end_ms,
            confidence: tok.confidence,
            script: final_tag,
        });
        prev_end_ms = Some(tok.end_ms);
    }

    Ok(out)
}

fn classify_token_script(token: &str) -> TokenScriptTag {
    let mut has_deva = false;
    let mut has_latin = false;
    for ch in token.chars() {
        if matches!(ch, '\u{0900}'..='\u{097F}' | '\u{A8E0}'..='\u{A8FF}') {
            has_deva = true;
        } else if ch.is_ascii_alphabetic() {
            has_latin = true;
        }
    }
    match (has_deva, has_latin) {
        (true, true) => TokenScriptTag::Mixed,
        (true, false) => TokenScriptTag::Devanagari,
        (false, true) => {
            let core: String = token
                .chars()
                .filter(|c| c.is_ascii_alphabetic())
                .map(|c| c.to_ascii_lowercase())
                .collect();
            if ROMAN_HINGLISH_LEXICON.contains(&core.as_str()) {
                TokenScriptTag::RomanHinglish
            } else {
                TokenScriptTag::LatinEnglish
            }
        }
        (false, false) => TokenScriptTag::NumericOrPunct,
    }
}

fn transliterate_devanagari_to_roman(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        let mapped = match ch {
            'अ' => "a", 'आ' | 'ा' => "aa", 'इ' | 'ि' => "i", 'ई' | 'ी' => "ee",
            'उ' | 'ु' => "u", 'ऊ' | 'ू' => "oo", 'ए' | 'े' => "e", 'ऐ' | 'ै' => "ai",
            'ओ' | 'ो' => "o", 'औ' | 'ौ' => "au", 'ं' | 'ँ' => "n", 'ः' => "h",
            'क' => "k", 'ख' => "kh", 'ग' => "g", 'घ' => "gh", 'च' => "ch", 'छ' => "chh",
            'ज' => "j", 'झ' => "jh", 'ट' | 'त' => "t", 'ठ' | 'थ' => "th",
            'ड' | 'द' => "d", 'ढ' | 'ध' => "dh", 'ण' | 'न' => "n", 'प' => "p",
            'फ' => "ph", 'ब' => "b", 'भ' => "bh", 'म' => "m", 'य' => "y", 'र' => "r",
            'ल' => "l", 'व' => "v", 'श' | 'ष' => "sh", 'स' => "s", 'ह' => "h",
            '्' => "", '।' => ".",
            other => {
                out.push(other);
                continue;
            }
        };
        out.push_str(mapped);
    }
    out
}
