// SPDX-License-Identifier: Apache-2.0

//! Localhost MCP tool `localization.dubbing_lipsync` (18th studio tool) coupling
//! multilingual WSOLA dubbing isochrony with Apache-2.0 MuseTalk 1.5 zero-shot lip-sync,
//! strict commercial-safe license firewalling, and RFC 6902 dry-run patch previews.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::http_server::McpToolDescriptor;

/// Maximum clip duration accepted for dubbing localization (`10 minutes`).
pub const MAX_DUBBING_DURATION_MS: f64 = 600_000.0;

/// Minimum clip duration accepted for dubbing localization (`10 ms`).
pub const MIN_DUBBING_DURATION_MS: f64 = 10.0;

/// Maximum BCP-47 locale tag length accepted.
pub const MAX_LOCALE_TAG_BYTES: usize = 32;

/// Shot framing mode controlling WSOLA stretch bounds and mouth-ROI lip-sync gating.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DubbingShotKind {
    /// Tight speaker close-up requiring tight isochrony (`0.85..=1.18`) and full MuseTalk lip-sync.
    CloseUp,
    /// Medium or wide shot allowing wider isochrony (`0.78..=1.28`) with feathered lip-sync.
    MediumWide,
    /// Off-screen narration / voice-over bypassing mouth-ROI synthesis (`0-LSB` video bypass).
    VoiceOver,
}

impl DubbingShotKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::CloseUp => "close_up",
            Self::MediumWide => "medium_wide",
            Self::VoiceOver => "voice_over",
        }
    }

    fn stretch_bounds(self) -> (f64, f64) {
        match self {
            Self::CloseUp => (0.85, 1.18),
            Self::MediumWide => (0.78, 1.28),
            Self::VoiceOver => (0.70, 1.40),
        }
    }
}

/// Validated request payload for `localization.dubbing_lipsync`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DubbingLipSyncRequest {
    /// Target timeline clip identifier.
    pub clip_id: String,
    /// Target BCP-47 locale code (e.g. `"hi-IN"`, `"es-ES"`, `"ar-SA"`).
    pub target_locale: String,
    /// Source speech duration in milliseconds.
    pub source_duration_ms: f64,
    /// Dubbed target speech duration in milliseconds.
    pub target_duration_ms: f64,
    /// Framing mode (`close_up`, `medium_wide`, `voice_over`).
    pub shot_type: DubbingShotKind,
    /// Mouth-ROI lip-sync blend strength in `[0.0, 1.0]`.
    pub blend_strength: f64,
    /// Commercial-safe model identifier (must be Apache-2.0 MuseTalk).
    pub model_id: String,
    /// Declared SPDX license identifier (must be `Apache-2.0`).
    pub license: String,
    /// Whether to emit an RFC 6902 dry-run patch preview.
    pub emit_patch: bool,
}

/// Returns the MCP tool descriptor for `localization.dubbing_lipsync`.
pub fn dubbing_lipsync_tool_descriptor() -> McpToolDescriptor {
    McpToolDescriptor {
        name: "localization.dubbing_lipsync".to_string(),
        description: "Plan offline multilingual dubbing isochrony + Apache-2.0 MuseTalk 1.5 lip-sync alignment with optional RFC 6902 dry-run timeline patch.".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "clip_id": { "type": "string", "minLength": 1, "maxLength": 128 },
                "target_locale": { "type": "string", "minLength": 2, "maxLength": 32 },
                "source_duration_ms": { "type": "number", "minimum": 10.0, "maximum": 600000.0 },
                "target_duration_ms": { "type": "number", "minimum": 10.0, "maximum": 600000.0 },
                "shot_type": { "type": "string", "enum": ["close_up", "medium_wide", "voice_over"] },
                "blend_strength": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                "model_id": { "type": "string" },
                "license": { "type": "string" },
                "emit_patch": { "type": "boolean" }
            },
            "required": ["clip_id", "target_locale", "source_duration_ms", "target_duration_ms"]
        }),
    }
}

fn normalize_firewall_token(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// Enforces CapStudio's separator-resistant Zero-GPL / commercial-safe license firewall
/// for local lip-sync models (Apache-2.0 MuseTalk only; blocks Wav2Lip/SadTalker/LivePortrait/LatentSync/GPL/CC-BY-NC).
pub fn validate_dubbing_lipsync_firewall(model_id: &str, license: &str) -> Result<(), String> {
    if !model_id.is_ascii() || !license.is_ascii() {
        return Err("non-ASCII homoglyph characters rejected in model_id or license".to_string());
    }
    let norm_model = normalize_firewall_token(model_id);
    let norm_lic = normalize_firewall_token(license);

    const BLOCKED_MODELS: &[&str] = &[
        "wav2lip",
        "sadtalker",
        "liveportrait",
        "latentsync",
        "mmaudio",
        "audiocraft",
    ];
    for blocked in BLOCKED_MODELS {
        if norm_model.contains(blocked) {
            return Err(format!(
                "blocked non-commercial or restricted lip-sync model `{model_id}`"
            ));
        }
    }

    const BLOCKED_LICENSES: &[&str] = &["gpl", "agpl", "ccbync", "noncommercial", "researchonly"];
    for blocked in BLOCKED_LICENSES {
        if norm_lic.contains(blocked) || norm_model.contains(blocked) {
            return Err(format!(
                "blocked non-commercial or copyleft model/license `{model_id}` / `{license}`"
            ));
        }
    }

    if !norm_model.contains("musetalk") {
        return Err(format!(
            "unsupported lip-sync model `{model_id}`; expected Apache-2.0 MuseTalk"
        ));
    }
    if norm_lic != "apache20" {
        return Err(format!(
            "license `{license}` is not permitted; expected `Apache-2.0`"
        ));
    }
    Ok(())
}

/// Parses and fail-closed validates JSON-RPC arguments for `localization.dubbing_lipsync`.
pub fn parse_dubbing_lipsync_request(args: &Value) -> Result<DubbingLipSyncRequest, String> {
    let clip_id = args
        .get("clip_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.len() <= 128 && !s.bytes().any(|b| b.is_ascii_control()))
        .ok_or_else(|| "clip_id must be a non-empty string (<= 128 bytes)".to_string())?
        .to_string();

    let target_locale = args
        .get("target_locale")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| {
            s.len() >= 2
                && s.len() <= MAX_LOCALE_TAG_BYTES
                && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        })
        .ok_or_else(|| "target_locale must be a valid BCP-47 tag (2..=32 ASCII chars)".to_string())?
        .to_string();

    let source_duration_ms = args
        .get("source_duration_ms")
        .and_then(Value::as_f64)
        .filter(|v| v.is_finite() && *v >= MIN_DUBBING_DURATION_MS && *v <= MAX_DUBBING_DURATION_MS)
        .ok_or_else(|| {
            format!(
                "source_duration_ms must be finite in {MIN_DUBBING_DURATION_MS}..={MAX_DUBBING_DURATION_MS}"
            )
        })?;

    let target_duration_ms = args
        .get("target_duration_ms")
        .and_then(Value::as_f64)
        .filter(|v| v.is_finite() && *v >= MIN_DUBBING_DURATION_MS && *v <= MAX_DUBBING_DURATION_MS)
        .ok_or_else(|| {
            format!(
                "target_duration_ms must be finite in {MIN_DUBBING_DURATION_MS}..={MAX_DUBBING_DURATION_MS}"
            )
        })?;

    let shot_type = match args.get("shot_type").and_then(Value::as_str).unwrap_or("close_up") {
        "close_up" => DubbingShotKind::CloseUp,
        "medium_wide" => DubbingShotKind::MediumWide,
        "voice_over" => DubbingShotKind::VoiceOver,
        other => return Err(format!("invalid shot_type `{other}`")),
    };

    let blend_strength = args
        .get("blend_strength")
        .and_then(Value::as_f64)
        .unwrap_or(0.85);
    if !blend_strength.is_finite() || !(0.0..=1.0).contains(&blend_strength) {
        return Err("blend_strength must be finite in 0.0..=1.0".to_string());
    }

    let model_id = args
        .get("model_id")
        .and_then(Value::as_str)
        .unwrap_or("musetalk-1.5-int8")
        .trim()
        .to_string();
    let license = args
        .get("license")
        .and_then(Value::as_str)
        .unwrap_or("Apache-2.0")
        .trim()
        .to_string();
    validate_dubbing_lipsync_firewall(&model_id, &license)?;

    let emit_patch = args.get("emit_patch").and_then(Value::as_bool).unwrap_or(true);

    Ok(DubbingLipSyncRequest {
        clip_id,
        target_locale,
        source_duration_ms,
        target_duration_ms,
        shot_type,
        blend_strength,
        model_id,
        license,
        emit_patch,
    })
}

/// Computes deterministic dubbing isochrony + MuseTalk lip-sync alignment plan and optional RFC 6902 patch.
pub fn execute_dubbing_lipsync(req: &DubbingLipSyncRequest) -> Value {
    let raw_ratio = req.target_duration_ms / req.source_duration_ms;
    let (min_s, max_s) = req.shot_type.stretch_bounds();
    let clamped_ratio = raw_ratio.clamp(min_s, max_s);
    let zero_lsb_video_bypass =
        req.shot_type == DubbingShotKind::VoiceOver || req.blend_strength <= 0.0;
    let effective_blend = if zero_lsb_video_bypass {
        0.0
    } else {
        req.blend_strength
    };

    let patch = if req.emit_patch {
        json!([
            {
                "op": "add",
                "path": "/localization_jobs/-",
                "value": {
                    "clip_id": req.clip_id,
                    "target_locale": req.target_locale,
                    "shot_type": req.shot_type.as_str(),
                    "wsola_stretch_ratio": clamped_ratio,
                    "lipsync_blend": effective_blend,
                    "zero_lsb_video_bypass": zero_lsb_video_bypass,
                    "model_id": req.model_id,
                    "license": req.license
                }
            }
        ])
    } else {
        json!([])
    };

    json!({
        "clip_id": req.clip_id,
        "target_locale": req.target_locale,
        "shot_type": req.shot_type.as_str(),
        "raw_duration_ratio": raw_ratio,
        "wsola_stretch_ratio": clamped_ratio,
        "isochrony_clamped": (raw_ratio - clamped_ratio).abs() > 1e-6,
        "lipsync_blend": effective_blend,
        "zero_lsb_video_bypass": zero_lsb_video_bypass,
        "model_id": req.model_id,
        "license": req.license,
        "vram_budget_mib": 116,
        "dry_run_patch": patch
    })
}
