// SPDX-License-Identifier: Apache-2.0

//! Milestone 16.1: Multi-Engine Streaming ASR & Hindi/Hinglish Code-Switching Router.
//!
//! Enforces a Zero-GPL, commercial-safe ONNX ASR license firewall, sequential RAM
//! caps (`<= 128 MiB` mobile streaming tier), language/script routing, and
//! deterministic Hindi/Hinglish code-switched token normalization.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::{OfflineAiError, OfflineAiResult};
use crate::onnx_manager::sha256_hex;

/// Sequential RAM cap in MiB for mobile-tier streaming ASR routing.
pub const MOBILE_ASR_RAM_CAP_MIB: u32 = 128;

/// Exhaustive allowlist of commercial-safe SPDX licenses permitted for ASR models.
pub const ASR_ALLOWED_SPDX_LICENSES: &[&str] = &[
    "MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "CC-BY-4.0",
];

/// Hard-banned non-commercial, copyleft, or restrictive ASR model identifiers/families.
pub const BANNED_ASR_MODEL_PATTERNS: &[&str] = &[
    "moonshine-community", "moonshine_community", "moonshine-v1",
    "sensevoice", "funasr",
    "seamlessm4t", "seamless-m4t", "seamless_m4t",
    "nllb-200", "nllb_200", "nllb200",
    "canary-1b-v1", "canary_1b_v1",
];

/// Supported offline ASR engine architectures in Milestone 16.1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AsrEngineKind {
    /// Moonshine v2 Ergodic Streaming Encoder (`MIT`, mobile-capable streaming).
    MoonshineV2Streaming,
    /// Whisper `large-v3-turbo` INT4 (`MIT`, 99-language multilingual fallback).
    WhisperLargeV3TurboInt4,
    /// AI4Bharat `IndicConformer-600M-Multi` (`MIT`, 22 scheduled Indian languages).
    IndicConformer600MMulti,
    /// ARTPARK/IISc `SraVaani-1.0` (`MIT`, 60+ Indian languages and regional dialects).
    SraVaani1,
    /// NVIDIA `Parakeet-TDT 0.6B v3` (`CC-BY-4.0`, 25 European languages, no Devanagari).
    ParakeetTdtV3,
}

/// Desired output script formatting mode for ASR captions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScriptOutputMode {
    /// Emit native Devanagari script for Hindi/Indic tokens.
    Devanagari,
    /// Emit Romanized Hinglish transliteration for Devanagari tokens.
    RomanHinglish,
    /// Preserve mixed Devanagari and Latin/Hinglish code-switching automatically.
    AutoCodeSwitch,
    /// Emit Latin/Roman script output only.
    Latin,
}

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

/// Registered ONNX ASR model descriptor validated by the Zero-GPL license firewall.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AsrModelDescriptor {
    /// Unique lowercase model identifier.
    pub model_id: String,
    /// Target ASR engine architecture.
    pub engine: AsrEngineKind,
    /// Verified SPDX license (`MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `CC-BY-4.0`).
    pub license_spdx: String,
    /// Estimated peak sequential RAM footprint in MiB (`>= 1`).
    pub estimated_ram_mib: u32,
    /// Whether this model supports low-latency streaming chunk inference.
    pub supports_streaming: bool,
    /// Whether this model natively supports Devanagari / Indic scripts.
    pub supports_devanagari: bool,
    /// Expected lowercase 64-character SHA-256 hex digest of the ONNX weights.
    pub sha256_hex: String,
}

/// Routing result produced by [`AsrEngineRouter::select_engine`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AsrRouteDecision {
    /// Selected ASR engine kind.
    pub engine: AsrEngineKind,
    /// Registered model identifier chosen for execution.
    pub model_id: String,
    /// Estimated peak sequential RAM footprint in MiB.
    pub estimated_ram_mib: u32,
    /// Resolved script output mode.
    pub script_mode: ScriptOutputMode,
    /// Deterministic explanation of why this engine was selected.
    pub reason: String,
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

/// Validates that an ASR `model_id` and `license_spdx` pass the fail-closed Zero-GPL
/// and commercial-safe license firewall.
pub fn validate_asr_license_and_model_id(
    model_id: &str,
    license_spdx: &str,
) -> OfflineAiResult<()> {
    let id_trimmed = model_id.trim();
    if id_trimmed.is_empty() {
        return Err(OfflineAiError::InvalidArgument("ASR model_id must not be empty".to_string()));
    }
    let id_lower = id_trimmed.to_ascii_lowercase();
    for banned in BANNED_ASR_MODEL_PATTERNS {
        if id_lower.contains(banned) {
            return Err(OfflineAiError::DisallowedLicense {
                model_id: id_trimmed.to_string(),
                license: format!("banned ASR model pattern `{banned}`"),
            });
        }
    }
    if id_lower.split(|c: char| !c.is_ascii_alphanumeric()).any(|p| p == "mms") {
        return Err(OfflineAiError::DisallowedLicense {
            model_id: id_trimmed.to_string(),
            license: "banned Meta MMS non-commercial model".to_string(),
        });
    }

    let lic = license_spdx.trim();
    let u = lic.to_ascii_uppercase();
    let blocked = u.contains("MOONSHINE COMMUNITY")
        || u.contains("CC-BY-NC")
        || u.contains("GPL")
        || u.contains("LGPL")
        || u.contains("AGPL")
        || u.contains("FUNASR")
        || u.contains("MODEL_LICENSE");
    if blocked || !ASR_ALLOWED_SPDX_LICENSES.contains(&lic) {
        return Err(OfflineAiError::DisallowedLicense {
            model_id: id_trimmed.to_string(),
            license: lic.to_string(),
        });
    }
    Ok(())
}

fn validate_sha256_hex(model_id: &str, digest: &str) -> OfflineAiResult<()> {
    if digest.len() != 64 || !digest.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(OfflineAiError::InvalidArgument(format!("invalid sha256_hex for ASR model `{model_id}`")));
    }
    Ok(())
}

/// Multi-engine streaming ASR router with fail-closed license firewall, SHA-256 verification,
/// and sequential RAM budget enforcement.
#[derive(Debug, Clone)]
pub struct AsrEngineRouter {
    max_ram_cap_mib: u32,
    models: BTreeMap<String, AsrModelDescriptor>,
    active_model_id: Option<String>,
}

impl AsrEngineRouter {
    /// Creates an empty ASR router with the given maximum sequential RAM cap in MiB.
    pub fn new(max_ram_cap_mib: u32) -> OfflineAiResult<Self> {
        if max_ram_cap_mib == 0 {
            return Err(OfflineAiError::InvalidArgument("max_ram_cap_mib must be greater than zero".to_string()));
        }
        Ok(Self { max_ram_cap_mib, models: BTreeMap::new(), active_model_id: None })
    }

    /// Creates a router pre-populated with all verified Milestone 16.1 commercial-safe models
    /// that fit within `max_ram_cap_mib`.
    pub fn with_default_models(max_ram_cap_mib: u32) -> OfflineAiResult<Self> {
        let mut router = Self::new(max_ram_cap_mib)?;
        let defaults = [
            ("moonshine-v2-streaming-int8", AsrEngineKind::MoonshineV2Streaming, "MIT", 64, true, false, b"capstudio-m16-moonshine-v2-streaming-int8-v1".as_slice()),
            ("indic-conformer-600m-multi-int8", AsrEngineKind::IndicConformer600MMulti, "MIT", 320, false, true, b"capstudio-m16-indic-conformer-600m-multi-int8-v1".as_slice()),
            ("sravaani-1.0-tdt-int8", AsrEngineKind::SraVaani1, "MIT", 380, true, true, b"capstudio-m16-sravaani-1.0-tdt-int8-v1".as_slice()),
            ("parakeet-tdt-0.6b-v3-int8", AsrEngineKind::ParakeetTdtV3, "CC-BY-4.0", 320, false, false, b"capstudio-m16-parakeet-tdt-0.6b-v3-int8-v1".as_slice()),
            ("whisper-large-v3-turbo-int4", AsrEngineKind::WhisperLargeV3TurboInt4, "MIT", 450, false, true, b"capstudio-m16-whisper-large-v3-turbo-int4-v1".as_slice()),
        ];
        for (id, engine, lic, ram, stream, deva, seed) in defaults {
            if ram <= max_ram_cap_mib {
                router.register_model(AsrModelDescriptor {
                    model_id: id.to_string(),
                    engine,
                    license_spdx: lic.to_string(),
                    estimated_ram_mib: ram,
                    supports_streaming: stream,
                    supports_devanagari: deva,
                    sha256_hex: sha256_hex(seed),
                })?;
            }
        }
        Ok(router)
    }

    /// Registers an ASR model after enforcing license firewall, SHA-256 syntax, and RAM ceiling.
    pub fn register_model(&mut self, desc: AsrModelDescriptor) -> OfflineAiResult<()> {
        validate_asr_license_and_model_id(&desc.model_id, &desc.license_spdx)?;
        validate_sha256_hex(&desc.model_id, &desc.sha256_hex)?;
        if desc.estimated_ram_mib == 0 {
            return Err(OfflineAiError::InvalidArgument(format!("estimated_ram_mib must be > 0 for `{}`", desc.model_id)));
        }
        if desc.estimated_ram_mib > self.max_ram_cap_mib {
            return Err(OfflineAiError::MemoryBudgetExceeded {
                model_id: desc.model_id,
                required_mb: desc.estimated_ram_mib,
                limit_mb: self.max_ram_cap_mib,
            });
        }
        self.models.insert(desc.model_id.clone(), desc);
        Ok(())
    }

    /// Verifies raw ONNX weight bytes against the registered SHA-256 digest (fail-closed).
    pub fn verify_model_weights(&self, model_id: &str, weight_bytes: &[u8]) -> OfflineAiResult<()> {
        let desc = self.models.get(model_id).ok_or_else(|| OfflineAiError::ModelNotRegistered(model_id.to_string()))?;
        let actual = sha256_hex(weight_bytes);
        if !actual.eq_ignore_ascii_case(&desc.sha256_hex) {
            return Err(OfflineAiError::IntegrityMismatch {
                model_id: model_id.to_string(),
                expected: desc.sha256_hex.clone(),
                actual,
            });
        }
        Ok(())
    }

    /// Activates a registered model sequentially (evicting any prior model) after SHA-256 check.
    pub fn activate_sequential(&mut self, model_id: &str, weight_bytes: &[u8]) -> OfflineAiResult<&AsrModelDescriptor> {
        self.verify_model_weights(model_id, weight_bytes)?;
        self.active_model_id = Some(model_id.to_string());
        self.models.get(model_id).ok_or_else(|| OfflineAiError::ModelNotRegistered(model_id.to_string()))
    }

    /// Returns the currently active model ID, if any.
    #[must_use]
    pub fn active_model_id(&self) -> Option<&str> {
        self.active_model_id.as_deref()
    }

    /// Returns the number of registered ASR models.
    #[must_use]
    pub fn len(&self) -> usize {
        self.models.len()
    }

    /// Returns `true` if no ASR models are registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.models.is_empty()
    }

    /// Selects the optimal registered ASR engine given language tag, sequential RAM budget,
    /// streaming latency requirement, and desired output script mode.
    pub fn select_engine(
        &self,
        language_tag: &str,
        ram_budget_mib: u32,
        streaming_required: bool,
        script_mode: ScriptOutputMode,
    ) -> OfflineAiResult<AsrRouteDecision> {
        let tag_norm = language_tag.trim().to_ascii_lowercase();
        if tag_norm.is_empty() {
            return Err(OfflineAiError::InvalidArgument("language_tag must not be empty".to_string()));
        }
        if ram_budget_mib == 0 {
            return Err(OfflineAiError::InvalidArgument("ram_budget_mib must be greater than zero".to_string()));
        }
        if self.models.is_empty() {
            return Err(OfflineAiError::ModelNotRegistered("no ASR models registered in router".to_string()));
        }

        let budget = ram_budget_mib.min(self.max_ram_cap_mib);
        let primary = tag_norm.split(['-', '_']).next().unwrap_or(tag_norm.as_str());

        let preference: &[AsrEngineKind] = if budget <= MOBILE_ASR_RAM_CAP_MIB {
            &[AsrEngineKind::MoonshineV2Streaming, AsrEngineKind::WhisperLargeV3TurboInt4]
        } else if is_indic_regional_dialect(&tag_norm, primary) {
            &[AsrEngineKind::SraVaani1, AsrEngineKind::IndicConformer600MMulti, AsrEngineKind::WhisperLargeV3TurboInt4]
        } else if is_indic_or_hinglish(&tag_norm, primary, script_mode) {
            if streaming_required {
                &[AsrEngineKind::SraVaani1, AsrEngineKind::IndicConformer600MMulti, AsrEngineKind::WhisperLargeV3TurboInt4]
            } else {
                &[AsrEngineKind::IndicConformer600MMulti, AsrEngineKind::SraVaani1, AsrEngineKind::WhisperLargeV3TurboInt4]
            }
        } else if primary == "en" && streaming_required {
            &[AsrEngineKind::MoonshineV2Streaming, AsrEngineKind::ParakeetTdtV3, AsrEngineKind::WhisperLargeV3TurboInt4]
        } else if is_european_parakeet_language(primary) {
            &[AsrEngineKind::ParakeetTdtV3, AsrEngineKind::WhisperLargeV3TurboInt4, AsrEngineKind::MoonshineV2Streaming]
        } else {
            &[AsrEngineKind::WhisperLargeV3TurboInt4]
        };

        for &candidate in preference {
            if let Some(desc) = self.models.values().find(|m| m.engine == candidate && m.estimated_ram_mib <= budget) {
                return Ok(AsrRouteDecision {
                    engine: desc.engine,
                    model_id: desc.model_id.clone(),
                    estimated_ram_mib: desc.estimated_ram_mib,
                    script_mode,
                    reason: format!("routed `{tag_norm}` (budget={budget} MiB, streaming={streaming_required}) to `{}`", desc.model_id),
                });
            }
        }

        let min_req = self.models.values()
            .filter(|m| preference.contains(&m.engine))
            .map(|m| m.estimated_ram_mib)
            .min()
            .unwrap_or_else(|| self.models.values().map(|m| m.estimated_ram_mib).min().unwrap_or(budget.saturating_add(1)));

        Err(OfflineAiError::MemoryBudgetExceeded {
            model_id: format!("asr-route:{tag_norm}"),
            required_mb: min_req,
            limit_mb: budget,
        })
    }
}

fn is_indic_regional_dialect(tag_norm: &str, primary: &str) -> bool {
    matches!(primary, "bho" | "awa" | "raj" | "mag" | "hne" | "tcy" | "kfa" | "bfy" | "mwr") || tag_norm == "hi-bho"
}

fn is_indic_or_hinglish(tag_norm: &str, primary: &str, script_mode: ScriptOutputMode) -> bool {
    matches!(tag_norm, "hinglish" | "hi-latn" | "hi-en" | "en-hi" | "hi-in")
        || matches!(primary, "hi" | "bn" | "ta" | "te" | "mr" | "gu" | "kn" | "ml" | "pa" | "or" | "as" | "ur" | "ne" | "sa" | "sd" | "ks" | "kok" | "mai" | "mni" | "doi" | "brx" | "sat")
        || matches!(script_mode, ScriptOutputMode::Devanagari | ScriptOutputMode::RomanHinglish)
}

fn is_european_parakeet_language(primary: &str) -> bool {
    matches!(primary, "en" | "de" | "fr" | "es" | "it" | "pt" | "nl" | "pl" | "cs" | "sk" | "ro" | "hu" | "bg" | "hr" | "sl" | "da" | "sv" | "fi" | "et" | "lv" | "lt" | "el" | "mt" | "uk" | "ru")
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
        return Err(OfflineAiError::InvalidArgument("code-switching token slice must not be empty".to_string()));
    }

    let mut out = Vec::with_capacity(tokens.len());
    let mut prev_end_ms: Option<u64> = None;

    for (idx, tok) in tokens.iter().enumerate() {
        let trimmed = tok.text.trim();
        if trimmed.is_empty() {
            return Err(OfflineAiError::InvalidArgument(format!("token at index {idx} has empty text")));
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
            (ScriptOutputMode::RomanHinglish, TokenScriptTag::Devanagari) => {
                (transliterate_devanagari_to_roman(trimmed), TokenScriptTag::RomanHinglish)
            }
            (ScriptOutputMode::Latin, TokenScriptTag::Devanagari) => {
                (transliterate_devanagari_to_roman(trimmed), TokenScriptTag::LatinEnglish)
            }
            (ScriptOutputMode::RomanHinglish | ScriptOutputMode::Latin, TokenScriptTag::Mixed) => {
                (transliterate_devanagari_to_roman(trimmed), TokenScriptTag::RomanHinglish)
            }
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
            let core: String = token.chars().filter(|c| c.is_ascii_alphabetic()).map(|c| c.to_ascii_lowercase()).collect();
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
