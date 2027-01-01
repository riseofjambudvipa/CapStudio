// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Localhost MCP tool `audio.neural_stem_six_remix` (24th studio tool) exposing
//! offline 6-stem Neural Audio Separation (`HTDemucs-6s` MIT) with per-stem
//! gains (`vocals`, `drums`, `bass`, `guitar`, `piano`, `other`), dialogue-priority
//! instrumental ducking, strict Zero-GPL license firewalling, `<= 128 MiB` RAM
//! verification, `0-LSB` bypass detection, and RFC 6902 dry-run patch previews.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::http_server::McpToolDescriptor;

/// Default commercial-safe 6-stem quantized model identifier (`MIT`).
pub const DEFAULT_SIX_STEM_MCP_MODEL: &str = "htdemucs-6s-int8";

/// Hard mobile RAM ceiling in MiB (`128 MiB`).
pub const SIX_STEM_MCP_RAM_CEILING_MIB: u32 = 128;

const ALLOWED_SPDX: &[&str] = &["mit", "apache20", "bsd2clause", "bsd3clause", "cc010"];
const BANNED_TOKENS: &[&str] = &[
    "mmaudio",
    "audiocraft",
    "musicgen",
    "audiogen",
    "spleeternc",
    "gpl",
    "agpl",
    "lgpl",
    "ccbync",
    "noncommercial",
];
const VALID_SOLO_STEMS: &[&str] = &["vocals", "drums", "bass", "guitar", "piano", "other"];

/// Validated request payload for `audio.neural_stem_six_remix`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NeuralStemSixRequest {
    /// Target timeline audio clip identifier.
    pub clip_id: String,
    /// Commercial-safe 6-stem model identifier.
    pub model_id: String,
    /// Declared SPDX license identifier.
    pub license: String,
    /// Audio sample rate in Hz.
    pub sample_rate_hz: u32,
    /// Estimated peak RAM footprint in MiB (`<= 128`).
    pub estimated_ram_mib: u32,
    /// Linear gain for vocals stem (`0.0..=2.0`).
    pub vocals_gain: f64,
    /// Linear gain for drums stem (`0.0..=2.0`).
    pub drums_gain: f64,
    /// Linear gain for bass stem (`0.0..=2.0`).
    pub bass_gain: f64,
    /// Linear gain for guitar stem (`0.0..=2.0`).
    pub guitar_gain: f64,
    /// Linear gain for piano stem (`0.0..=2.0`).
    pub piano_gain: f64,
    /// Linear gain for other stem (`0.0..=2.0`).
    pub other_gain: f64,
    /// Optional soloed stem name.
    pub solo_stem: Option<String>,
    /// Dialogue-priority instrumental ducking depth in dB (`0.0..=24.0`).
    pub vocal_duck_db: f64,
    /// When true, guarantees bit-exact `0-LSB` bypass.
    pub bypass: bool,
    /// Whether to emit an RFC 6902 dry-run patch preview.
    pub emit_patch: bool,
}

fn norm_ascii_token(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// Fail-closed commercial-safe license firewall for 6-stem MCP requests.
pub fn validate_neural_stem_six_firewall(model_id: &str, license: &str) -> Result<(), String> {
    if !model_id.is_ascii() || !license.is_ascii() {
        return Err("model_id and license must be strictly ASCII".to_owned());
    }
    let norm_id = norm_ascii_token(model_id);
    let norm_lic = norm_ascii_token(license);
    if norm_id.is_empty() || norm_lic.is_empty() {
        return Err("model_id and license must not be empty".to_owned());
    }
    for banned in BANNED_TOKENS {
        if norm_id.contains(banned) || norm_lic.contains(banned) {
            return Err(format!(
                "blocked non-commercial or GPL 6-stem model/license: {model_id} ({license})"
            ));
        }
    }
    if !ALLOWED_SPDX.contains(&norm_lic.as_str()) {
        return Err(format!(
            "unapproved SPDX license for 6-stem model {model_id}: {license}"
        ));
    }
    let approved_family = norm_id.contains("htdemucs")
        || norm_id.contains("demucsv4")
        || norm_id.contains("capstudiospectral")
        || norm_id.contains("spectralfallback");
    if !approved_family {
        return Err(format!(
            "unapproved 6-stem model family (expected HTDemucs/Demucs-v4 or CapStudio spectral fallback): {model_id}"
        ));
    }
    Ok(())
}

/// Returns the MCP tool descriptor for `audio.neural_stem_six_remix`.
pub fn neural_stem_six_tool_descriptor() -> McpToolDescriptor {
    McpToolDescriptor {
        name: "audio.neural_stem_six_remix".to_owned(),
        description: "Separate and remix an audio clip offline into 6 stems (vocals/drums/bass/guitar/piano/other) via MIT HTDemucs-6s INT8 with dialogue-priority instrumental ducking, 0-LSB bypass, and optional RFC 6902 dry-run patch.".to_owned(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "clip_id": { "type": "string", "minLength": 1, "maxLength": 128 },
                "model_id": { "type": "string" },
                "license": { "type": "string" },
                "sample_rate_hz": { "type": "integer", "minimum": 8000, "maximum": 192000 },
                "estimated_ram_mib": { "type": "integer", "minimum": 1, "maximum": 128 },
                "vocals_gain": { "type": "number", "minimum": 0.0, "maximum": 2.0 },
                "drums_gain": { "type": "number", "minimum": 0.0, "maximum": 2.0 },
                "bass_gain": { "type": "number", "minimum": 0.0, "maximum": 2.0 },
                "guitar_gain": { "type": "number", "minimum": 0.0, "maximum": 2.0 },
                "piano_gain": { "type": "number", "minimum": 0.0, "maximum": 2.0 },
                "other_gain": { "type": "number", "minimum": 0.0, "maximum": 2.0 },
                "solo_stem": { "type": "string", "enum": ["vocals", "drums", "bass", "guitar", "piano", "other"] },
                "vocal_duck_db": { "type": "number", "minimum": 0.0, "maximum": 24.0 },
                "bypass": { "type": "boolean" },
                "emit_patch": { "type": "boolean" }
            },
            "required": ["clip_id"],
            "additionalProperties": false
        }),
    }
}

fn gain_field(args: &Value, key: &str) -> Result<f64, String> {
    let v = match args.get(key) {
        None | Some(Value::Null) => 1.0,
        Some(raw) => raw
            .as_f64()
            .ok_or_else(|| format!("{key} must be a finite number"))?,
    };
    if !v.is_finite() || !(0.0..=2.0).contains(&v) {
        return Err(format!("{key} must be finite within 0.0..=2.0"));
    }
    Ok(v)
}

/// Parses and fail-closed validates an `audio.neural_stem_six_remix` MCP request.
pub fn parse_neural_stem_six_request(args: &Value) -> Result<NeuralStemSixRequest, String> {
    if !args.is_object() {
        return Err("arguments must be a JSON object".to_owned());
    }
    let clip_id = args
        .get("clip_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| {
            !s.is_empty()
                && s.len() <= 128
                && s.is_ascii()
                && !s.contains('/')
                && !s.contains('~')
                && !s.bytes().any(|b| b.is_ascii_control())
        })
        .ok_or_else(|| {
            "clip_id must be a non-empty ASCII string (<= 128 bytes) without '/', '~', or control chars".to_owned()
        })?
        .to_owned();

    let model_id = args
        .get("model_id")
        .and_then(Value::as_str)
        .unwrap_or(DEFAULT_SIX_STEM_MCP_MODEL)
        .to_owned();
    let license = match args.get("license") {
        None | Some(Value::Null) => "MIT".to_owned(),
        Some(v) => v
            .as_str()
            .ok_or_else(|| "license must be a string".to_owned())?
            .to_owned(),
    };
    validate_neural_stem_six_firewall(&model_id, &license)?;

    let sample_rate_hz = match args.get("sample_rate_hz") {
        None | Some(Value::Null) => 48_000,
        Some(v) => {
            let raw = v
                .as_u64()
                .ok_or_else(|| "sample_rate_hz must be a positive integer".to_owned())?;
            let sr = u32::try_from(raw).map_err(|_| "sample_rate_hz exceeds u32".to_owned())?;
            if !(8_000..=192_000).contains(&sr) {
                return Err("sample_rate_hz must be within 8000..=192000".to_owned());
            }
            sr
        }
    };

    let estimated_ram_mib = match args.get("estimated_ram_mib") {
        None | Some(Value::Null) => 112,
        Some(v) => {
            let raw = v
                .as_u64()
                .ok_or_else(|| "estimated_ram_mib must be a positive integer".to_owned())?;
            let mib =
                u32::try_from(raw).map_err(|_| "estimated_ram_mib exceeds u32".to_owned())?;
            if mib == 0 || mib > SIX_STEM_MCP_RAM_CEILING_MIB {
                return Err(format!(
                    "estimated_ram_mib ({mib}) exceeds mobile ceiling ({SIX_STEM_MCP_RAM_CEILING_MIB} MiB)"
                ));
            }
            mib
        }
    };

    let vocals_gain = gain_field(args, "vocals_gain")?;
    let drums_gain = gain_field(args, "drums_gain")?;
    let bass_gain = gain_field(args, "bass_gain")?;
    let guitar_gain = gain_field(args, "guitar_gain")?;
    let piano_gain = gain_field(args, "piano_gain")?;
    let other_gain = gain_field(args, "other_gain")?;

    let solo_stem = match args.get("solo_stem") {
        None | Some(Value::Null) => None,
        Some(v) => {
            let s = v
                .as_str()
                .map(|raw| raw.trim().to_ascii_lowercase())
                .filter(|name| VALID_SOLO_STEMS.contains(&name.as_str()))
                .ok_or_else(|| {
                    "solo_stem must be one of vocals/drums/bass/guitar/piano/other".to_owned()
                })?;
            Some(s)
        }
    };

    let vocal_duck_db = match args.get("vocal_duck_db") {
        None | Some(Value::Null) => 0.0,
        Some(v) => {
            let d = v
                .as_f64()
                .ok_or_else(|| "vocal_duck_db must be a finite number".to_owned())?;
            if !d.is_finite() || !(0.0..=24.0).contains(&d) {
                return Err("vocal_duck_db must be finite within 0.0..=24.0".to_owned());
            }
            d
        }
    };

    let bypass = args.get("bypass").and_then(Value::as_bool).unwrap_or(false);
    let emit_patch = args
        .get("emit_patch")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    Ok(NeuralStemSixRequest {
        clip_id,
        model_id,
        license,
        sample_rate_hz,
        estimated_ram_mib,
        vocals_gain,
        drums_gain,
        bass_gain,
        guitar_gain,
        piano_gain,
        other_gain,
        solo_stem,
        vocal_duck_db,
        bypass,
        emit_patch,
    })
}

/// Executes offline 6-stem remix planning and optional RFC 6902 dry-run patch preview.
pub fn execute_neural_stem_six_remix(req: &NeuralStemSixRequest) -> Value {
    let cid = req.clip_id.trim();
    if cid.is_empty() || cid.len() > 128 || !cid.is_ascii() || cid.contains('/') || cid.contains('~') || cid.bytes().any(|b| b.is_ascii_control()) {
        return json!({ "ok": false, "error": "invalid clip_id (RFC 6901 guard)" });
    }
    if req.estimated_ram_mib == 0 || req.estimated_ram_mib > SIX_STEM_MCP_RAM_CEILING_MIB {
        return json!({ "ok": false, "error": "estimated_ram_mib exceeds 128 MiB mobile ceiling" });
    }
    if let Err(e) = validate_neural_stem_six_firewall(&req.model_id, &req.license) {
        return json!({ "ok": false, "error": e });
    }
    let unity = req.solo_stem.is_none()
        && req.vocal_duck_db == 0.0
        && (req.vocals_gain - 1.0).abs() <= f64::EPSILON
        && (req.drums_gain - 1.0).abs() <= f64::EPSILON
        && (req.bass_gain - 1.0).abs() <= f64::EPSILON
        && (req.guitar_gain - 1.0).abs() <= f64::EPSILON
        && (req.piano_gain - 1.0).abs() <= f64::EPSILON
        && (req.other_gain - 1.0).abs() <= f64::EPSILON;
    let is_zero_lsb_bypass = req.bypass || unity;
    let vocal_duck_active = !is_zero_lsb_bypass && req.vocal_duck_db > 0.0;

    let mut payload = json!({
        "clip_id": req.clip_id,
        "model_id": req.model_id,
        "spdx_license": req.license,
        "sample_rate_hz": req.sample_rate_hz,
        "estimated_ram_mib": req.estimated_ram_mib,
        "ram_within_mobile_cap": req.estimated_ram_mib <= SIX_STEM_MCP_RAM_CEILING_MIB,
        "stem_count": 6,
        "stems": ["vocals", "drums", "bass", "guitar", "piano", "other"],
        "gains": {
            "vocals": req.vocals_gain,
            "drums": req.drums_gain,
            "bass": req.bass_gain,
            "guitar": req.guitar_gain,
            "piano": req.piano_gain,
            "other": req.other_gain
        },
        "solo_stem": req.solo_stem,
        "vocal_duck_db": req.vocal_duck_db,
        "vocal_duck_active": vocal_duck_active,
        "is_zero_lsb_bypass": is_zero_lsb_bypass,
        "offline_only": true
    });

    if req.emit_patch {
        payload["dry_run_patch"] = json!([
            {
                "op": "add",
                "path": format!("/audio_buses/stem6_{}", req.clip_id),
                "value": {
                    "clip_id": req.clip_id,
                    "model_id": req.model_id,
                    "stems": ["vocals", "drums", "bass", "guitar", "piano", "other"],
                    "vocal_duck_db": req.vocal_duck_db,
                    "solo_stem": req.solo_stem,
                    "zero_lsb_bypass": is_zero_lsb_bypass
                }
            }
        ]);
    }
    payload
}
