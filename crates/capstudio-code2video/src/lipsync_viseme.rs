// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust deterministic lip-sync viseme timeline builder and stateless
//! Cohen-Massaro asymmetric dominance evaluator for 2D/3D character animation.

use serde::{Deserialize, Serialize};

use crate::error::{Code2VideoError, Code2VideoResult};

/// Default Cohen-Massaro dominance falloff exponent.
pub const DEFAULT_COHEN_MASSARO_EXPONENT: f32 = 1.5;

/// Total number of Oculus/MPEG-4 viseme channels.
pub const VISEME_COUNT: usize = 15;

/// Oculus/MPEG-4 standard 15-viseme set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VisemeId {
    /// Silence / rest pose.
    Sil = 0,
    /// Bilabial closure (`P`, `B`, `M`).
    Pp = 1,
    /// Labiodental (`F`, `V`).
    Ff = 2,
    /// Dental fricative (`TH`, `DH`).
    Th = 3,
    /// Alveolar stop (`T`, `D`).
    Dd = 4,
    /// Velar stop/nasal (`K`, `G`, `NG`).
    Kk = 5,
    /// Postalveolar affricate/fricative (`CH`, `JH`, `SH`, `ZH`).
    Ch = 6,
    /// Alveolar sibilant (`S`, `Z`).
    Ss = 7,
    /// Alveolar nasal/lateral (`N`, `L`).
    Nn = 8,
    /// Rhotic (`R`, `ER`).
    Rr = 9,
    /// Open vowel (`AA`, `AE`, `AH`, `AY`, `AW`).
    Aa = 10,
    /// Mid-front vowel (`EH`, `EY`).
    E = 11,
    /// Close-front vowel (`IH`, `IY`, `Y`).
    Ih = 12,
    /// Rounded back vowel (`AO`, `OW`, `OY`).
    Oh = 13,
    /// Close rounded vowel (`UH`, `UW`, `W`).
    Ou = 14,
}

impl VisemeId {
    /// Ordered list of all 15 visemes indexed by [`VisemeId::index`].
    pub const ALL: [Self; VISEME_COUNT] = [
        Self::Sil, Self::Pp, Self::Ff, Self::Th, Self::Dd, Self::Kk, Self::Ch, Self::Ss,
        Self::Nn, Self::Rr, Self::Aa, Self::E, Self::Ih, Self::Oh, Self::Ou,
    ];
    /// Returns the zero-based channel index in `[0, 15)`.
    #[inline]
    pub const fn index(self) -> usize { self as usize }
    /// Converts a channel index back into a [`VisemeId`], returning `None` if out of bounds.
    #[inline]
    pub const fn from_index(idx: usize) -> Option<Self> {
        if idx < VISEME_COUNT { Some(Self::ALL[idx]) } else { None }
    }
    const fn nominal_jaw_open(self) -> f32 {
        match self {
            Self::Sil | Self::Pp => 0.0,
            Self::Ff => 0.12,
            Self::Ss | Self::Ch | Self::Th => 0.22,
            Self::Nn | Self::Dd | Self::Kk | Self::Rr => 0.30,
            Self::Ih | Self::Ou => 0.35,
            Self::Oh => 0.58,
            Self::E => 0.65,
            Self::Aa => 0.92,
        }
    }
}

/// Preston Blair / Rhubarb 9-shape mouth set for 2D cutout animation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BlairMouthShape {
    /// Silence / idle rest mouth.
    X,
    /// Closed lips (`P`, `B`, `M`).
    A,
    /// Slightly open teeth (`S`, `T`, `D`, `K`, `N`, `IH`).
    B,
    /// Open mid vowel (`EH`, `AE`).
    C,
    /// Wide open vowel (`AA`, `AH`).
    D,
    /// Rounded vowel (`OW`, `AO`).
    E,
    /// Puckered rounded lips (`UW`, `W`).
    F,
    /// Upper teeth on lower lip (`F`, `V`).
    G,
    /// Tongue-lifted liquid (`R`, `L`).
    H,
}
/// Down-projects an Oculus/MPEG-4 [`VisemeId`] onto its [`BlairMouthShape`].
pub const fn viseme_to_blair(v: VisemeId) -> BlairMouthShape {
    match v {
        VisemeId::Sil => BlairMouthShape::X,
        VisemeId::Pp => BlairMouthShape::A,
        VisemeId::Ff => BlairMouthShape::G,
        VisemeId::Th | VisemeId::Dd | VisemeId::Kk | VisemeId::Ch
        | VisemeId::Ss | VisemeId::Nn | VisemeId::Ih => BlairMouthShape::B,
        VisemeId::Rr => BlairMouthShape::H,
        VisemeId::Aa => BlairMouthShape::D,
        VisemeId::E => BlairMouthShape::C,
        VisemeId::Oh => BlairMouthShape::E,
        VisemeId::Ou => BlairMouthShape::F,
    }
}

/// Indicates whether a [`LipSyncTimeline`] originated from ARPAbet or grapheme fallback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VisemeSourceKind {
    /// All cue tokens resolved directly via CMU ARPAbet mapping.
    Arpabet,
    /// One or more tokens required deterministic grapheme-to-viseme fallback.
    GraphemeFallback,
}

/// A timed phoneme or grapheme cue with normalized vocal RMS energy.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PhonemeCue {
    /// Inclusive start timestamp in milliseconds.
    pub start_ms: u64,
    /// Exclusive end timestamp in milliseconds.
    pub end_ms: u64,
    /// ARPAbet phoneme token (e.g. `"AA1"`, `"P"`) or grapheme token (e.g. `"sh"`).
    pub token: String,
    /// Normalized vocal energy in `[0.0, 1.0]`.
    pub rms_0_to_1: f32,
}

/// Evaluated lip-sync pose at a single timestamp.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct VisemeSample {
    /// Queried timestamp in milliseconds.
    pub time_ms: u64,
    /// Convex blend weights across all 15 [`VisemeId`] channels.
    pub weights: [f32; VISEME_COUNT],
    /// Channel with the highest weight (tie-broken by lowest index).
    pub dominant_viseme: VisemeId,
    /// Down-projected Preston Blair / Rhubarb shape for [`Self::dominant_viseme`].
    pub blair_shape: BlairMouthShape,
    /// Modulated jaw-open factor in `[0.0, 1.0]` (`0.0` at peak bilabial `Pp` closure).
    pub jaw_open_0_to_1: f32,
}

/// Compiled, stateless lip-sync timeline ready for arbitrary random-seek evaluation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LipSyncTimeline {
    /// Anticipation lookahead (ms) applied when sampling the timeline.
    pub anticipation_ms: i64,
    /// Cohen-Massaro asymmetric dominance exponent (`1.5` default).
    pub exponent_c: f32,
    /// Provenance of the phoneme-to-viseme mapping.
    pub source_kind: VisemeSourceKind,
    /// Ordered tuples of `(start_ms, end_ms, viseme, clamped_rms)`.
    pub cues: Vec<(u64, u64, VisemeId, f32)>,
}

/// Maps a CMU ARPAbet phoneme token (optionally with `0`/`1`/`2` stress digits) to a [`VisemeId`].
pub fn map_arpabet_to_viseme(phone: &str) -> Option<VisemeId> {
    let trimmed = phone.trim();
    if trimmed.is_empty() {
        return None;
    }
    let base = trimmed.trim_end_matches(['0', '1', '2']);
    match base.to_ascii_uppercase().as_str() {
        "SIL" | "SP" | "SPN" | "PAU" => Some(VisemeId::Sil),
        "P" | "B" | "M" => Some(VisemeId::Pp),
        "F" | "V" => Some(VisemeId::Ff),
        "TH" | "DH" => Some(VisemeId::Th),
        "T" | "D" => Some(VisemeId::Dd),
        "K" | "G" | "NG" => Some(VisemeId::Kk),
        "CH" | "JH" | "SH" | "ZH" => Some(VisemeId::Ch),
        "S" | "Z" => Some(VisemeId::Ss),
        "N" | "L" => Some(VisemeId::Nn),
        "R" | "ER" => Some(VisemeId::Rr),
        "AA" | "AE" | "AH" | "AY" | "AW" => Some(VisemeId::Aa),
        "EH" | "EY" => Some(VisemeId::E),
        "IH" | "IY" | "Y" | "HH" => Some(VisemeId::Ih),
        "AO" | "OW" | "OY" => Some(VisemeId::Oh),
        "UH" | "UW" | "W" => Some(VisemeId::Ou),
        _ => None,
    }
}

fn map_grapheme_to_viseme(token: &str) -> VisemeId {
    match token.trim().to_ascii_lowercase().as_str() {
        "sh" | "ch" | "j" => VisemeId::Ch,
        "th" => VisemeId::Th,
        "ph" | "f" | "v" => VisemeId::Ff,
        "oo" | "u" | "w" => VisemeId::Ou,
        "ee" | "ea" | "i" | "y" | "h" => VisemeId::Ih,
        "ou" | "ow" | "o" => VisemeId::Oh,
        "p" | "b" | "m" => VisemeId::Pp,
        "t" | "d" => VisemeId::Dd,
        "k" | "c" | "g" | "q" => VisemeId::Kk,
        "s" | "z" | "x" => VisemeId::Ss,
        "n" | "l" => VisemeId::Nn,
        "r" => VisemeId::Rr,
        "a" => VisemeId::Aa,
        "e" => VisemeId::E,
        _ => VisemeId::Sil,
    }
}

fn is_vowel_grapheme(token: &str) -> bool {
    matches!(token, "a" | "e" | "i" | "o" | "u" | "oo" | "ee" | "ea" | "ou" | "ow")
}

/// Splits raw text into evenly spaced grapheme/digraph [`PhonemeCue`] entries.
///
/// Recognizes English digraphs (`sh`, `ch`, `th`, `ph`, `oo`, `ee`, `ea`, `ou`, `ow`)
/// before falling back to single ASCII letters.
/// Maximum UTF-8 byte length accepted by [`text_to_grapheme_cues`] to prevent unbounded allocation.
pub const MAX_GRAPHEME_INPUT_BYTES: usize = 4_096;

pub fn text_to_grapheme_cues(text: &str, duration_ms: u64) -> Vec<PhonemeCue> {
    if duration_ms == 0 || text.is_empty() {
        return Vec::new();
    }
    let bounded = if text.len() > MAX_GRAPHEME_INPUT_BYTES {
        let mut cut = MAX_GRAPHEME_INPUT_BYTES;
        while cut > 0 && !text.is_char_boundary(cut) {
            cut -= 1;
        }
        &text[..cut]
    } else {
        text
    };
    let lower = bounded.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let mut extracted: Vec<String> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if i + 1 < bytes.len() {
            let pair = &bytes[i..i + 2];
            if matches!(
                pair,
                b"sh" | b"ch" | b"th" | b"ph" | b"oo" | b"ee" | b"ea" | b"ou" | b"ow"
            ) && let Ok(token) = std::str::from_utf8(pair)
            {
                extracted.push(token.to_owned());
                i += 2;
                continue;
            }
        }
        if bytes[i].is_ascii_alphabetic() {
            extracted.push((bytes[i] as char).to_string());
        }
        i += 1;
    }

    let count = extracted.len() as u64;
    if count == 0 {
        return Vec::new();
    }
    extracted
        .into_iter()
        .enumerate()
        .map(|(idx, token)| {
            let start_ms = ((idx as u128) * u128::from(duration_ms) / u128::from(count)) as u64;
            let end_ms = ((((idx + 1) as u128) * u128::from(duration_ms) / u128::from(count)) as u64)
                .max(start_ms.saturating_add(1));
            let rms_0_to_1 = if is_vowel_grapheme(&token) { 0.90 } else { 0.65 };
            PhonemeCue { start_ms, end_ms, token, rms_0_to_1 }
        })
        .collect()
}

/// Compiles timed [`PhonemeCue`] items into a stateless [`LipSyncTimeline`].
pub fn build_lipsync_timeline(
    cues: &[PhonemeCue],
    anticipation_ms: i64,
) -> Code2VideoResult<LipSyncTimeline> {
    if cues.is_empty() {
        return Err(Code2VideoError::InvalidTiming {
            reason: "phoneme cues must not be empty",
        });
    }
    let mut compiled = Vec::with_capacity(cues.len());
    let mut used_fallback = false;
    for cue in cues {
        if cue.end_ms <= cue.start_ms {
            return Err(Code2VideoError::InvalidTiming {
                reason: "phoneme cue end_ms must be greater than start_ms",
            });
        }
        let rms = if cue.rms_0_to_1.is_finite() { cue.rms_0_to_1.clamp(0.0, 1.0) } else { 0.0 };
        let viseme = match map_arpabet_to_viseme(&cue.token) {
            Some(v) => v,
            None => {
                used_fallback = true;
                map_grapheme_to_viseme(&cue.token)
            }
        };
        compiled.push((cue.start_ms, cue.end_ms, viseme, rms));
    }
    Ok(LipSyncTimeline {
        anticipation_ms,
        exponent_c: DEFAULT_COHEN_MASSARO_EXPONENT,
        source_kind: if used_fallback { VisemeSourceKind::GraphemeFallback } else { VisemeSourceKind::Arpabet },
        cues: compiled,
    })
}

/// Evaluates a [`LipSyncTimeline`] at `time_ms` using stateless Cohen-Massaro
/// asymmetric dominance blending.
///
/// Output weights are strictly convex (`sum(weights) <= 1.0001`), with residual
/// weight assigned to [`VisemeId::Sil`]. When [`VisemeId::Pp`] is dominant at
/// peak bilabial closure, `jaw_open_0_to_1` is forced to `0.0`.
pub fn sample_lipsync_at(timeline: &LipSyncTimeline, time_ms: u64) -> VisemeSample {
    let eval_t = time_ms as f64 + timeline.anticipation_ms as f64;
    let exponent = if timeline.exponent_c.is_finite() && timeline.exponent_c > 0.0 {
        timeline.exponent_c as f64
    } else {
        DEFAULT_COHEN_MASSARO_EXPONENT as f64
    };

    let mut raw = [0.0_f64; VISEME_COUNT];
    let mut energy = [0.0_f64; VISEME_COUNT];
    let mut pp_inside_peak = false;

    for &(start_ms, end_ms, viseme, rms) in &timeline.cues {
        if viseme == VisemeId::Sil {
            continue;
        }
        let s = start_ms as f64;
        let e = end_ms as f64;
        let mid = (s + e) * 0.5;
        let hw = ((e - s) * 0.5).max(1.0);
        let delta = eval_t - mid;
        let tau = if delta < 0.0 { hw * 1.15 } else { hw * 1.35 };
        let kernel = (-(delta.abs() / tau).powf(exponent)).exp();
        if kernel < 1e-6 {
            continue;
        }

        let idx = viseme.index();
        if kernel > raw[idx] {
            raw[idx] = kernel;
            energy[idx] = rms as f64;
        }
        if viseme == VisemeId::Pp && eval_t >= s && eval_t <= e && kernel >= 0.5 {
            pp_inside_peak = true;
        }
    }

    let non_sil_sum: f64 = raw[1..].iter().sum();
    let mut weights = [0.0_f32; VISEME_COUNT];
    if non_sil_sum > 1.0 {
        for idx in 1..VISEME_COUNT {
            weights[idx] = (raw[idx] / non_sil_sum) as f32;
        }
    } else {
        for idx in 1..VISEME_COUNT {
            weights[idx] = raw[idx] as f32;
        }
        weights[0] = (1.0 - non_sil_sum).clamp(0.0, 1.0) as f32;
    }

    let mut dominant_idx = 0usize;
    let mut dominant_w = weights[0];
    for (idx, &w) in weights.iter().enumerate().skip(1) {
        if w > dominant_w {
            dominant_w = w;
            dominant_idx = idx;
        }
    }
    let dominant_viseme = VisemeId::from_index(dominant_idx).unwrap_or(VisemeId::Sil);

    let jaw_open_0_to_1 = if pp_inside_peak && dominant_viseme == VisemeId::Pp {
        0.0
    } else {
        let jaw: f64 = weights
            .iter()
            .enumerate()
            .skip(1)
            .filter_map(|(idx, &w)| {
                VisemeId::from_index(idx)
                    .map(|v| (w as f64) * (v.nominal_jaw_open() as f64) * energy[idx])
            })
            .sum();
        jaw.clamp(0.0, 1.0) as f32
    };

    VisemeSample {
        time_ms,
        weights,
        dominant_viseme,
        blair_shape: viseme_to_blair(dominant_viseme),
        jaw_open_0_to_1,
    }
}
