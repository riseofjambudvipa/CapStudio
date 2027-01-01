// SPDX-License-Identifier: Apache-2.0

//! Milestone 12.4: Pure-Rust permissive English + Roman Hinglish G2P engine,
//! `<150 MiB` sequential ONNX TTS model registry (`Kokoro-82M-v1.0-ONNX` and
//! `KittenTTS-Nano-0.8-int8`), and IPA-to-Preston-Blair 60fps viseme timeline generator.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::{OfflineAiError, OfflineAiResult};
use crate::onnx_manager::{
    ActiveOnnxSession, ExecutionProvider, OfflineTaskKind, OnnxModelDescriptor, OnnxSessionManager,
    QuantizationKind,
};
use crate::stt_diarization::SpdxModelLicenseFirewall;

/// Strict sequential ONNX TTS peak RAM cap in MiB (`< 150 MiB`).
pub const TTS_SEQUENTIAL_RAM_CAP_MIB: f32 = 150.0;
/// Integer MiB ceiling matching `TTS_SEQUENTIAL_RAM_CAP_MIB`.
pub const TTS_SEQUENTIAL_RAM_CAP_MB: u32 = 150;
/// Target viseme lip-sync frame rate in frames per second.
pub const VISEME_FPS: u32 = 60;
/// Explicitly prohibited GPL/LGPL/non-permissive G2P and TTS engines.
pub const BANNED_TTS_G2P_BACKENDS: [&str; 3] = ["espeak-ng", "piper-tts", "loqui"];

/// Validates that a G2P or TTS backend/model identifier is not a banned GPL/LGPL engine.
pub fn validate_g2p_backend_id(backend_id: &str) -> OfflineAiResult<()> {
    let trimmed = backend_id.trim();
    if trimmed.is_empty() {
        return Err(OfflineAiError::InvalidArgument("G2P/TTS backend id must not be empty".into()));
    }
    if !trimmed.is_ascii() { return Err(OfflineAiError::DisallowedLicense { model_id: trimmed.to_string(), license: "non-ASCII homoglyph rejected".into() }); }
    let norm: String = trimmed.to_ascii_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    for banned in BANNED_TTS_G2P_BACKENDS {
        let stem = banned.split('-').next().unwrap_or(banned);
        let bnorm: String = banned.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
        if norm.contains(&bnorm) || norm.contains(stem) {
            return Err(OfflineAiError::DisallowedLicense {
                model_id: trimmed.to_string(),
                license: format!("banned backend `{banned}` (Zero-GPL/LGPL policy)"),
            });
        }
    }
    Ok(())
}

/// Target language mode for `PermissiveG2pEngine`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum G2pLanguage {
    /// Standard English lexicon + letter-to-sound rules.
    English,
    /// Romanized Hindi/Hinglish lexicon + aspirated digraph rules.
    RomanHinglish,
    /// Combined English + Roman Hinglish code-switched resolution.
    Auto,
}

/// Phonemized word output containing its IPA phoneme sequence and lookup provenance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhonemeToken {
    /// Normalized lowercase word token.
    pub word: String,
    /// Ordered IPA phoneme symbols for the word.
    pub ipa: Vec<String>,
    /// `true` when resolved from the embedded lexicon; `false` when synthesized via OOV LTS rules.
    pub from_lexicon: bool,
}

/// Pure-Rust permissive English + Roman Hinglish G2P engine (Zero GPL/LGPL dependencies).
#[derive(Debug, Clone)]
pub struct PermissiveG2pEngine {
    lexicon: BTreeMap<&'static str, &'static [&'static str]>,
}

impl Default for PermissiveG2pEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl PermissiveG2pEngine {
    /// Creates a new `PermissiveG2pEngine` loaded with embedded core CMUdict and Roman Hinglish entries.
    #[must_use]
    pub fn new() -> Self {
        Self { lexicon: CORE_LEXICON.iter().copied().collect() }
    }

    /// Creates a `PermissiveG2pEngine` after validating that `backend_id` is not a banned GPL/LGPL engine.
    pub fn with_backend(backend_id: &str) -> OfflineAiResult<Self> {
        validate_g2p_backend_id(backend_id)?;
        Ok(Self::new())
    }

    /// Returns the number of embedded lexicon entries.
    #[must_use]
    pub fn lexicon_size(&self) -> usize {
        self.lexicon.len()
    }

    /// Converts a single word into an IPA `PhonemeToken` using the embedded lexicon or OOV LTS rules.
    pub fn phonemize_word(&self, word: &str, lang: G2pLanguage) -> OfflineAiResult<PhonemeToken> {
        let normalized: String = word
            .chars()
            .filter(char::is_ascii_alphabetic)
            .map(|c| c.to_ascii_lowercase())
            .collect();
        if normalized.is_empty() {
            return Err(OfflineAiError::InvalidArgument(format!("word `{word}` has no letters")));
        }
        if let Some(entry) = self.lexicon.get(normalized.as_str()) {
            return Ok(PhonemeToken {
                word: normalized,
                ipa: entry.iter().map(|s| (*s).to_string()).collect(),
                from_lexicon: true,
            });
        }
        Ok(PhonemeToken { ipa: apply_oov_lts_rules(&normalized, lang), word: normalized, from_lexicon: false })
    }

    /// Converts a full English, Roman Hinglish, or code-switched utterance into `PhonemeToken`s.
    pub fn phonemize_text(&self, text: &str, lang: G2pLanguage) -> OfflineAiResult<Vec<PhonemeToken>> {
        if text.trim().is_empty() {
            return Err(OfflineAiError::InvalidArgument("input text must not be empty".into()));
        }
        let tokens: Vec<PhonemeToken> = text
            .split(|c: char| !c.is_ascii_alphabetic())
            .filter(|raw| !raw.is_empty())
            .map(|raw| self.phonemize_word(raw, lang))
            .collect::<OfflineAiResult<_>>()?;
        if tokens.is_empty() {
            return Err(OfflineAiError::InvalidArgument("input text contains no alphabetic words".into()));
        }
        Ok(tokens)
    }

    /// Flattens an utterance into a continuous IPA phoneme stream with `"sil"` word pauses.
    pub fn to_ipa_sequence(&self, text: &str, lang: G2pLanguage) -> OfflineAiResult<Vec<String>> {
        let tokens = self.phonemize_text(text, lang)?;
        let mut seq = Vec::new();
        for (idx, tok) in tokens.iter().enumerate() {
            if idx > 0 { seq.push("sil".to_string()); }
            seq.extend(tok.ipa.iter().cloned());
        }
        Ok(seq)
    }
}

fn apply_oov_lts_rules(word: &str, lang: G2pLanguage) -> Vec<String> {
    let b = word.as_bytes();
    let len = b.len();
    let mut out = Vec::with_capacity(len);
    let mut i = 0;
    let hinglish = matches!(lang, G2pLanguage::RomanHinglish | G2pLanguage::Auto);

    while i < len {
        let rem = &word[i..];
        if rem.starts_with("tion") {
            out.extend(["ʃ", "ə", "n"].into_iter().map(String::from)); i += 4; continue;
        }
        if rem.starts_with("tch") || rem.starts_with("igh") {
            out.push(if rem.starts_with("tch") { "tʃ" } else { "aɪ" }.into()); i += 3; continue;
        }
        if i + 1 < len {
            let pair = &word[i..i + 2];
            if pair == "qu" { out.extend(["k", "w"].into_iter().map(String::from)); i += 2; continue; }
            let mapped = match pair {
                "ch" => Some("tʃ"), "sh" => Some("ʃ"), "ph" => Some("f"),
                "wh" => Some("w"), "ng" => Some("ŋ"), "ck" => Some("k"),
                "th" if lang == G2pLanguage::RomanHinglish => Some("t̪ʰ"),
                "th" => Some("θ"),
                "bh" if hinglish => Some("bʰ"), "dh" if hinglish => Some("d̪ʰ"),
                "gh" if hinglish => Some("ɡʰ"), "jh" if hinglish => Some("dʒʰ"),
                "kh" if hinglish => Some("kʰ"), "aa" if hinglish => Some("ɑː"),
                "ii" if hinglish => Some("iː"), "uu" if hinglish => Some("uː"),
                "ee" | "ea" => Some("iː"), "oo" => Some("uː"),
                "ou" | "ow" => Some("aʊ"), "ai" | "ay" => Some("eɪ"),
                "oi" | "oy" => Some("ɔɪ"), "au" | "aw" => Some("ɔː"),
                _ => None,
            };
            if let Some(sym) = mapped { out.push(sym.to_string()); i += 2; continue; }
        }
        if b[i] == b'e' && i + 1 == len && len > 3 && lang == G2pLanguage::English {
            break;
        }
        if b[i] == b'x' { out.extend(["k", "s"].into_iter().map(String::from)); i += 1; continue; }
        let single = match b[i] {
            b'a' if hinglish => "ɑ", b'a' => "æ", b'b' => "b",
            b'c' if i + 1 < len && matches!(b[i + 1], b'e' | b'i' | b'y') => "s",
            b'c' | b'k' | b'q' => "k", b'd' => "d", b'e' => "ɛ", b'f' => "f",
            b'g' => "ɡ", b'h' => "h", b'i' => "ɪ", b'j' => "dʒ", b'l' => "l",
            b'm' => "m", b'n' => "n", b'o' => "ɒ", b'p' => "p", b'r' => "ɹ",
            b's' => "s", b't' => "t", b'u' => "ʌ", b'v' => "v", b'w' => "w",
            b'y' => "j", b'z' => "z", _ => "",
        };
        if !single.is_empty() { out.push(single.to_string()); }
        i += 1;
    }
    out
}

/// Verified Apache-2.0 `<150 MiB` ONNX TTS models supported by CapStudio Milestone 12.4.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TtsOnnxModel {
    /// `Kokoro-82M-v1.0-ONNX` (`q8`, `88.6 MiB`, `Apache-2.0`).
    Kokoro82mV1OnnxQ8,
    /// `KittenTTS-Nano-0.8-int8` (`25.0 MiB`, `Apache-2.0`).
    KittenTtsNano08Int8,
}

impl TtsOnnxModel {
    /// Returns all verified Milestone 12.4 ONNX TTS models.
    #[must_use] pub const fn all() -> [Self; 2] { [Self::Kokoro82mV1OnnxQ8, Self::KittenTtsNano08Int8] }
    /// Returns the canonical model identifier.
    #[must_use] pub const fn model_id(self) -> &'static str {
        match self { Self::Kokoro82mV1OnnxQ8 => "Kokoro-82M-v1.0-ONNX", Self::KittenTtsNano08Int8 => "KittenTTS-Nano-0.8-int8" }
    }
    /// Returns the quantization label (`"q8"` or `"int8"`).
    #[must_use] pub const fn quantization_label(self) -> &'static str {
        match self { Self::Kokoro82mV1OnnxQ8 => "q8", Self::KittenTtsNano08Int8 => "int8" }
    }
    /// Returns the verified SPDX license identifier (`"Apache-2.0"`).
    #[must_use] pub const fn license_spdx(self) -> &'static str { "Apache-2.0" }
    /// Returns the exact quantized model footprint in MiB (`< 150.0 MiB`).
    #[must_use] pub const fn footprint_mib(self) -> f32 {
        match self { Self::Kokoro82mV1OnnxQ8 => 88.6, Self::KittenTtsNano08Int8 => 25.0 }
    }
    /// Builds an `OnnxModelDescriptor` for `OnnxSessionManager`.
    #[must_use]
    pub fn descriptor(self, sha256_hex: String) -> OnnxModelDescriptor {
        OnnxModelDescriptor {
            model_id: self.model_id().to_string(),
            task: OfflineTaskKind::Tts,
            quantization: QuantizationKind::Int8,
            license_spdx: self.license_spdx().to_string(),
            estimated_ram_mb: self.footprint_mib().ceil() as u32,
            sha256_hex,
            preferred_providers: vec![
                ExecutionProvider::CoreMl,
                ExecutionProvider::Nnapi,
                ExecutionProvider::DirectMl,
                ExecutionProvider::Cpu,
            ],
        }
    }
}

/// Sequential ONNX TTS model registry enforcing `<150 MiB` RAM, Zero-GPL/LGPL, and SHA-256 verification.
#[derive(Debug)]
pub struct TtsOnnxRegistry {
    manager: OnnxSessionManager,
    footprints_mib: BTreeMap<String, f32>,
    active_model_id: Option<String>,
}

impl TtsOnnxRegistry {
    /// Creates a new sequential TTS registry with the strict `<150 MiB` RAM cap.
    pub fn new() -> OfflineAiResult<Self> {
        Ok(Self {
            manager: OnnxSessionManager::new(TTS_SEQUENTIAL_RAM_CAP_MB)?,
            footprints_mib: BTreeMap::new(),
            active_model_id: None,
        })
    }

    /// Registers both `Kokoro-82M-v1.0-ONNX` (`88.6 MiB`) and `KittenTTS-Nano-0.8-int8` (`25.0 MiB`).
    pub fn register_default_models(&mut self, kokoro_sha256: String, kitten_sha256: String) -> OfflineAiResult<()> {
        let kokoro = TtsOnnxModel::Kokoro82mV1OnnxQ8;
        self.register_custom_tts_model(kokoro.descriptor(kokoro_sha256), kokoro.footprint_mib())?;
        let kitten = TtsOnnxModel::KittenTtsNano08Int8;
        self.register_custom_tts_model(kitten.descriptor(kitten_sha256), kitten.footprint_mib())
    }

    /// Validates license, banned backend names, and `<150 MiB` cap before registering a TTS model.
    pub fn register_custom_tts_model(&mut self, desc: OnnxModelDescriptor, exact_footprint_mib: f32) -> OfflineAiResult<()> {
        validate_g2p_backend_id(&desc.model_id)?;
        SpdxModelLicenseFirewall::validate(&desc.model_id, &desc.license_spdx)?;
        if !exact_footprint_mib.is_finite() || exact_footprint_mib <= 0.0 {
            return Err(OfflineAiError::InvalidArgument("exact_footprint_mib must be positive".into()));
        }
        if exact_footprint_mib >= TTS_SEQUENTIAL_RAM_CAP_MIB || desc.estimated_ram_mb >= TTS_SEQUENTIAL_RAM_CAP_MB {
            return Err(OfflineAiError::MemoryBudgetExceeded {
                model_id: desc.model_id,
                required_mb: desc.estimated_ram_mb.max(exact_footprint_mib.ceil() as u32),
                limit_mb: TTS_SEQUENTIAL_RAM_CAP_MB,
            });
        }
        let id = desc.model_id.clone();
        self.manager.register_model(desc)?;
        self.footprints_mib.insert(id, exact_footprint_mib);
        Ok(())
    }

    /// Verifies raw ONNX model bytes against the registered SHA-256 digest.
    pub fn verify_weights(&self, model_id: &str, bytes: &[u8]) -> OfflineAiResult<()> {
        self.manager.verify_model_weights(model_id, bytes)
    }

    /// Loads `model_id` sequentially, unloading any previously active TTS model first.
    pub fn activate_sequential(&mut self, model_id: &str, available_providers: &[ExecutionProvider]) -> OfflineAiResult<ActiveOnnxSession> {
        if let Some(prev) = self.active_model_id.take() && prev != model_id {
            self.manager.unload_session(&prev);
        }
        let session = self.manager.acquire_session(model_id, available_providers)?;
        self.active_model_id = Some(model_id.to_string());
        Ok(session)
    }

    /// Returns `true` if `model_id` is registered.
    #[must_use] pub fn is_registered(&self, model_id: &str) -> bool { self.manager.is_registered(model_id) }
    /// Returns the exact registered footprint in MiB for `model_id`.
    #[must_use] pub fn footprint_mib(&self, model_id: &str) -> Option<f32> { self.footprints_mib.get(model_id).copied() }
    /// Returns currently active RAM reserved in MiB.
    #[must_use] pub fn active_ram_mb(&self) -> u32 { self.manager.active_ram_mb() }
    /// Returns the number of active loaded TTS sessions (at most `1` sequentially).
    #[must_use] pub fn active_session_count(&self) -> usize { self.manager.active_session_count() }
}

/// Preston-Blair 10-shape viseme set for 60fps lip-sync animation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VisemeId {
    /// Closed/neutral mouth at rest or silence.
    Rest,
    /// Bilabial closure (`m`, `b`, `p`).
    Mbp,
    /// Labiodental contact (`f`, `v`).
    Fv,
    /// Dental tongue-between-teeth (`θ`, `ð`, dental stops).
    Th,
    /// Alveolar tongue-tip lift (`l`, `n`, `t`, `d`, `r`).
    L,
    /// Rounded labial glide (`w`, `ʍ`).
    Wq,
    /// Spread front vowels and sibilants/velars (`i`, `e`, `ɛ`, `s`, `ʃ`, `k`).
    E,
    /// Open wide jaw vowels (`ɑ`, `æ`, `ʌ`, `ə`, `aɪ`).
    A,
    /// Rounded mid-back vowels (`o`, `ɔ`, `ɒ`).
    O,
    /// Tightly rounded high-back vowels (`u`, `ʊ`).
    U,
}

/// Single 60fps viseme keyframe on a lip-sync timeline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VisemeFrame {
    /// Zero-based 60fps frame index.
    pub frame_index: u64,
    /// Frame timestamp in milliseconds (`frame_index * 1000.0 / 60.0`).
    pub timestamp_ms: f64,
    /// Active Preston-Blair viseme shape.
    pub viseme: VisemeId,
    /// Normalized articulation blend weight in `[0.0, 1.0]`.
    pub weight: f32,
}

/// Maps a single IPA phoneme symbol to its Preston-Blair `VisemeId`.
#[must_use]
pub fn ipa_to_viseme(ipa: &str) -> VisemeId {
    match ipa.trim() {
        "" | "sil" | "." | "," | "|" => VisemeId::Rest,
        "m" | "b" | "p" | "bʰ" | "pʰ" => VisemeId::Mbp,
        "f" | "v" => VisemeId::Fv,
        "θ" | "ð" | "t̪" | "d̪" | "t̪ʰ" | "d̪ʰ" => VisemeId::Th,
        "l" | "n" | "t" | "d" | "ɹ" | "r" | "ɾ" => VisemeId::L,
        "w" | "ʍ" => VisemeId::Wq,
        "u" | "uː" | "ʊ" => VisemeId::U,
        "o" | "oː" | "ɔ" | "ɔː" | "ɒ" | "oʊ" | "ɔɪ" => VisemeId::O,
        "a" | "ɑ" | "ɑː" | "æ" | "ʌ" | "ə" | "aɪ" | "aʊ" => VisemeId::A,
        _ => VisemeId::E,
    }
}

/// Generates a deterministic 60fps Preston-Blair viseme timeline from an IPA phoneme sequence.
pub fn generate_viseme_track_60fps(ipa_phonemes: &[String], total_duration_ms: u64) -> OfflineAiResult<Vec<VisemeFrame>> {
    const MAX_VISEME_DURATION_MS: u64 = 600_000;
    if ipa_phonemes.is_empty() || total_duration_ms == 0 || total_duration_ms > MAX_VISEME_DURATION_MS {
        return Err(OfflineAiError::InvalidArgument("ipa_phonemes must be non-empty and total_duration_ms in 1..=600000".into()));
    }
    let mapped: Vec<VisemeId> = ipa_phonemes.iter().map(|p| ipa_to_viseme(p)).collect();
    let rel_w = |v: VisemeId| match v {
        VisemeId::Rest => 0.55_f64,
        VisemeId::A | VisemeId::E | VisemeId::O | VisemeId::U => 1.35,
        _ => 0.85,
    };
    let total_rel: f64 = mapped.iter().map(|&v| rel_w(v)).sum();
    let duration_f = total_duration_ms as f64;
    let mut ends = Vec::with_capacity(mapped.len());
    let mut acc = 0.0;
    for &v in &mapped {
        acc += (rel_w(v) / total_rel) * duration_f;
        ends.push(acc);
    }
    if let Some(last) = ends.last_mut() { *last = duration_f; }

    let step_ms = 1_000.0 / f64::from(VISEME_FPS);
    let count = ((duration_f * f64::from(VISEME_FPS)) / 1_000.0).ceil().max(1.0) as u64;
    let cap = usize::try_from(count).map_err(|_| OfflineAiError::InvalidArgument("viseme frame count overflow".into()))?;
    let mut frames = Vec::new();
    frames.try_reserve_exact(cap).map_err(|_| OfflineAiError::InvalidArgument("viseme frame allocation failed".into()))?;
    let mut seg = 0usize;
    for frame_index in 0..count {
        let timestamp_ms = (frame_index as f64) * step_ms;
        if timestamp_ms > duration_f { break; }
        while seg + 1 < ends.len() && timestamp_ms >= ends[seg] { seg += 1; }
        let seg_start = if seg == 0 { 0.0 } else { ends[seg - 1] };
        let viseme = mapped[seg];
        let weight = if viseme == VisemeId::Rest {
            0.0
        } else {
            let local_t = ((timestamp_ms - seg_start) / (ends[seg] - seg_start).max(1e-6)).clamp(0.0, 1.0);
            (0.35 + 0.65 * (std::f64::consts::PI * local_t).sin()) as f32
        };
        frames.push(VisemeFrame { frame_index, timestamp_ms, viseme, weight: weight.clamp(0.0, 1.0) });
    }
    Ok(frames)
}

/// Convenience helper converting text through `PermissiveG2pEngine` directly into a 60fps viseme track.
pub fn text_to_viseme_track_60fps(
    engine: &PermissiveG2pEngine,
    text: &str,
    lang: G2pLanguage,
    total_duration_ms: u64,
) -> OfflineAiResult<Vec<VisemeFrame>> {
    generate_viseme_track_60fps(&engine.to_ipa_sequence(text, lang)?, total_duration_ms)
}

const CORE_LEXICON: &[(&str, &[&str])] = &[
    ("hello", &["h", "ə", "l", "oʊ"]), ("world", &["w", "ɜ", "ɹ", "l", "d"]), ("video", &["v", "ɪ", "d", "iː", "oʊ"]),
    ("audio", &["ɔː", "d", "iː", "oʊ"]), ("voice", &["v", "ɔɪ", "s"]), ("studio", &["s", "t", "uː", "d", "iː", "oʊ"]),
    ("music", &["m", "j", "uː", "z", "ɪ", "k"]), ("rust", &["ɹ", "ʌ", "s", "t"]), ("fast", &["f", "æ", "s", "t"]),
    ("the", &["ð", "ə"]), ("this", &["ð", "ɪ", "s"]), ("that", &["ð", "æ", "t"]),
    ("think", &["θ", "ɪ", "ŋ", "k"]), ("thank", &["θ", "æ", "ŋ", "k"]), ("with", &["w", "ɪ", "ð"]),
    ("from", &["f", "ɹ", "ʌ", "m"]), ("welcome", &["w", "ɛ", "l", "k", "ə", "m"]), ("please", &["p", "l", "iː", "z"]),
    ("people", &["p", "iː", "p", "ə", "l"]), ("water", &["w", "ɔː", "t", "ə", "ɹ"]), ("phone", &["f", "oʊ", "n"]),
    ("photo", &["f", "oʊ", "t", "oʊ"]), ("create", &["k", "ɹ", "iː", "eɪ", "t"]), ("caption", &["k", "æ", "p", "ʃ", "ə", "n"]),
    ("offline", &["ɔː", "f", "l", "aɪ", "n"]), ("namaste", &["n", "ə", "m", "ə", "s", "t̪", "eː"]), ("dosto", &["d̪", "oː", "s", "t̪", "oː"]),
    ("aaj", &["ɑː", "dʒ"]), ("kya", &["k", "j", "ɑː"]), ("haal", &["h", "ɑː", "l"]),
    ("hai", &["h", "ɛ"]), ("hain", &["h", "ɛ", "n"]), ("bhai", &["bʰ", "ɑː", "iː"]),
    ("yaar", &["j", "ɑː", "ɹ"]), ("shukriya", &["ʃ", "u", "k", "ɹ", "ɪ", "j", "ɑː"]), ("accha", &["ə", "tʃ", "ɑː"]),
    ("bohot", &["b", "ɔ", "h", "ɔ", "t̪"]), ("badiya", &["b", "ə", "d", "ɪ", "j", "ɑː"]), ("chalo", &["tʃ", "ə", "l", "oː"]),
    ("shuru", &["ʃ", "u", "ɹ", "uː"]), ("karte", &["k", "ə", "ɹ", "t̪", "eː"]), ("dekho", &["d̪", "eː", "kʰ", "oː"]),
    ("suno", &["s", "u", "n", "oː"]), ("duniya", &["d̪", "u", "n", "ɪ", "j", "ɑː"]), ("nahi", &["n", "ə", "h", "iː"]),
    ("haan", &["h", "ɑː", "n"]), ("mera", &["m", "eː", "ɹ", "ɑː"]), ("hum", &["h", "ʌ", "m"]),
];
