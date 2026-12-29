// SPDX-License-Identifier: Apache-2.0

//! OpenTimelineIO primitive schema types (`RationalTime.1`, `TimeRange.1`, `Marker.2`,
//! `ExternalReference.1`, `MissingReference.1`).

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value};

use crate::error::{InterchangeError, Result};
use crate::timecode::Timebase;

/// Arbitrary JSON metadata map carried by OTIO objects.
pub type MetadataMap = Map<String, Value>;

/// Standard OpenTimelineIO schema identifier constants.
pub mod schema {
    pub const TIMELINE: &str = "Timeline.1";
    pub const STACK: &str = "Stack.1";
    pub const TRACK: &str = "Track.1";
    pub const CLIP: &str = "Clip.2";
    pub const GAP: &str = "Gap.1";
    pub const TRANSITION: &str = "Transition.1";
    pub const MARKER: &str = "Marker.2";
    pub const TIME_RANGE: &str = "TimeRange.1";
    pub const RATIONAL_TIME: &str = "RationalTime.1";
    pub const EXTERNAL_REFERENCE: &str = "ExternalReference.1";
    pub const MISSING_REFERENCE: &str = "MissingReference.1";
}

/// Namespaced key inside OTIO `metadata` maps reserved for CapStudio extensions.
pub const CAPSTUDIO_METADATA_KEY: &str = "capstudio";

/// OTIO `RationalTime.1`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RationalTime {
    #[serde(rename = "OTIO_SCHEMA")]
    pub otio_schema: String,
    pub rate: f64,
    pub value: f64,
}

impl RationalTime {
    #[must_use]
    pub fn new(value: f64, rate: f64) -> Self {
        Self {
            otio_schema: schema::RATIONAL_TIME.to_owned(),
            rate,
            value,
        }
    }

    #[must_use]
    pub fn from_frames(frames: i64, timebase: Timebase) -> Self {
        Self::new(frames as f64, timebase.as_f64())
    }

    pub fn validate(&self) -> Result<()> {
        expect_schema(schema::RATIONAL_TIME, &self.otio_schema)?;
        if !self.rate.is_finite() || self.rate <= 0.0 {
            return Err(InterchangeError::InvalidRationalTime(format!(
                "OTIO RationalTime rate must be finite and > 0.0, got {}",
                self.rate
            )));
        }
        if !self.value.is_finite() {
            return Err(InterchangeError::InvalidRationalTime(format!(
                "OTIO RationalTime value must be finite, got {}",
                self.value
            )));
        }
        Ok(())
    }
}

/// OTIO `TimeRange.1`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimeRange {
    #[serde(rename = "OTIO_SCHEMA")]
    pub otio_schema: String,
    pub start_time: RationalTime,
    pub duration: RationalTime,
}

impl TimeRange {
    #[must_use]
    pub fn new(start_time: RationalTime, duration: RationalTime) -> Self {
        Self {
            otio_schema: schema::TIME_RANGE.to_owned(),
            start_time,
            duration,
        }
    }

    pub fn validate(&self) -> Result<()> {
        expect_schema(schema::TIME_RANGE, &self.otio_schema)?;
        self.start_time.validate()?;
        self.duration.validate()
    }
}

/// OTIO `Marker.2`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Marker {
    #[serde(rename = "OTIO_SCHEMA")]
    pub otio_schema: String,
    #[serde(default)]
    pub name: String,
    #[serde(default = "default_marker_color")]
    pub color: String,
    #[serde(default)]
    pub comment: String,
    pub marked_range: TimeRange,
    #[serde(default)]
    pub metadata: MetadataMap,
}

impl Marker {
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        color: impl Into<String>,
        comment: impl Into<String>,
        marked_range: TimeRange,
    ) -> Self {
        Self {
            otio_schema: schema::MARKER.to_owned(),
            name: name.into(),
            color: color.into(),
            comment: comment.into(),
            marked_range,
            metadata: MetadataMap::new(),
        }
    }

    pub fn validate(&self) -> Result<()> {
        expect_schema(schema::MARKER, &self.otio_schema)?;
        self.marked_range.validate()
    }
}

/// OTIO `ExternalReference.1`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExternalReference {
    #[serde(rename = "OTIO_SCHEMA")]
    pub otio_schema: String,
    #[serde(default)]
    pub name: String,
    pub target_url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub available_range: Option<TimeRange>,
    #[serde(default)]
    pub metadata: MetadataMap,
}

impl ExternalReference {
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        target_url: impl Into<String>,
        available_range: Option<TimeRange>,
    ) -> Self {
        Self {
            otio_schema: schema::EXTERNAL_REFERENCE.to_owned(),
            name: name.into(),
            target_url: target_url.into(),
            available_range,
            metadata: MetadataMap::new(),
        }
    }

    pub fn validate(&self) -> Result<()> {
        expect_schema(schema::EXTERNAL_REFERENCE, &self.otio_schema)?;
        validate_opt_range(&self.available_range)
    }
}

/// OTIO `MissingReference.1`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MissingReference {
    #[serde(rename = "OTIO_SCHEMA")]
    pub otio_schema: String,
    #[serde(default)]
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub available_range: Option<TimeRange>,
    #[serde(default)]
    pub metadata: MetadataMap,
}

impl MissingReference {
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            otio_schema: schema::MISSING_REFERENCE.to_owned(),
            name: name.into(),
            available_range: None,
            metadata: MetadataMap::new(),
        }
    }

    pub fn validate(&self) -> Result<()> {
        expect_schema(schema::MISSING_REFERENCE, &self.otio_schema)?;
        validate_opt_range(&self.available_range)
    }
}

/// Media reference attached to an OTIO clip.
#[derive(Debug, Clone, PartialEq)]
pub enum MediaReference {
    External(ExternalReference),
    Missing(MissingReference),
}

impl MediaReference {
    pub fn validate(&self) -> Result<()> {
        match self {
            Self::External(r) => r.validate(),
            Self::Missing(r) => r.validate(),
        }
    }
}

impl Serialize for MediaReference {
    fn serialize<S: Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        match self {
            Self::External(r) => r.serialize(s),
            Self::Missing(r) => r.serialize(s),
        }
    }
}

impl<'de> Deserialize<'de> for MediaReference {
    fn deserialize<D: Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        match extract_schema_tag(&value)? {
            schema::EXTERNAL_REFERENCE => serde_json::from_value(value).map(Self::External),
            schema::MISSING_REFERENCE => serde_json::from_value(value).map(Self::Missing),
            other => {
                return Err(serde::de::Error::custom(format!(
                    "unsupported media reference OTIO_SCHEMA: {other}"
                )));
            }
        }
        .map_err(serde::de::Error::custom)
    }
}

fn default_marker_color() -> String {
    "GREEN".to_owned()
}

pub(crate) fn extract_schema_tag<E: serde::de::Error>(
    value: &Value,
) -> std::result::Result<&str, E> {
    value
        .get("OTIO_SCHEMA")
        .and_then(Value::as_str)
        .ok_or_else(|| E::missing_field("OTIO_SCHEMA"))
}

pub(crate) fn expect_schema(expected: &'static str, found: &str) -> Result<()> {
    if found == expected {
        Ok(())
    } else {
        Err(InterchangeError::OtioSchemaMismatch {
            expected,
            found: found.to_owned(),
        })
    }
}

pub(crate) fn validate_opt_range(range: &Option<TimeRange>) -> Result<()> {
    if let Some(r) = range {
        r.validate()?;
    }
    Ok(())
}

pub(crate) fn validate_markers(markers: &[Marker]) -> Result<()> {
    for marker in markers {
        marker.validate()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rational_time_rejects_non_positive_or_non_finite_values() {
        assert!(RationalTime::new(10.0, 24.0).validate().is_ok());
        assert!(RationalTime::new(10.0, 0.0).validate().is_err());
        assert!(RationalTime::new(10.0, -24.0).validate().is_err());
        assert!(RationalTime::new(10.0, f64::NAN).validate().is_err());
        assert!(RationalTime::new(f64::INFINITY, 24.0).validate().is_err());
    }
}
