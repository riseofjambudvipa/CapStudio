// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Offline-First CRDT Collaborative Timeline Core
// Module:      crates/capstudio-collab/src/lib.rs
// Purpose:     Public API and owned, FFI/FRB-safe DTOs wrapping Loro CRDT
//              containers for conflict-free multi-peer timeline editing.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web (WASM)
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

#![deny(clippy::all)]
#![deny(missing_docs)]

//! Offline-first CRDT collaborative timeline core for CapStudio.
//!
//! Wraps [`loro::LoroDoc`] and [`loro::LoroTree`] behind owned, FFI/FRB-safe
//! data transfer objects so multiple offline peers can concurrently insert,
//! trim, move, nest, and delete tracks, clips, compound clips, keyframes, and
//! markers and converge to byte-identical state upon exchanging deltas.

/// Typed error definitions for collaborative timeline operations.
pub mod error;

mod materialize;

/// Loro 1.0 CRDT-backed live review branch and frame-accurate comment sync.
pub mod review_branch;

/// Loro 1.0 CRDT frame-accurate review sync with RDP spatial annotations.
pub mod review_sync;

/// Loro-backed collaborative timeline document implementation.
pub mod timeline_doc;

use serde::{Deserialize, Serialize};

pub use error::{CollabError, CollabResult};
pub use loro::VersionVector;
pub use review_branch::{ReviewBranchDoc, ReviewBranchSnapshot, ReviewCommentDto};
pub use review_sync::{
    NormalizedPoint, RationalFrameTime, ReviewSyncDoc, ReviewSyncSnapshot, ReviewThreadDto,
    ReviewThreadStatus, SpatialAnnotation, rdp_simplify_polyline,
};
pub use timeline_doc::CollabTimelineDoc;

/// Owned, FFI/FRB-safe representation of a single keyframe on a clip property.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CollabKeyframeDto {
    /// Animatable property name (e.g., `"opacity"`, `"scale_x"`, `"volume"`).
    pub property: String,
    /// Timestamp relative to clip start in microseconds.
    pub time_us: i64,
    /// Scalar keyframe value (always finite).
    pub value: f64,
    /// Interpolation curve identifier (e.g., `"linear"`, `"ease_in_out"`).
    pub easing: String,
}

/// Owned, FFI/FRB-safe representation of a timeline clip or nested compound clip.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CollabClipDto {
    /// Stable CRDT node identifier (`"{peer}:{counter}"`).
    pub id: String,
    /// Parent track or compound clip identifier.
    pub parent_id: String,
    /// Display label for the clip.
    pub label: String,
    /// Referenced media asset identifier (empty for pure compound clips).
    pub asset_id: String,
    /// Whether this node is a nested compound clip container.
    pub is_compound: bool,
    /// Timeline start position in microseconds.
    pub start_us: i64,
    /// Media source in-point in microseconds.
    pub source_in_us: i64,
    /// Clip duration in microseconds (`> 0`).
    pub duration_us: i64,
    /// Deterministically sorted keyframes attached to this clip.
    pub keyframes: Vec<CollabKeyframeDto>,
    /// Ordered child clips when `is_compound` is `true`.
    pub children: Vec<CollabClipDto>,
}

/// Owned, FFI/FRB-safe representation of a timeline track and its ordered clips.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CollabTrackDto {
    /// Stable CRDT node identifier (`"{peer}:{counter}"`).
    pub id: String,
    /// Display name of the track.
    pub name: String,
    /// Track category (e.g., `"video"`, `"audio"`, `"subtitle"`, `"overlay"`).
    pub kind: String,
    /// Whether playback is muted for this track.
    pub muted: bool,
    /// Whether editing is locked for this track.
    pub locked: bool,
    /// Ordered clips (and nested compound clips) belonging to this track.
    pub clips: Vec<CollabClipDto>,
}

/// Owned, FFI/FRB-safe representation of a timeline marker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollabMarkerDto {
    /// Globally unique marker identifier.
    pub id: String,
    /// Timeline position in microseconds.
    pub time_us: i64,
    /// Short marker title.
    pub label: String,
    /// Hex or named marker color tag.
    pub color: String,
    /// Optional reviewer or editor note.
    pub comment: String,
}

/// Deterministic materialized view of the entire collaborative timeline.
///
/// Two peers that have imported the same set of CRDT updates are guaranteed to
/// produce equal [`CollabSnapshot`] values and byte-identical JSON encodings.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CollabSnapshot {
    /// Tracks in deterministic CRDT fractional-index order.
    pub tracks: Vec<CollabTrackDto>,
    /// Timeline markers sorted deterministically by `(time_us, id)`.
    pub markers: Vec<CollabMarkerDto>,
}
