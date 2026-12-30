// SPDX-License-Identifier: Apache-2.0

//! Frame-accurate Loro 1.0 CRDT collaborative review sync (`M38.1`).
//!
//! Stores `RationalFrameTime`-keyed review threads, Ramer-Douglas-Peucker (RDP)
//! simplified normalized `[0, 1]^2` spatial vector annotations, and deterministic
//! MCP resolution receipts across offline-first peers.

use std::sync::atomic::{AtomicU64, Ordering};

use loro::{ExportMode, LoroDoc, LoroMap, LoroValue, VersionVector};
use serde::{Deserialize, Serialize};

use crate::{CollabError, CollabResult};

const SYNC_META_CONTAINER: &str = "review_sync_meta";
const THREADS_CONTAINER: &str = "review_sync_threads";
const DEFAULT_SYNC_BRANCH: &str = "main";
const MAX_ANNOTATION_POINTS: usize = 4096;
const MAX_ANNOTATIONS_PER_THREAD: usize = 128;
const MAX_CRDT_PAYLOAD_BYTES: usize = 16 * 1024 * 1024;

/// Exact frame-accurate rational timeline timestamp.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RationalFrameTime {
    /// Frame index in rational units (must be >= 0).
    pub value: i64,
    /// Frame rate in frames per second (must be finite and > 0.0).
    pub rate: f64,
}

impl RationalFrameTime {
    /// Validates rational frame time invariants.
    pub fn validate(&self) -> CollabResult<()> {
        if self.value < 0 {
            return Err(CollabError::InvalidOperation(
                "frame_time.value must be >= 0".into(),
            ));
        }
        if !self.rate.is_finite() || self.rate <= 0.0 || self.rate > 1000.0 {
            return Err(CollabError::InvalidOperation(
                "frame_time.rate must be finite in (0, 1000]".into(),
            ));
        }
        Ok(())
    }

    /// Converts to deterministic nanoseconds for total ordering.
    #[must_use]
    pub fn to_nanos(&self) -> i128 {
        if self.rate <= 0.0 || !self.rate.is_finite() {
            return 0;
        }
        let secs = (self.value as f64) / self.rate;
        (secs * 1_000_000_000.0).round() as i128
    }
}

/// Normalized `[0.0, 1.0]^2` spatial annotation coordinate.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct NormalizedPoint {
    /// Horizontal normalized coordinate in `[0.0, 1.0]`.
    pub x: f64,
    /// Vertical normalized coordinate in `[0.0, 1.0]`.
    pub y: f64,
}

impl NormalizedPoint {
    /// Validates finite `[0.0, 1.0]` coordinate bounds.
    pub fn validate(&self) -> CollabResult<()> {
        if !self.x.is_finite()
            || !self.y.is_finite()
            || !(0.0..=1.0).contains(&self.x)
            || !(0.0..=1.0).contains(&self.y)
        {
            return Err(CollabError::InvalidOperation(
                "annotation point coordinates must be finite within [0.0, 1.0]".into(),
            ));
        }
        Ok(())
    }
}

/// Spatial vector annotation stroke attached to a review thread.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpatialAnnotation {
    /// Unique annotation identifier within the thread.
    pub id: String,
    /// Hex color string (`#RRGGBB`).
    pub color_hex: String,
    /// Stroke width in normalized canvas units `(0.0, 0.2]`.
    pub stroke_width: f64,
    /// RDP-simplified normalized `[0, 1]^2` polyline points.
    pub points: Vec<NormalizedPoint>,
}

/// Lifecycle state of a frame-accurate review thread.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewThreadStatus {
    /// Unresolved review comment awaiting edit action.
    Open,
    /// Patch proposed and under verification.
    InReview,
    /// Resolved with verified edit receipt.
    Resolved,
}

/// Owned, FFI-safe representation of a frame-accurate review thread.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReviewThreadDto {
    /// Stable CRDT-unique thread identifier.
    pub id: String,
    /// Reviewer name or handle.
    pub author: String,
    /// Review comment text.
    pub body: String,
    /// Frame-accurate rational timestamp.
    pub frame_time: RationalFrameTime,
    /// Current lifecycle status.
    pub status: ReviewThreadStatus,
    /// Branch name associated with this review thread.
    pub branch_name: String,
    /// Simplified spatial vector annotations.
    pub annotations: Vec<SpatialAnnotation>,
    /// Optional deterministic MCP resolution receipt identifier.
    pub patch_receipt: Option<String>,
}

/// Deterministic materialized snapshot of all review threads in a sync session.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ReviewSyncSnapshot {
    /// Active review branch name.
    pub branch_name: String,
    /// Threads sorted deterministically by `(frame_time.to_nanos(), id)`.
    pub threads: Vec<ReviewThreadDto>,
}

/// Simplifies a normalized polyline using the Ramer-Douglas-Peucker (RDP) algorithm.
pub fn rdp_simplify_polyline(
    points: &[NormalizedPoint],
    epsilon: f64,
) -> CollabResult<Vec<NormalizedPoint>> {
    if points.is_empty() || points.len() > MAX_ANNOTATION_POINTS {
        return Err(CollabError::InvalidOperation(format!(
            "annotation point count must be in 1..={MAX_ANNOTATION_POINTS}"
        )));
    }
    if !epsilon.is_finite() || epsilon < 0.0 || epsilon > 1.0 {
        return Err(CollabError::InvalidOperation(
            "epsilon must be finite within [0.0, 1.0]".into(),
        ));
    }
    for pt in points {
        pt.validate()?;
    }
    if points.len() <= 2 || epsilon == 0.0 {
        return Ok(points.to_vec());
    }

    let mut keep = vec![false; points.len()];
    keep[0] = true;
    keep[points.len() - 1] = true;

    let mut stack = vec![(0usize, points.len() - 1)];
    while let Some((start, end)) = stack.pop() {
        if end <= start + 1 {
            continue;
        }
        let mut max_dist = 0.0_f64;
        let mut max_idx = start;
        for (i, pt) in points.iter().enumerate().take(end).skip(start + 1) {
            let d = perpendicular_distance(*pt, points[start], points[end]);
            if d > max_dist {
                max_dist = d;
                max_idx = i;
            }
        }
        if max_dist > epsilon {
            keep[max_idx] = true;
            stack.push((start, max_idx));
            stack.push((max_idx, end));
        }
    }

    Ok(points
        .iter()
        .enumerate()
        .filter_map(|(idx, pt)| if keep[idx] { Some(*pt) } else { None })
        .collect())
}

fn perpendicular_distance(
    p: NormalizedPoint,
    a: NormalizedPoint,
    b: NormalizedPoint,
) -> f64 {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let len_sq = dx * dx + dy * dy;
    if len_sq <= 1e-18 {
        return ((p.x - a.x).powi(2) + (p.y - a.y).powi(2)).sqrt();
    }
    ((dy * p.x - dx * p.y + b.x * a.y - b.y * a.x).abs()) / len_sq.sqrt()
}

/// Loro 1.0 CRDT-backed frame-accurate review sync document.
pub struct ReviewSyncDoc {
    doc: LoroDoc,
    seq: AtomicU64,
}

impl std::fmt::Debug for ReviewSyncDoc {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReviewSyncDoc")
            .field("peer_id", &self.doc.peer_id())
            .field("branch_name", &self.branch_name())
            .finish()
    }
}

impl ReviewSyncDoc {
    /// Creates a new review sync document with a deterministic peer ID.
    pub fn with_peer_id(peer_id: u64, branch_name: &str) -> CollabResult<Self> {
        let branch = validate_non_empty("branch_name", branch_name)?;
        let doc = LoroDoc::new();
        doc.set_peer_id(peer_id)?;
        let meta = doc.get_map(SYNC_META_CONTAINER);
        meta.insert("branch_name", branch)?;
        let _ = doc.get_map(THREADS_CONTAINER);
        doc.commit();
        Ok(Self {
            doc,
            seq: AtomicU64::new(0),
        })
    }

    /// Reconstructs a review sync document from an exported Loro binary snapshot.
    pub fn from_snapshot(bytes: &[u8]) -> CollabResult<Self> {
        if bytes.is_empty() || bytes.len() > MAX_CRDT_PAYLOAD_BYTES {
            return Err(CollabError::InvalidPayload(
                "review sync snapshot payload size out of bounds (1..=16 MiB)".into(),
            ));
        }
        let doc = LoroDoc::new();
        doc.import(bytes)
            .map_err(|err| CollabError::InvalidPayload(err.to_string()))?;
        let mut max_seq = 0u64;
        if let LoroValue::Map(entries) = doc.get_map(THREADS_CONTAINER).get_deep_value() {
            for key in entries.keys() {
                if let Some(n) = key.rsplit('_').next().and_then(|s| s.parse::<u64>().ok()) {
                    max_seq = max_seq.max(n);
                }
            }
        }
        let vv_sum: u64 = doc.oplog_vv().values().fold(0u64, |acc, c| acc.saturating_add(u64::from((*c).max(0) as u32)));
        Ok(Self { doc, seq: AtomicU64::new(max_seq.max(vv_sum)) })
    }

    /// Returns the active review branch name.
    #[must_use]
    pub fn branch_name(&self) -> String {
        let meta = self.doc.get_map(SYNC_META_CONTAINER);
        match meta.get_deep_value() {
            LoroValue::Map(map) => map
                .get("branch_name")
                .and_then(|v| match v {
                    LoroValue::String(s) => Some(s.to_string()),
                    _ => None,
                })
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| DEFAULT_SYNC_BRANCH.to_string()),
            _ => DEFAULT_SYNC_BRANCH.to_string(),
        }
    }

    /// Returns the current Loro version vector for incremental sync.
    #[must_use]
    pub fn version_vector(&self) -> VersionVector {
        self.doc.oplog_vv()
    }

    /// Adds a frame-accurate review thread and returns its CRDT-unique ID.
    pub fn add_thread(
        &self,
        author: &str,
        body: &str,
        frame_time: RationalFrameTime,
    ) -> CollabResult<String> {
        let author = validate_non_empty("author", author)?;
        let body = validate_non_empty("body", body)?;
        frame_time.validate()?;
        let seq = self.seq.fetch_add(1, Ordering::Relaxed) + 1;
        let id = format!("rth_{}_{}", self.doc.peer_id(), seq);

        let dto = ReviewThreadDto {
            id: id.clone(),
            author,
            body,
            frame_time,
            status: ReviewThreadStatus::Open,
            branch_name: self.branch_name(),
            annotations: Vec::new(),
            patch_receipt: None,
        };
        self.write_thread(&dto)?;
        Ok(id)
    }

    /// Attaches an RDP-simplified spatial vector annotation to an existing thread.
    pub fn add_annotation(
        &self,
        thread_id: &str,
        color_hex: &str,
        stroke_width: f64,
        raw_points: &[NormalizedPoint],
        rdp_epsilon: f64,
    ) -> CollabResult<SpatialAnnotation> {
        let mut dto = self.read_thread(thread_id)?;
        if dto.annotations.len() >= MAX_ANNOTATIONS_PER_THREAD {
            return Err(CollabError::InvalidOperation("thread annotation limit reached".into()));
        }
        validate_hex_color(color_hex)?;
        if !stroke_width.is_finite() || stroke_width <= 0.0 || stroke_width > 0.2 {
            return Err(CollabError::InvalidOperation(
                "stroke_width must be finite in (0.0, 0.2]".into(),
            ));
        }
        let simplified = rdp_simplify_polyline(raw_points, rdp_epsilon)?;
        let ann_seq = self.seq.fetch_add(1, Ordering::Relaxed) + 1;
        let ann = SpatialAnnotation {
            id: format!("ann_{}_{}", self.doc.peer_id(), ann_seq),
            color_hex: color_hex.to_string(),
            stroke_width,
            points: simplified,
        };
        dto.annotations.push(ann.clone());
        self.write_thread(&dto)?;
        Ok(ann)
    }

    /// Resolves a review thread with a deterministic MCP patch receipt.
    pub fn resolve_thread_with_receipt(
        &self,
        thread_id: &str,
        patch_receipt: &str,
    ) -> CollabResult<()> {
        let receipt = validate_non_empty("patch_receipt", patch_receipt)?;
        let mut dto = self.read_thread(thread_id)?;
        dto.status = ReviewThreadStatus::Resolved;
        dto.patch_receipt = Some(receipt);
        self.write_thread(&dto)
    }

    /// Exports a full Loro binary snapshot.
    pub fn export_snapshot(&self) -> CollabResult<Vec<u8>> {
        self.doc
            .export(ExportMode::Snapshot)
            .map_err(|err| CollabError::InvalidPayload(err.to_string()))
    }

    /// Exports incremental binary CRDT updates since `since_vv`.
    pub fn export_updates_from(&self, since_vv: &VersionVector) -> CollabResult<Vec<u8>> {
        self.doc
            .export(ExportMode::updates(since_vv))
            .map_err(|err| CollabError::InvalidPayload(err.to_string()))
    }

    /// Imports binary CRDT updates or snapshots from a remote peer.
    pub fn import_bytes(&self, bytes: &[u8]) -> CollabResult<()> {
        if bytes.is_empty() || bytes.len() > MAX_CRDT_PAYLOAD_BYTES {
            return Err(CollabError::InvalidPayload(
                "review sync update payload size out of bounds (1..=16 MiB)".into(),
            ));
        }
        self.doc
            .import(bytes)
            .map_err(|err| CollabError::InvalidPayload(err.to_string()))?;
        Ok(())
    }

    /// Materializes a deterministic snapshot of all review threads.
    #[must_use]
    pub fn materialize(&self) -> ReviewSyncSnapshot {
        let mut threads = Vec::new();
        let container = self.doc.get_map(THREADS_CONTAINER);
        if let LoroValue::Map(entries) = container.get_deep_value() {
            for value in entries.values() {
                if let LoroValue::String(json) = value
                    && let Ok(dto) = serde_json::from_str::<ReviewThreadDto>(json.as_ref())
                    && validate_thread_dto(&dto).is_ok()
                {
                    threads.push(dto);
                }
            }
        }
        threads.sort_by(|a, b| {
            a.frame_time
                .to_nanos()
                .cmp(&b.frame_time.to_nanos())
                .then_with(|| a.id.cmp(&b.id))
        });
        ReviewSyncSnapshot {
            branch_name: self.branch_name(),
            threads,
        }
    }

    fn read_thread(&self, thread_id: &str) -> CollabResult<ReviewThreadDto> {
        let id = validate_non_empty("thread_id", thread_id)?;
        let container: LoroMap = self.doc.get_map(THREADS_CONTAINER);
        let raw = match container.get_deep_value() {
            LoroValue::Map(entries) => entries.get(id.as_str()).and_then(|v| match v {
                LoroValue::String(s) => Some(s.to_string()),
                _ => None,
            }),
            _ => None,
        };
        let json = raw.ok_or_else(|| CollabError::NodeNotFound(id))?;
        let dto: ReviewThreadDto = serde_json::from_str(&json).map_err(CollabError::Serialization)?;
        validate_thread_dto(&dto)?;
        Ok(dto)
    }

    fn write_thread(&self, dto: &ReviewThreadDto) -> CollabResult<()> {
        let json = serde_json::to_string(dto)?;
        let container = self.doc.get_map(THREADS_CONTAINER);
        container.insert(&dto.id, json)?;
        self.doc.commit();
        Ok(())
    }
}

fn validate_non_empty(field: &str, value: &str) -> CollabResult<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(CollabError::InvalidOperation(format!(
            "{field} cannot be empty"
        )));
    }
    Ok(trimmed.to_string())
}

fn validate_hex_color(hex: &str) -> CollabResult<()> {
    let bytes = hex.as_bytes();
    if bytes.len() != 7 || bytes[0] != b'#' || !bytes[1..].iter().all(|b| b.is_ascii_hexdigit()) {
        return Err(CollabError::InvalidOperation(
            "color_hex must be #RRGGBB".into(),
        ));
    }
    Ok(())
}

fn validate_thread_dto(dto: &ReviewThreadDto) -> CollabResult<()> {
    dto.frame_time.validate()?;
    if dto.annotations.len() > MAX_ANNOTATIONS_PER_THREAD {
        return Err(CollabError::InvalidPayload("peer thread exceeds annotation cap".into()));
    }
    for ann in &dto.annotations {
        validate_hex_color(&ann.color_hex)?;
        if !ann.stroke_width.is_finite() || ann.stroke_width <= 0.0 || ann.stroke_width > 0.2 {
            return Err(CollabError::InvalidPayload("peer annotation stroke_width invalid".into()));
        }
        if ann.points.len() > MAX_ANNOTATION_POINTS {
            return Err(CollabError::InvalidPayload("peer annotation exceeds point cap".into()));
        }
        for pt in &ann.points {
            pt.validate()?;
        }
    }
    Ok(())
}
