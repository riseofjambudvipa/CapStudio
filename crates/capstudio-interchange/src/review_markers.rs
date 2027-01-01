// SPDX-License-Identifier: Apache-2.0

//! Bidirectional OpenTimelineIO `0.18.1` `Marker.2` & Frame.io V4 review
//! comment JSON codec (`M38.1`).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{InterchangeError, Result};

/// Maximum number of review markers accepted in a single import/export batch.
pub const MAX_REVIEW_MARKERS: usize = 4_096;
/// Maximum JSON payload size accepted for review marker interchange (2 MiB).
pub const MAX_REVIEW_JSON_BYTES: usize = 2 * 1024 * 1024;

/// Canonical CapStudio review marker record bridging OTIO `0.18.1` & Frame.io V4.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReviewMarkerRecord {
    /// Stable review marker identifier.
    pub id: String,
    /// Short marker title.
    pub name: String,
    /// Reviewer feedback text.
    pub comment: String,
    /// Named marker color (`RED`, `GREEN`, `BLUE`, `YELLOW`, `CYAN`, `MAGENTA`, `ORANGE`).
    pub color: String,
    /// Start frame index on the timeline.
    pub start_frame: i64,
    /// Duration in frames (`>= 1` for range markers, `0` for point markers).
    pub duration_frames: i64,
    /// Timeline frame rate (finite, `> 0.0`).
    pub rate: f64,
    /// Reviewer display name.
    pub author: String,
    /// Whether the comment is resolved/completed.
    pub resolved: bool,
    /// Optional simplified normalized `[0.0, 1.0]^2` spatial annotation vertices.
    #[serde(default)]
    pub annotation_points: Vec<[f64; 2]>,
}

impl ReviewMarkerRecord {
    /// Validates marker invariants fail-closed.
    pub fn validate(&self) -> Result<()> {
        if self.id.trim().is_empty() {
            return Err(InterchangeError::InvalidRationalTime(
                "review marker id cannot be empty".into(),
            ));
        }
        if self.comment.trim().is_empty() {
            return Err(InterchangeError::InvalidRationalTime(
                "review marker comment cannot be empty".into(),
            ));
        }
        if self.start_frame < 0 || self.duration_frames < 0 {
            return Err(InterchangeError::InvalidRationalTime(
                "marker frame values must be >= 0".into(),
            ));
        }
        if !self.rate.is_finite() || self.rate <= 0.0 || self.rate > 1000.0 {
            return Err(InterchangeError::InvalidRationalTime(
                "marker rate must be finite in (0, 1000]".into(),
            ));
        }
        for [x, y] in &self.annotation_points {
            if !x.is_finite()
                || !y.is_finite()
                || !(0.0..=1.0).contains(x)
                || !(0.0..=1.0).contains(y)
            {
                return Err(InterchangeError::InvalidRationalTime(
                    "annotation point must be finite within [0.0, 1.0]".into(),
                ));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct OtioRationalTimeJson {
    #[serde(rename = "OTIO_SCHEMA")]
    otio_schema: String,
    value: f64,
    rate: f64,
}

#[derive(Debug, Serialize, Deserialize)]
struct OtioTimeRangeJson {
    #[serde(rename = "OTIO_SCHEMA")]
    otio_schema: String,
    start_time: OtioRationalTimeJson,
    duration: OtioRationalTimeJson,
}

#[derive(Debug, Serialize, Deserialize)]
struct OtioMarkerJson {
    #[serde(rename = "OTIO_SCHEMA")]
    otio_schema: String,
    name: String,
    color: String,
    marked_range: OtioTimeRangeJson,
    #[serde(default)]
    metadata: Map<String, Value>,
}

#[derive(Debug, Serialize, Deserialize)]
struct FrameIoV4Payload {
    schema: String,
    data: Vec<FrameIoV4Comment>,
}

/// Wire representation of a Frame.io V4 timeline review comment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FrameIoV4Comment {
    /// Comment UUID / identifier.
    pub id: String,
    /// Comment text body.
    pub text: String,
    /// Frame-accurate timestamp index.
    pub timestamp_frames: i64,
    /// Duration in frames (`0` for point comment).
    pub duration_frames: i64,
    /// Asset frame rate.
    pub fps: f64,
    /// Reviewer display name.
    pub owner_name: String,
    /// Completion / resolution state.
    pub completed: bool,
    /// Optional color tag.
    pub color: String,
    /// Optional normalized annotation points.
    #[serde(default)]
    pub annotation_points: Vec<[f64; 2]>,
}

/// Exports canonical review markers to OpenTimelineIO `0.18.1` `Marker.2` JSON array.
pub fn export_otio_markers_json(markers: &[ReviewMarkerRecord]) -> Result<String> {
    if markers.len() > MAX_REVIEW_MARKERS {
        return Err(InterchangeError::InvalidRationalTime(format!(
            "marker count exceeds limit {MAX_REVIEW_MARKERS}"
        )));
    }
    let mut out = Vec::with_capacity(markers.len());
    for m in markers {
        m.validate()?;
        let mut cap_meta = Map::new();
        cap_meta.insert("id".into(), Value::String(m.id.clone()));
        cap_meta.insert("comment".into(), Value::String(m.comment.clone()));
        cap_meta.insert("author".into(), Value::String(m.author.clone()));
        cap_meta.insert("resolved".into(), Value::Bool(m.resolved));
        if !m.annotation_points.is_empty() {
            cap_meta.insert(
                "annotation_points".into(),
                serde_json::to_value(&m.annotation_points)?,
            );
        }
        let mut metadata = Map::new();
        metadata.insert("CapStudioReview".into(), Value::Object(cap_meta));

        out.push(OtioMarkerJson {
            otio_schema: "Marker.2".into(),
            name: if m.name.trim().is_empty() {
                m.id.clone()
            } else {
                m.name.clone()
            },
            color: normalize_marker_color(&m.color),
            marked_range: OtioTimeRangeJson {
                otio_schema: "TimeRange.1".into(),
                start_time: OtioRationalTimeJson {
                    otio_schema: "RationalTime.1".into(),
                    value: m.start_frame as f64,
                    rate: m.rate,
                },
                duration: OtioRationalTimeJson {
                    otio_schema: "RationalTime.1".into(),
                    value: m.duration_frames as f64,
                    rate: m.rate,
                },
            },
            metadata,
        });
    }
    Ok(serde_json::to_string_pretty(&out)?)
}

/// Imports OpenTimelineIO `0.18.1` `Marker.2` JSON array into canonical review markers.
pub fn import_otio_markers_json(json: &str) -> Result<Vec<ReviewMarkerRecord>> {
    if json.len() > MAX_REVIEW_JSON_BYTES {
        return Err(InterchangeError::InvalidRationalTime(
            "OTIO marker payload exceeds 2 MiB limit".into(),
        ));
    }
    let raw: Vec<OtioMarkerJson> = serde_json::from_str(json)?;
    if raw.len() > MAX_REVIEW_MARKERS {
        return Err(InterchangeError::InvalidRationalTime(format!(
            "OTIO marker count exceeds limit {MAX_REVIEW_MARKERS}"
        )));
    }
    let mut records = Vec::with_capacity(raw.len());
    for (idx, item) in raw.into_iter().enumerate() {
        if item.otio_schema != "Marker.2" {
            return Err(InterchangeError::OtioSchemaMismatch {
                expected: "Marker.2",
                found: item.otio_schema,
            });
        }
        let cap = item
            .metadata
            .get("CapStudioReview")
            .and_then(Value::as_object);
        let id = cap
            .and_then(|c| c.get("id"))
            .and_then(Value::as_str)
            .map(ToString::to_string)
            .unwrap_or_else(|| format!("otio_marker_{idx}"));
        let comment = cap
            .and_then(|c| c.get("comment"))
            .and_then(Value::as_str)
            .map(ToString::to_string)
            .unwrap_or_else(|| item.name.clone());
        let author = cap
            .and_then(|c| c.get("author"))
            .and_then(Value::as_str)
            .unwrap_or("reviewer")
            .to_string();
        let resolved = cap
            .and_then(|c| c.get("resolved"))
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let annotation_points: Vec<[f64; 2]> = cap
            .and_then(|c| c.get("annotation_points"))
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_default();

        let sv = item.marked_range.start_time.value;
        let dv = item.marked_range.duration.value;
        let sr = item.marked_range.start_time.rate;
        let dr = item.marked_range.duration.rate;
        const MAX_SAFE_FRAME_F64: f64 = 9_007_199_254_740_991.0; // 2^53 - 1
        if !sv.is_finite() || !dv.is_finite() || sv < 0.0 || dv < 0.0 || sv > MAX_SAFE_FRAME_F64 || dv > MAX_SAFE_FRAME_F64 || !sr.is_finite() || !dr.is_finite() || sr <= 0.0 || dr <= 0.0 || (sr - dr).abs() > 1e-6 {
            return Err(InterchangeError::InvalidRationalTime("marker time or rate is out of bounds or mismatched".into()));
        }
        let rec = ReviewMarkerRecord {
            id,
            name: item.name,
            comment,
            color: normalize_marker_color(&item.color),
            start_frame: sv.round() as i64,
            duration_frames: dv.round() as i64,
            rate: item.marked_range.start_time.rate,
            author,
            resolved,
            annotation_points,
        };
        rec.validate()?;
        records.push(rec);
    }
    Ok(records)
}

/// Exports canonical review markers to Frame.io V4 comment JSON payload.
pub fn export_frameio_v4_json(markers: &[ReviewMarkerRecord]) -> Result<String> {
    if markers.len() > MAX_REVIEW_MARKERS {
        return Err(InterchangeError::InvalidRationalTime(format!(
            "marker count exceeds limit {MAX_REVIEW_MARKERS}"
        )));
    }
    let mut data = Vec::with_capacity(markers.len());
    for m in markers {
        m.validate()?;
        data.push(FrameIoV4Comment {
            id: m.id.clone(),
            text: m.comment.clone(),
            timestamp_frames: m.start_frame,
            duration_frames: m.duration_frames,
            fps: m.rate,
            owner_name: if m.author.trim().is_empty() {
                "reviewer".into()
            } else {
                m.author.clone()
            },
            completed: m.resolved,
            color: normalize_marker_color(&m.color),
            annotation_points: m.annotation_points.clone(),
        });
    }
    let payload = FrameIoV4Payload {
        schema: "frameio.v4.comments".into(),
        data,
    };
    Ok(serde_json::to_string_pretty(&payload)?)
}

/// Imports Frame.io V4 comment JSON payload into canonical review markers.
pub fn import_frameio_v4_json(json: &str) -> Result<Vec<ReviewMarkerRecord>> {
    if json.len() > MAX_REVIEW_JSON_BYTES {
        return Err(InterchangeError::InvalidRationalTime(
            "Frame.io V4 payload exceeds 2 MiB limit".into(),
        ));
    }
    let payload: FrameIoV4Payload = serde_json::from_str(json)?;
    if payload.schema != "frameio.v4.comments" {
        return Err(InterchangeError::OtioSchemaMismatch {
            expected: "frameio.v4.comments",
            found: payload.schema,
        });
    }
    if payload.data.len() > MAX_REVIEW_MARKERS {
        return Err(InterchangeError::InvalidRationalTime(format!(
            "Frame.io V4 comment count exceeds limit {MAX_REVIEW_MARKERS}"
        )));
    }
    let mut records = Vec::with_capacity(payload.data.len());
    for item in payload.data {
        let rec = ReviewMarkerRecord {
            id: item.id.clone(),
            name: format!("FIO-{}", item.id),
            comment: item.text,
            color: normalize_marker_color(&item.color),
            start_frame: item.timestamp_frames,
            duration_frames: item.duration_frames,
            rate: item.fps,
            author: item.owner_name,
            resolved: item.completed,
            annotation_points: item.annotation_points,
        };
        rec.validate()?;
        records.push(rec);
    }
    Ok(records)
}

fn normalize_marker_color(color: &str) -> String {
    match color.trim().to_ascii_uppercase().as_str() {
        "RED" | "GREEN" | "BLUE" | "YELLOW" | "CYAN" | "MAGENTA" | "ORANGE" | "PURPLE"
        | "WHITE" => color.trim().to_ascii_uppercase(),
        _ => "ORANGE".into(),
    }
}
