// SPDX-License-Identifier: Apache-2.0

//! Localhost MCP tool `audio.neural_stem_separate` (19th studio tool) exposing
//! offline 4-stem / 6-stem Neural Stem Separation (`HTDemucs` MIT + Apache-2.0
//! spectral fallback), strict Zero-GPL / commercial-safe license firewalling,
//! `0-LSB` unity-gain bypass detection, and RFC 6902 dry-run stem-track patches.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::http_server::McpToolDescriptor;

/// Maximum clip duration accepted for offline stem separation (`30 minutes`).
pub const MAX_STEM_DURATION_MS: f64 = 1_800_000.0;

/// Minimum clip duration accepted for offline stem separation (`50 ms`).
pub const MIN_STEM_DURATION_MS: f64 = 50.0;

/// Maximum stem gain multiplier accepted by the stem mixer (`+12 dB` linear cap).
pub const MAX_STEM_GAIN: f64 = 4.0;

/// Hard mobile RAM ceiling (`128 MiB`) enforced for chunked INT8 HTDemucs inference.
pub const MOBILE_STEM_RAM_CAP_BYTES: u64 = 128 * 1024 * 1024;

/// Stem separation topology supported by `audio.neural_stem_separate`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NeuralStemMode {
    /// Standard 4-stem separation: `vocals`, `drums`, `bass`, `other`.
    #[serde(rename = "4_stem")]
    FourStem,
    /// Extended 6-stem separation: `vocals`, `drums`, `bass`, `guitar`, `piano`, `other`.
    #[serde(rename = "6_stem")]
    SixStem,
}

impl NeuralStemMode {
    /// Returns the canonical wire string (`"4_stem"` or `"6_stem"`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::FourStem => "4_stem",
            Self::SixStem => "6_stem",
        }
    }

    /// Returns the ordered stem labels produced by this topology.
    pub fn stem_names(self) -> &'static [&'static str] {
        match self {
            Self::FourStem => &["vocals", "drums", "bass", "other"],
            Self::SixStem => &["vocals", "drums", "bass", "guitar", "piano", "other"],
        }
    }
}

/// Validated request payload for `audio.neural_stem_separate`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NeuralStemRequest {
    /// Target timeline audio clip identifier.
    pub clip_id: String,
    /// Separation topology (`"4_stem"` or `"6_stem"`).
    pub stem_mode: NeuralStemMode,
    /// Clip duration in milliseconds (`50..=1_800_000`).
    pub duration_ms: f64,
    /// Audio sample rate in Hz (`8_000..=192_000`, default `48_000`).
    pub sample_rate_hz: u32,
    /// Optional per-stem linear gain overrides in `[0.0, 4.0]`.
    pub gains: BTreeMap<String, f64>,
    /// Stems explicitly muted (`gain = 0.0`).
    pub muted_stems: BTreeSet<String>,
    /// Stems explicitly soloed (mutes all non-solo stems when non-empty).
    pub solo_stems: BTreeSet<String>,
    /// Commercial-safe model identifier (`htdemucs-int8`, `demucs-v4-mit`, or `capstudio-spectral-fallback`).
    pub model_id: String,
    /// Declared SPDX license (`MIT` or `Apache-2.0`).
    pub license: String,
    /// Whether to emit an RFC 6902 dry-run patch preview adding per-stem tracks.
    pub emit_patch: bool,
}

/// Returns the MCP tool descriptor for `audio.neural_stem_separate`.
pub fn neural_stem_tool_descriptor() -> McpToolDescriptor {
    McpToolDescriptor {
        name: "audio.neural_stem_separate".to_string(),
        description: "Separate an audio clip offline into 4 or 6 stems (vocals/drums/bass/other/+guitar/+piano) via MIT HTDemucs INT8 with 0-LSB unity bypass and optional RFC 6902 dry-run stem-track patch.".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "clip_id": { "type": "string", "minLength": 1, "maxLength": 128 },
                "stem_mode": { "type": "string", "enum": ["4_stem", "6_stem"] },
                "duration_ms": { "type": "number", "minimum": 50.0, "maximum": 1800000.0 },
                "sample_rate_hz": { "type": "integer", "minimum": 8000, "maximum": 192000 },
                "gains": { "type": "object" },
                "muted_stems": { "type": "array", "items": { "type": "string" } },
                "solo_stems": { "type": "array", "items": { "type": "string" } },
                "model_id": { "type": "string" },
                "license": { "type": "string" },
                "emit_patch": { "type": "boolean" }
            },
            "required": ["clip_id"]
        }),
    }
}

fn normalize_token(raw: &str) -> String {
    raw.trim()
        .to_ascii_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect()
}

/// Enforces CapStudio's strict Zero-GPL & commercial-safe firewall for neural stem separation.
///
/// Permits MIT `HTDemucs` / `Demucs-v4` and CapStudio's Apache-2.0 spectral fallback; blocks
/// GPL/AGPL/LGPL, CC-BY-NC, MMAudio, AudioCraft, MusicGen, and separator-evasion forms.
pub fn validate_neural_stem_firewall(model_id: &str, license: &str) -> Result<&'static str, String> {
    if !model_id.is_ascii() || !license.is_ascii() {
        return Err("non-ASCII homoglyph characters rejected in model_id or license".to_string());
    }
    let model_norm = normalize_token(model_id);
    let lic_norm = normalize_token(license);
    if model_norm.is_empty() || lic_norm.is_empty() {
        return Err("model_id and license must be non-empty".to_string());
    }

    const BLOCKED_MODELS: &[&str] = &[
        "mmaudio",
        "audiocraft",
        "musicgen",
        "audiogen",
        "spleetergpl",
        "umxgpl",
        "noncommercial",
    ];
    if BLOCKED_MODELS.iter().any(|tok| model_norm.contains(tok)) {
        return Err(format!(
            "license firewall blocked non-commercial or copyleft model `{model_id}`"
        ));
    }

    const BLOCKED_LICENSES: &[&str] = &[
        "gpl",
        "agpl",
        "lgpl",
        "ccbync",
        "noncommercial",
        "researchonly",
        "proprietary",
    ];
    if BLOCKED_LICENSES
        .iter()
        .any(|tok| lic_norm.contains(tok) || model_norm.contains(tok))
    {
        return Err(format!(
            "license firewall blocked incompatible model/license `{model_id}` / `{license}` (MIT or Apache-2.0 required)"
        ));
    }

    let is_htdemucs = model_norm.contains("htdemucs") || model_norm.contains("demucsv4");
    let is_spectral = model_norm.contains("capstudiospectral") || model_norm.contains("spectralfallback");
    if is_htdemucs && lic_norm == "mit" {
        return Ok("MIT");
    }
    if is_spectral && (lic_norm == "apache20" || lic_norm == "apache2") {
        return Ok("Apache-2.0");
    }

    Err(format!(
        "unsupported neural stem model/license pair (`{model_id}` / `{license}`): use MIT HTDemucs or Apache-2.0 CapStudio spectral fallback"
    ))
}

fn parse_stem_set(args: &Value, key: &str, valid_stems: &[&str]) -> Result<BTreeSet<String>, String> {
    let mut out = BTreeSet::new();
    let Some(arr) = args.get(key).and_then(Value::as_array) else {
        return Ok(out);
    };
    if arr.len() > valid_stems.len() {
        return Err(format!("{key} contains too many entries"));
    }
    for entry in arr {
        let s = entry
            .as_str()
            .ok_or_else(|| format!("{key} entries must be strings"))?
            .trim()
            .to_ascii_lowercase();
        if !valid_stems.contains(&s.as_str()) {
            return Err(format!("unknown stem `{s}` in {key}"));
        }
        out.insert(s);
    }
    Ok(out)
}

/// Parses and validates `tools/call` arguments for `audio.neural_stem_separate`.
pub fn parse_neural_stem_request(args: &Value) -> Result<NeuralStemRequest, String> {
    let clip_id = args
        .get("clip_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.len() <= 128 && !s.bytes().any(|b| b.is_ascii_control()))
        .ok_or_else(|| "clip_id must be a non-empty string (1..=128 bytes)".to_string())?
        .to_string();

    let stem_mode = match args.get("stem_mode").and_then(Value::as_str).unwrap_or("4_stem") {
        "4_stem" => NeuralStemMode::FourStem,
        "6_stem" => NeuralStemMode::SixStem,
        other => return Err(format!("invalid stem_mode `{other}`: expected `4_stem` or `6_stem`")),
    };

    let duration_ms = args.get("duration_ms").and_then(Value::as_f64).unwrap_or(15_000.0);
    if !duration_ms.is_finite() || !(MIN_STEM_DURATION_MS..=MAX_STEM_DURATION_MS).contains(&duration_ms) {
        return Err(format!(
            "duration_ms must be finite within {MIN_STEM_DURATION_MS}..={MAX_STEM_DURATION_MS}"
        ));
    }

    let sample_rate_u64 = args.get("sample_rate_hz").and_then(Value::as_u64).unwrap_or(48_000);
    if !(8_000..=192_000).contains(&sample_rate_u64) {
        return Err("sample_rate_hz must be within 8000..=192000".to_string());
    }
    let sample_rate_hz = u32::try_from(sample_rate_u64)
        .map_err(|_| "sample_rate_hz out of u32 range".to_string())?;

    let valid_stems = stem_mode.stem_names();
    let mut gains = BTreeMap::new();
    if let Some(obj) = args.get("gains").and_then(Value::as_object) {
        for (stem, val) in obj {
            let key = stem.trim().to_ascii_lowercase();
            if !valid_stems.contains(&key.as_str()) {
                return Err(format!("unknown stem `{stem}` in gains"));
            }
            let g = val
                .as_f64()
                .ok_or_else(|| format!("gain for stem `{stem}` must be a number"))?;
            if !g.is_finite() || !(0.0..=MAX_STEM_GAIN).contains(&g) {
                return Err(format!("gain for stem `{stem}` must be within 0.0..={MAX_STEM_GAIN}"));
            }
            gains.insert(key, g);
        }
    }

    let muted_stems = parse_stem_set(args, "muted_stems", valid_stems)?;
    let solo_stems = parse_stem_set(args, "solo_stems", valid_stems)?;

    let model_id = args
        .get("model_id")
        .and_then(Value::as_str)
        .unwrap_or("htdemucs-int8")
        .trim()
        .to_string();
    let license = args
        .get("license")
        .and_then(Value::as_str)
        .unwrap_or("MIT")
        .trim()
        .to_string();
    validate_neural_stem_firewall(&model_id, &license)?;

    let emit_patch = args.get("emit_patch").and_then(Value::as_bool).unwrap_or(false);

    Ok(NeuralStemRequest {
        clip_id,
        stem_mode,
        duration_ms,
        sample_rate_hz,
        gains,
        muted_stems,
        solo_stems,
        model_id,
        license,
        emit_patch,
    })
}

/// Executes deterministic offline stem-separation planning and optional RFC 6902 dry-run patch generation.
pub fn execute_neural_stem_separate(req: &NeuralStemRequest) -> Value {
    let valid_stems = req.stem_mode.stem_names();
    let has_solo = !req.solo_stems.is_empty();

    let mut stem_entries = Vec::with_capacity(valid_stems.len());
    let mut unity_bypass = true;

    for &stem in valid_stems {
        let base_gain = req.gains.get(stem).copied().unwrap_or(1.0);
        let muted = req.muted_stems.contains(stem) || (has_solo && !req.solo_stems.contains(stem));
        let effective_gain = if muted { 0.0 } else { base_gain };
        if muted || (effective_gain - 1.0).abs() > 1e-9 {
            unity_bypass = false;
        }
        stem_entries.push(json!({
            "stem": stem,
            "track_id": format!("{}_{}", req.clip_id, stem),
            "muted": muted,
            "solo": req.solo_stems.contains(stem),
            "effective_gain": effective_gain,
        }));
    }

    // Chunked INT8 HTDemucs inference uses 7.8s sliding windows (~68 MiB peak mobile RAM).
    let chunk_count = ((req.duration_ms / 7_800.0).ceil() as u64).max(1);
    let estimated_ram_bytes: u64 = if req.stem_mode == NeuralStemMode::SixStem {
        76 * 1024 * 1024
    } else {
        68 * 1024 * 1024
    };

    let patch = if req.emit_patch {
        let ops: Vec<Value> = valid_stems
            .iter()
            .map(|stem| {
                json!({
                    "op": "add",
                    "path": "/tracks/-",
                    "value": {
                        "id": format!("{}_{}", req.clip_id, stem),
                        "kind": "audio",
                        "source_clip_id": req.clip_id,
                        "stem": stem,
                        "model_id": req.model_id
                    }
                })
            })
            .collect();
        Value::Array(ops)
    } else {
        Value::Null
    };

    json!({
        "clip_id": req.clip_id,
        "stem_mode": req.stem_mode.as_str(),
        "stem_count": valid_stems.len(),
        "duration_ms": req.duration_ms,
        "sample_rate_hz": req.sample_rate_hz,
        "chunk_count": chunk_count,
        "unity_zero_lsb_bypass": unity_bypass,
        "estimated_ram_bytes": estimated_ram_bytes,
        "within_mobile_ram_cap": estimated_ram_bytes <= MOBILE_STEM_RAM_CAP_BYTES,
        "model_id": req.model_id,
        "license": req.license,
        "stems": stem_entries,
        "dry_run_patch": patch,
    })
}
