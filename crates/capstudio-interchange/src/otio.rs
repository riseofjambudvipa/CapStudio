// SPDX-License-Identifier: Apache-2.0

//! Bidirectional OpenTimelineIO (`.otio`) JSON serializer and deserializer.
//!
//! Emits and validates explicit `"OTIO_SCHEMA"` keys (`Timeline.1`, `Stack.1`, `Track.1`,
//! `Clip.2`, `Gap.1`, `Transition.1`, `Marker.2`, `TimeRange.1`, `RationalTime.1`) and
//! namespaced `metadata["capstudio"]` payloads.

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

use crate::error::{InterchangeError, Result};
use crate::otio_types::{expect_schema, extract_schema_tag, validate_markers, validate_opt_range};

pub use crate::otio_types::{
    CAPSTUDIO_METADATA_KEY, ExternalReference, Marker, MediaReference, MetadataMap,
    MissingReference, RationalTime, TimeRange, schema,
};

/// OTIO `Clip.2`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Clip {
    #[serde(rename = "OTIO_SCHEMA")]
    pub otio_schema: String,
    #[serde(default)]
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_range: Option<TimeRange>,
    pub media_reference: MediaReference,
    #[serde(default)]
    pub markers: Vec<Marker>,
    #[serde(default)]
    pub metadata: MetadataMap,
}

impl Clip {
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        media_reference: MediaReference,
        source_range: Option<TimeRange>,
    ) -> Self {
        Self {
            otio_schema: schema::CLIP.to_owned(),
            name: name.into(),
            source_range,
            media_reference,
            markers: Vec::new(),
            metadata: MetadataMap::new(),
        }
    }

    pub fn set_capstudio_metadata(&mut self, value: Value) {
        self.metadata
            .insert(CAPSTUDIO_METADATA_KEY.to_owned(), value);
    }

    #[must_use]
    pub fn capstudio_metadata(&self) -> Option<&Value> {
        self.metadata.get(CAPSTUDIO_METADATA_KEY)
    }

    pub fn validate(&self) -> Result<()> {
        expect_schema(schema::CLIP, &self.otio_schema)?;
        validate_opt_range(&self.source_range)?;
        self.media_reference.validate()?;
        validate_markers(&self.markers)
    }
}

/// OTIO `Gap.1`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Gap {
    #[serde(rename = "OTIO_SCHEMA")]
    pub otio_schema: String,
    #[serde(default)]
    pub name: String,
    pub source_range: TimeRange,
    #[serde(default)]
    pub markers: Vec<Marker>,
    #[serde(default)]
    pub metadata: MetadataMap,
}

impl Gap {
    #[must_use]
    pub fn new(name: impl Into<String>, source_range: TimeRange) -> Self {
        Self {
            otio_schema: schema::GAP.to_owned(),
            name: name.into(),
            source_range,
            markers: Vec::new(),
            metadata: MetadataMap::new(),
        }
    }

    pub fn validate(&self) -> Result<()> {
        expect_schema(schema::GAP, &self.otio_schema)?;
        self.source_range.validate()?;
        validate_markers(&self.markers)
    }
}

/// OTIO `Transition.1`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Transition {
    #[serde(rename = "OTIO_SCHEMA")]
    pub otio_schema: String,
    #[serde(default)]
    pub name: String,
    pub transition_type: String,
    pub in_offset: RationalTime,
    pub out_offset: RationalTime,
    #[serde(default)]
    pub metadata: MetadataMap,
}

impl Transition {
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        transition_type: impl Into<String>,
        in_offset: RationalTime,
        out_offset: RationalTime,
    ) -> Self {
        Self {
            otio_schema: schema::TRANSITION.to_owned(),
            name: name.into(),
            transition_type: transition_type.into(),
            in_offset,
            out_offset,
            metadata: MetadataMap::new(),
        }
    }

    pub fn validate(&self) -> Result<()> {
        expect_schema(schema::TRANSITION, &self.otio_schema)?;
        self.in_offset.validate()?;
        self.out_offset.validate()
    }
}

/// Track kind in OpenTimelineIO (`Video` or `Audio`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrackKind {
    Video,
    Audio,
}

/// Child item inside an OTIO [`Track`] or [`Stack`].
#[derive(Debug, Clone, PartialEq)]
pub enum Composable {
    Clip(Clip),
    Gap(Gap),
    Transition(Transition),
    Track(Track),
    Stack(Stack),
}

impl Composable {
    pub fn validate(&self) -> Result<()> {
        match self {
            Self::Clip(c) => c.validate(),
            Self::Gap(g) => g.validate(),
            Self::Transition(t) => t.validate(),
            Self::Track(tr) => tr.validate(),
            Self::Stack(s) => s.validate(),
        }
    }
}

impl Serialize for Composable {
    fn serialize<S: Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        match self {
            Self::Clip(c) => c.serialize(s),
            Self::Gap(g) => g.serialize(s),
            Self::Transition(t) => t.serialize(s),
            Self::Track(tr) => tr.serialize(s),
            Self::Stack(st) => st.serialize(s),
        }
    }
}

impl<'de> Deserialize<'de> for Composable {
    fn deserialize<D: Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        match extract_schema_tag(&value)? {
            schema::CLIP => serde_json::from_value(value).map(Self::Clip),
            schema::GAP => serde_json::from_value(value).map(Self::Gap),
            schema::TRANSITION => serde_json::from_value(value).map(Self::Transition),
            schema::TRACK => serde_json::from_value(value).map(Self::Track),
            schema::STACK => serde_json::from_value(value).map(Self::Stack),
            other => {
                return Err(serde::de::Error::custom(format!(
                    "unsupported composable OTIO_SCHEMA: {other}"
                )));
            }
        }
        .map_err(serde::de::Error::custom)
    }
}

/// OTIO `Track.1`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Track {
    #[serde(rename = "OTIO_SCHEMA")]
    pub otio_schema: String,
    #[serde(default)]
    pub name: String,
    pub kind: TrackKind,
    #[serde(default)]
    pub children: Vec<Composable>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_range: Option<TimeRange>,
    #[serde(default)]
    pub markers: Vec<Marker>,
    #[serde(default)]
    pub metadata: MetadataMap,
}

impl Track {
    #[must_use]
    pub fn new(name: impl Into<String>, kind: TrackKind) -> Self {
        Self {
            otio_schema: schema::TRACK.to_owned(),
            name: name.into(),
            kind,
            children: Vec::new(),
            source_range: None,
            markers: Vec::new(),
            metadata: MetadataMap::new(),
        }
    }

    pub fn validate(&self) -> Result<()> {
        expect_schema(schema::TRACK, &self.otio_schema)?;
        validate_opt_range(&self.source_range)?;
        validate_composables(&self.children)?;
        validate_markers(&self.markers)
    }
}

/// OTIO `Stack.1` (top-level track container or nested compound stack).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Stack {
    #[serde(rename = "OTIO_SCHEMA")]
    pub otio_schema: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub children: Vec<Composable>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_range: Option<TimeRange>,
    #[serde(default)]
    pub markers: Vec<Marker>,
    #[serde(default)]
    pub metadata: MetadataMap,
}

impl Stack {
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            otio_schema: schema::STACK.to_owned(),
            name: name.into(),
            children: Vec::new(),
            source_range: None,
            markers: Vec::new(),
            metadata: MetadataMap::new(),
        }
    }

    pub fn set_capstudio_metadata(&mut self, value: Value) {
        self.metadata
            .insert(CAPSTUDIO_METADATA_KEY.to_owned(), value);
    }

    #[must_use]
    pub fn capstudio_metadata(&self) -> Option<&Value> {
        self.metadata.get(CAPSTUDIO_METADATA_KEY)
    }

    pub fn validate(&self) -> Result<()> {
        expect_schema(schema::STACK, &self.otio_schema)?;
        validate_opt_range(&self.source_range)?;
        validate_composables(&self.children)?;
        validate_markers(&self.markers)
    }
}

/// Top-level OTIO `Timeline.1`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Timeline {
    #[serde(rename = "OTIO_SCHEMA")]
    pub otio_schema: String,
    #[serde(default)]
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub global_start_time: Option<RationalTime>,
    pub tracks: Stack,
    #[serde(default)]
    pub metadata: MetadataMap,
}

impl Timeline {
    #[must_use]
    pub fn new(name: impl Into<String>, global_start_time: Option<RationalTime>) -> Self {
        Self {
            otio_schema: schema::TIMELINE.to_owned(),
            name: name.into(),
            global_start_time,
            tracks: Stack::new("tracks"),
            metadata: MetadataMap::new(),
        }
    }

    pub fn set_capstudio_metadata(&mut self, value: Value) {
        self.metadata
            .insert(CAPSTUDIO_METADATA_KEY.to_owned(), value);
    }

    #[must_use]
    pub fn capstudio_metadata(&self) -> Option<&Value> {
        self.metadata.get(CAPSTUDIO_METADATA_KEY)
    }

    pub fn validate(&self) -> Result<()> {
        expect_schema(schema::TIMELINE, &self.otio_schema)?;
        if let Some(start) = &self.global_start_time {
            start.validate()?;
        }
        self.tracks.validate()
    }

    pub fn to_json(&self) -> Result<String> {
        self.validate()?;
        Ok(serde_json::to_string(self)?)
    }

    pub fn to_json_pretty(&self) -> Result<String> {
        self.validate()?;
        Ok(serde_json::to_string_pretty(self)?)
    }

    pub fn from_json(json: &str) -> Result<Self> {
        if json.len() > 16 * 1024 * 1024 {
            return Err(InterchangeError::OtioSchemaMismatch {
                expected: "<= 16 MiB OTIO JSON",
                found: format!("{} bytes", json.len()),
            });
        }
        let timeline: Self = serde_json::from_str(json)?;
        timeline.validate()?;
        Ok(timeline)
    }
}

fn validate_composables(children: &[Composable]) -> Result<()> {
    fn walk(items: &[Composable], depth: usize) -> Result<()> {
        if depth > 32 {
            return Err(InterchangeError::OtioSchemaMismatch {
                expected: "OTIO nesting depth <= 32",
                found: format!("depth {depth}"),
            });
        }
        for child in items {
            match child {
                Composable::Track(t) => walk(&t.children, depth + 1)?,
                Composable::Stack(s) => walk(&s.children, depth + 1)?,
                other => other.validate()?,
            }
        }
        Ok(())
    }
    walk(children, 0)?;
    for child in children {
        match child {
            Composable::Track(t) => {
                expect_schema(schema::TRACK, &t.otio_schema)?;
                if let Some(r) = &t.source_range { r.validate()?; }
            }
            Composable::Stack(s) => {
                expect_schema(schema::STACK, &s.otio_schema)?;
                if let Some(r) = &s.source_range { r.validate()?; }
            }
            _ => {}
        }
    }
    Ok(())
}
