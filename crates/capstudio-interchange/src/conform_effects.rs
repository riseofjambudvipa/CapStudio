// SPDX-License-Identifier: Apache-2.0

//! Lossless OTIO 0.18 and FCPXML 1.11-1.13 conform effects, audio role lanes,
//! nested compound clips, and structured conform diagnostics.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

pub use crate::conform_fcpxml::{export_fcpxml_conform, import_fcpxml_conform};
use crate::error::{InterchangeError, Result};

/// OTIO 0.18 schema identifier for linear speed ramps.
pub const OTIO_SCHEMA_LINEAR_TIME_WARP: &str = "LinearTimeWarp.1";
/// OTIO 0.18 schema identifier for freeze frames.
pub const OTIO_SCHEMA_FREEZE_FRAME: &str = "FreezeFrame.1";
/// OTIO 0.18 schema identifier for nested compound stacks.
pub const OTIO_SCHEMA_STACK: &str = "Stack.1";
/// OTIO 0.18 schema identifier for clips.
pub const OTIO_SCHEMA_CLIP: &str = "Clip.2";

/// Supported FCPXML conform versions (`1.11`, `1.12`, `1.13`).
pub const SUPPORTED_FCPXML_VERSIONS: [&str; 3] = ["1.11", "1.12", "1.13"];

/// Time-remapping effect applied to a clip or nested compound.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TimeEffect {
    /// Constant speed multiplier (`> 0.0` and finite; `2.0` = 200% speed, `0.5` = 50% slow-mo).
    LinearTimeWarp { time_scalar: f64 },
    /// Single-frame hold lasting `hold_frames` frames (`>= 1`).
    FreezeFrame { hold_frames: u64 },
}

impl TimeEffect {
    /// Creates a validated [`TimeEffect::LinearTimeWarp`].
    pub fn linear_time_warp(time_scalar: f64) -> Result<Self> {
        let effect = Self::LinearTimeWarp { time_scalar };
        effect.validate()?;
        Ok(effect)
    }

    /// Creates a validated [`TimeEffect::FreezeFrame`].
    pub fn freeze_frame(hold_frames: u64) -> Result<Self> {
        let effect = Self::FreezeFrame { hold_frames };
        effect.validate()?;
        Ok(effect)
    }

    /// Validates effect invariants fail-closed.
    pub fn validate(&self) -> Result<()> {
        match *self {
            Self::LinearTimeWarp { time_scalar } => {
                if !time_scalar.is_finite() || time_scalar <= 0.0 {
                    return Err(InterchangeError::InvalidRationalTime(format!(
                        "LinearTimeWarp time_scalar must be finite and > 0.0, got {time_scalar}"
                    )));
                }
            }
            Self::FreezeFrame { hold_frames } => {
                if hold_frames == 0 {
                    return Err(InterchangeError::InvalidRationalTime(
                        "FreezeFrame hold_frames must be >= 1, got 0".to_owned(),
                    ));
                }
            }
        }
        Ok(())
    }
}

/// Standardized NLE audio role with lane index for FCPXML/OTIO conform.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AudioRoleLane {
    Dialogue { lane: i32 },
    Music { lane: i32 },
    Effects { lane: i32 },
    Ambience { lane: i32 },
}

impl AudioRoleLane {
    /// Returns the canonical lowercase role string used in FCPXML `role="..."` and OTIO metadata.
    #[must_use]
    pub const fn role_name(self) -> &'static str {
        match self {
            Self::Dialogue { .. } => "dialogue",
            Self::Music { .. } => "music",
            Self::Effects { .. } => "effects",
            Self::Ambience { .. } => "ambience",
        }
    }

    /// Returns the NLE lane index (negative lanes typically sit below the primary storyline).
    #[must_use]
    pub const fn lane(self) -> i32 {
        match self {
            Self::Dialogue { lane }
            | Self::Music { lane }
            | Self::Effects { lane }
            | Self::Ambience { lane } => lane,
        }
    }

    /// Parses a role name (including FCPXML sub-roles such as `dialogue.dialogue-1`) with lane.
    #[must_use]
    pub fn from_role_and_lane(role: &str, lane: i32) -> Option<Self> {
        let primary = role.trim().split('.').next()?.to_ascii_lowercase();
        match primary.as_str() {
            "dialogue" => Some(Self::Dialogue { lane }),
            "music" => Some(Self::Music { lane }),
            "effects" => Some(Self::Effects { lane }),
            "ambience" => Some(Self::Ambience { lane }),
            _ => None,
        }
    }
}

/// Severity level for a conform diagnostic entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ConformSeverity {
    Info,
    Warning,
    LossyDrop,
}

/// Structured conform diagnostic emitted during OTIO or FCPXML translation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConformDiagnostic {
    pub severity: ConformSeverity,
    pub code: String,
    pub context: String,
    pub message: String,
}

/// Aggregated conform report tracking informational notes, warnings, and lossy drops.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConformReport {
    pub diagnostics: Vec<ConformDiagnostic>,
}

impl ConformReport {
    /// Appends a bounded diagnostic entry to the report (capped to prevent OOM amplification).
    pub fn push(
        &mut self,
        severity: ConformSeverity,
        code: impl Into<String>,
        context: impl Into<String>,
        message: impl Into<String>,
    ) {
        const MAX_CONFORM_DIAGNOSTICS: usize = 1_024;
        const MAX_CONTEXT_BYTES: usize = 256;
        if self.diagnostics.len() >= MAX_CONFORM_DIAGNOSTICS {
            if self.diagnostics.len() == MAX_CONFORM_DIAGNOSTICS {
                self.diagnostics.push(ConformDiagnostic {
                    severity: ConformSeverity::Warning,
                    code: "CONFORM_DIAGNOSTICS_TRUNCATED".into(),
                    context: String::new(),
                    message: format!("Diagnostic report truncated at {MAX_CONFORM_DIAGNOSTICS} entries"),
                });
            }
            return;
        }
        let mut ctx = context.into();
        if ctx.len() > MAX_CONTEXT_BYTES {
            let mut end = MAX_CONTEXT_BYTES;
            while end > 0 && !ctx.is_char_boundary(end) { end -= 1; }
            ctx.truncate(end);
        }
        const MAX_MESSAGE_BYTES: usize = 512;
        let mut msg = message.into();
        if msg.len() > MAX_MESSAGE_BYTES {
            let mut end = MAX_MESSAGE_BYTES;
            while end > 0 && !msg.is_char_boundary(end) { end -= 1; }
            msg.truncate(end);
        }
        self.diagnostics.push(ConformDiagnostic { severity, code: code.into(), context: ctx, message: msg });
    }

    /// Returns `true` if no `Warning` or `LossyDrop` diagnostics were recorded.
    #[must_use]
    pub fn is_lossless(&self) -> bool {
        !self
            .diagnostics
            .iter()
            .any(|d| matches!(d.severity, ConformSeverity::Warning | ConformSeverity::LossyDrop))
    }

    /// Returns `true` if at least one `LossyDrop` diagnostic was recorded.
    #[must_use]
    pub fn has_lossy_drops(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|d| d.severity == ConformSeverity::LossyDrop)
    }
}

/// Conformable clip or nested compound stack carrying time effects and audio role lane metadata.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConformClip {
    pub name: String,
    pub duration_frames: u64,
    pub fps: f64,
    pub effects: Vec<TimeEffect>,
    pub audio_role: Option<AudioRoleLane>,
    pub nested_children: Vec<ConformClip>,
}

impl ConformClip {
    /// Validates clip timing, effects, and nested children recursively.
    pub fn validate(&self) -> Result<()> {
        if self.name.trim().is_empty() {
            return Err(InterchangeError::FcpxmlParse(
                "conform clip name cannot be empty".to_owned(),
            ));
        }
        if !self.fps.is_finite() || self.fps <= 0.0 {
            return Err(InterchangeError::InvalidRationalTime(format!(
                "conform clip fps must be finite and > 0.0, got {}",
                self.fps
            )));
        }
        if self.duration_frames == 0 {
            return Err(InterchangeError::InvalidRationalTime(
                "conform clip duration_frames must be >= 1".to_owned(),
            ));
        }
        for effect in &self.effects {
            effect.validate()?;
        }
        self.validate_depth(0)
    }

    fn validate_depth(&self, depth: usize) -> Result<()> {
        if depth > MAX_OTIO_CONFORM_DEPTH {
            return Err(InterchangeError::InvalidRationalTime(format!(
                "conform clip nesting exceeds max depth {MAX_OTIO_CONFORM_DEPTH}"
            )));
        }
        for child in &self.nested_children {
            if child.name.trim().is_empty() || !child.fps.is_finite() || child.fps <= 0.0 || child.duration_frames == 0 {
                return Err(InterchangeError::InvalidRationalTime("invalid nested conform clip".to_owned()));
            }
            for effect in &child.effects { effect.validate()?; }
            child.validate_depth(depth + 1)?;
        }
        Ok(())
    }
}

const MAX_OTIO_CONFORM_BYTES: usize = 16 * 1024 * 1024;
const MAX_OTIO_CONFORM_DEPTH: usize = 32;

/// Serializes a [`ConformClip`] (including nested `Stack.1` compounds, `LinearTimeWarp.1`,
/// `FreezeFrame.1`, and audio role lane metadata) to OTIO 0.18 JSON.
pub fn export_otio_018_conform(clip: &ConformClip) -> Result<(String, ConformReport)> {
    clip.validate()?;
    let report = ConformReport::default();
    let value = build_otio_node(clip);
    let json_text = serde_json::to_string_pretty(&value)?;
    Ok((json_text, report))
}

fn build_otio_node(clip: &ConformClip) -> Value {
    let effects: Vec<Value> = clip
        .effects
        .iter()
        .map(|effect| match *effect {
            TimeEffect::LinearTimeWarp { time_scalar } => json!({
                "OTIO_SCHEMA": OTIO_SCHEMA_LINEAR_TIME_WARP,
                "name": "LinearTimeWarp",
                "effect_name": "LinearTimeWarp",
                "time_scalar": time_scalar,
                "metadata": {}
            }),
            TimeEffect::FreezeFrame { hold_frames } => json!({
                "OTIO_SCHEMA": OTIO_SCHEMA_FREEZE_FRAME,
                "name": "FreezeFrame",
                "effect_name": "FreezeFrame",
                "metadata": { "capstudio": { "hold_frames": hold_frames } }
            }),
        })
        .collect();

    let mut capstudio_meta = Map::new();
    capstudio_meta.insert("otio_version".to_owned(), json!("0.18"));
    if let Some(role_lane) = clip.audio_role {
        capstudio_meta.insert("audio_role".to_owned(), json!(role_lane.role_name()));
        capstudio_meta.insert("audio_lane".to_owned(), json!(role_lane.lane()));
    }

    let source_range = json!({
        "OTIO_SCHEMA": "TimeRange.1",
        "start_time": { "OTIO_SCHEMA": "RationalTime.1", "value": 0.0, "rate": clip.fps },
        "duration": { "OTIO_SCHEMA": "RationalTime.1", "value": clip.duration_frames as f64, "rate": clip.fps }
    });

    if clip.nested_children.is_empty() {
        json!({
            "OTIO_SCHEMA": OTIO_SCHEMA_CLIP,
            "name": clip.name,
            "source_range": source_range,
            "effects": effects,
            "metadata": { "capstudio": capstudio_meta }
        })
    } else {
        let children: Vec<Value> = clip.nested_children.iter().map(build_otio_node).collect();
        json!({
            "OTIO_SCHEMA": OTIO_SCHEMA_STACK,
            "name": clip.name,
            "source_range": source_range,
            "effects": effects,
            "children": children,
            "metadata": { "capstudio": capstudio_meta }
        })
    }
}

/// Parses an OTIO 0.18 JSON payload (`Clip.2` or nested `Stack.1`) into a [`ConformClip`]
/// and emits structured [`ConformDiagnostic`] warnings for unsupported features.
pub fn import_otio_018_conform(json_text: &str) -> Result<(ConformClip, ConformReport)> {
    if json_text.len() > MAX_OTIO_CONFORM_BYTES {
        return Err(InterchangeError::FcpxmlParse(format!(
            "OTIO conform JSON exceeds {MAX_OTIO_CONFORM_BYTES} byte limit"
        )));
    }
    let root: Value = serde_json::from_str(json_text)?;
    let mut report = ConformReport::default();
    let clip = parse_otio_node(&root, &mut report, 0)?;
    clip.validate()?;
    Ok((clip, report))
}

fn parse_otio_node(node: &Value, report: &mut ConformReport, depth: usize) -> Result<ConformClip> {
    if depth > MAX_OTIO_CONFORM_DEPTH {
        return Err(InterchangeError::FcpxmlParse(format!(
            "OTIO conform stack nesting exceeds max depth {MAX_OTIO_CONFORM_DEPTH}"
        )));
    }
    let obj = node.as_object().ok_or_else(|| {
        InterchangeError::FcpxmlParse("OTIO node must be a JSON object".to_owned())
    })?;
    let schema = obj
        .get("OTIO_SCHEMA")
        .and_then(Value::as_str)
        .ok_or_else(|| InterchangeError::OtioSchemaMismatch {
            expected: "Clip.2 or Stack.1",
            found: "<missing>".to_owned(),
        })?;
    if schema != OTIO_SCHEMA_CLIP && schema != OTIO_SCHEMA_STACK {
        return Err(InterchangeError::OtioSchemaMismatch {
            expected: "Clip.2 or Stack.1",
            found: schema.to_owned(),
        });
    }

    let name = obj
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let (duration_frames, fps) = parse_otio_source_range(obj)?;

    let mut effects = Vec::new();
    if let Some(arr) = obj.get("effects").and_then(Value::as_array) {
        for eff in arr {
            let eff_obj = eff.as_object().ok_or_else(|| {
                InterchangeError::FcpxmlParse("OTIO effect entry must be an object".to_owned())
            })?;
            let eff_schema = eff_obj
                .get("OTIO_SCHEMA")
                .and_then(Value::as_str)
                .unwrap_or("<missing>");
            match eff_schema {
                OTIO_SCHEMA_LINEAR_TIME_WARP => {
                    let scalar = eff_obj
                        .get("time_scalar")
                        .and_then(Value::as_f64)
                        .ok_or_else(|| {
                            InterchangeError::InvalidRationalTime(
                                "LinearTimeWarp.1 missing numeric time_scalar".to_owned(),
                            )
                        })?;
                    effects.push(TimeEffect::linear_time_warp(scalar)?);
                }
                OTIO_SCHEMA_FREEZE_FRAME => {
                    let hold = eff_obj
                        .get("metadata")
                        .and_then(|m| m.get("capstudio"))
                        .and_then(|c| c.get("hold_frames"))
                        .and_then(Value::as_u64)
                        .ok_or_else(|| {
                            InterchangeError::InvalidRationalTime(
                                "FreezeFrame.1 missing metadata.capstudio.hold_frames".to_owned(),
                            )
                        })?;
                    effects.push(TimeEffect::freeze_frame(hold)?);
                }
                other => report.push(
                    ConformSeverity::LossyDrop,
                    "OTIO_UNSUPPORTED_EFFECT",
                    &name,
                    format!("Unsupported OTIO effect schema `{other}` was dropped"),
                ),
            }
        }
    }

    let audio_role = parse_otio_audio_role(obj, &name, report);
    let mut nested_children = Vec::new();
    if schema == OTIO_SCHEMA_STACK
        && let Some(children) = obj.get("children").and_then(Value::as_array)
    {
        for child in children {
            nested_children.push(parse_otio_node(child, report, depth + 1)?);
        }
    }

    Ok(ConformClip {
        name,
        duration_frames,
        fps,
        effects,
        audio_role,
        nested_children,
    })
}

fn parse_otio_source_range(obj: &Map<String, Value>) -> Result<(u64, f64)> {
    let dur = obj
        .get("source_range")
        .and_then(|sr| sr.get("duration"))
        .ok_or_else(|| {
            InterchangeError::InvalidRationalTime("OTIO node missing source_range.duration".into())
        })?;
    let val = dur.get("value").and_then(Value::as_f64).ok_or_else(|| {
        InterchangeError::InvalidRationalTime("OTIO duration.value must be numeric".into())
    })?;
    let rate = dur.get("rate").and_then(Value::as_f64).ok_or_else(|| {
        InterchangeError::InvalidRationalTime("OTIO duration.rate must be numeric".into())
    })?;
    if !val.is_finite() || val < 1.0 || val > 9_007_199_254_740_992.0 || val.fract() != 0.0 {
        return Err(InterchangeError::InvalidRationalTime(format!(
            "OTIO duration.value must be an exact positive integer frame count, got {val}"
        )));
    }
    Ok((val as u64, rate))
}

fn parse_otio_audio_role(
    obj: &Map<String, Value>,
    clip_name: &str,
    report: &mut ConformReport,
) -> Option<AudioRoleLane> {
    let cap = obj.get("metadata").and_then(|m| m.get("capstudio"))?;
    let role_str = cap.get("audio_role").and_then(Value::as_str)?;
    let raw_lane = cap.get("audio_lane").and_then(Value::as_i64).unwrap_or(0);
    let Ok(lane) = i32::try_from(raw_lane) else {
        report.push(ConformSeverity::Warning, "OTIO_AUDIO_LANE_OUT_OF_RANGE", clip_name, format!("Audio lane `{raw_lane}` exceeds i32 bounds"));
        return None;
    };
    match AudioRoleLane::from_role_and_lane(role_str, lane) {
        Some(role) => Some(role),
        None => {
            report.push(
                ConformSeverity::Warning,
                "OTIO_UNKNOWN_AUDIO_ROLE",
                clip_name,
                format!("Unrecognized audio role `{role_str}` was omitted"),
            );
            None
        }
    }
}
