// SPDX-License-Identifier: Apache-2.0

//! Loro 1.0 CRDT-backed live review branch document supporting frame-accurate
//! timestamped review comments, conflict-free resolution state, and binary delta sync.

use std::sync::atomic::{AtomicU64, Ordering};

use loro::{ExportMode, LoroDoc, LoroMap, LoroValue, VersionVector};
use serde::{Deserialize, Serialize};

use crate::{CollabError, CollabResult};

const BRANCH_META_CONTAINER: &str = "review_branch_meta";
const COMMENTS_CONTAINER: &str = "review_comments";
const DEFAULT_BRANCH_NAME: &str = "main";

/// Owned, FFI/FRB-safe representation of a frame-accurate review comment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewCommentDto {
    /// Stable CRDT-unique review comment identifier.
    pub id: String,
    /// Frame-accurate timeline timestamp in milliseconds.
    pub timeline_ms: u64,
    /// Reviewer display name or handle (always non-empty).
    pub author: String,
    /// Review feedback text (always non-empty).
    pub body: String,
    /// Whether this review comment thread has been marked resolved.
    pub resolved: bool,
    /// Review branch name this comment belongs to.
    pub branch_name: String,
}

/// Deterministic materialized snapshot of a live review branch document.
///
/// Two peers that have exchanged the same binary CRDT deltas are guaranteed to
/// converge to equal [`ReviewBranchSnapshot`] values and byte-identical JSON.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewBranchSnapshot {
    /// Active branch name recorded in the document metadata.
    pub branch_name: String,
    /// All review comments sorted deterministically by `(timeline_ms, id)`.
    pub comments: Vec<ReviewCommentDto>,
}

/// Loro 1.0 CRDT-backed review branch document for offline-first collaborative review.
pub struct ReviewBranchDoc {
    doc: LoroDoc,
    comment_seq: AtomicU64,
}

impl std::fmt::Debug for ReviewBranchDoc {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReviewBranchDoc")
            .field("peer_id", &self.doc.peer_id())
            .field("branch_name", &self.branch_name())
            .finish()
    }
}

impl ReviewBranchDoc {
    /// Creates a new review branch document with a random peer ID.
    pub fn new(branch_name: &str) -> CollabResult<Self> {
        let normalized = validate_non_empty("branch_name", branch_name)?;
        let doc = LoroDoc::new();
        Self::init_with_branch(doc, &normalized)
    }

    /// Creates a new review branch document with an explicit deterministic peer ID.
    pub fn with_peer_id(peer_id: u64, branch_name: &str) -> CollabResult<Self> {
        let normalized = validate_non_empty("branch_name", branch_name)?;
        let doc = LoroDoc::new();
        doc.set_peer_id(peer_id)?;
        Self::init_with_branch(doc, &normalized)
    }

    /// Reconstructs a review branch document from an exported Loro binary snapshot.
    ///
    /// Fails closed on empty or corrupt binary payloads.
    pub fn from_snapshot(bytes: &[u8]) -> CollabResult<Self> {
        if bytes.is_empty() {
            return Err(CollabError::InvalidPayload(
                "review branch snapshot cannot be empty".to_owned(),
            ));
        }
        let doc = LoroDoc::from_snapshot(bytes)
            .map_err(|err| CollabError::InvalidPayload(err.to_string()))?;
        let _ = doc.get_map(BRANCH_META_CONTAINER);
        let _ = doc.get_map(COMMENTS_CONTAINER);
        Ok(Self {
            doc,
            comment_seq: AtomicU64::new(0),
        })
    }

    /// Reconstructs a review branch document from a snapshot with an explicit peer ID.
    pub fn from_snapshot_with_peer_id(peer_id: u64, bytes: &[u8]) -> CollabResult<Self> {
        let doc = Self::from_snapshot(bytes)?;
        doc.doc.set_peer_id(peer_id)?;
        Ok(doc)
    }

    fn init_with_branch(doc: LoroDoc, branch_name: &str) -> CollabResult<Self> {
        let meta = doc.get_map(BRANCH_META_CONTAINER);
        meta.insert("branch_name", branch_name)?;
        let _ = doc.get_map(COMMENTS_CONTAINER);
        doc.commit();
        Ok(Self {
            doc,
            comment_seq: AtomicU64::new(0),
        })
    }

    fn meta_map(&self) -> LoroMap {
        self.doc.get_map(BRANCH_META_CONTAINER)
    }

    fn comments_map(&self) -> LoroMap {
        self.doc.get_map(COMMENTS_CONTAINER)
    }

    /// Returns the numeric Loro peer ID of this replica.
    #[must_use]
    pub fn peer_id(&self) -> u64 {
        self.doc.peer_id()
    }

    /// Returns the document's active branch name.
    #[must_use]
    pub fn branch_name(&self) -> String {
        let val = self.meta_map().get_deep_value();
        map_get_str(&val, "branch_name").unwrap_or_else(|| DEFAULT_BRANCH_NAME.to_owned())
    }

    /// Adds a frame-accurate review comment on the document's active branch.
    ///
    /// Fails closed if `author` or `body` is empty or whitespace-only.
    pub fn add_comment(
        &self,
        timeline_ms: u64,
        author: &str,
        body: &str,
    ) -> CollabResult<String> {
        let branch = self.branch_name();
        self.add_comment_on_branch(&branch, timeline_ms, author, body)
    }

    /// Adds a frame-accurate review comment targeting an explicit `branch_name`.
    ///
    /// Fails closed if `branch_name`, `author`, or `body` is empty or whitespace-only,
    /// or if `timeline_ms` exceeds `i64::MAX`.
    pub fn add_comment_on_branch(
        &self,
        branch_name: &str,
        timeline_ms: u64,
        author: &str,
        body: &str,
    ) -> CollabResult<String> {
        let norm_branch = validate_non_empty("branch_name", branch_name)?;
        let norm_author = validate_non_empty("author", author)?;
        let norm_body = validate_non_empty("body", body)?;
        let ts_i64 = i64::try_from(timeline_ms).map_err(|_| {
            CollabError::InvalidOperation("timeline_ms exceeds supported i64 range".to_owned())
        })?;

        let seq = self.comment_seq.fetch_add(1, Ordering::Relaxed);
        let peer = self.doc.peer_id();
        let vv_counter = self.doc.oplog_vv().get(&peer).copied().unwrap_or(0);
        let comment_id = format!("rc:{peer}:{vv_counter}:{seq}");

        let comments = self.comments_map();
        let entry = comments.ensure_mergeable_map(&comment_id)?;
        entry.insert("id", comment_id.as_str())?;
        entry.insert("timeline_ms", ts_i64)?;
        entry.insert("author", norm_author.as_str())?;
        entry.insert("body", norm_body.as_str())?;
        entry.insert("resolved", false)?;
        entry.insert("branch_name", norm_branch.as_str())?;
        self.doc.commit();
        Ok(comment_id)
    }

    /// Marks an existing review comment as resolved or unresolved.
    pub fn set_resolved(&self, comment_id: &str, resolved: bool) -> CollabResult<()> {
        let norm_id = validate_non_empty("comment_id", comment_id)?;
        if !self.has_comment(&norm_id) {
            return Err(CollabError::NodeNotFound(norm_id));
        }
        let comments = self.comments_map();
        let entry = comments.ensure_mergeable_map(&norm_id)?;
        entry.insert("resolved", resolved)?;
        self.doc.commit();
        Ok(())
    }

    /// Updates the body text of an existing review comment.
    ///
    /// Fails closed if `new_body` is empty/whitespace-only or `comment_id` does not exist.
    pub fn update_comment_body(&self, comment_id: &str, new_body: &str) -> CollabResult<()> {
        let norm_id = validate_non_empty("comment_id", comment_id)?;
        let norm_body = validate_non_empty("body", new_body)?;
        if !self.has_comment(&norm_id) {
            return Err(CollabError::NodeNotFound(norm_id));
        }
        let comments = self.comments_map();
        let entry = comments.ensure_mergeable_map(&norm_id)?;
        entry.insert("body", norm_body.as_str())?;
        self.doc.commit();
        Ok(())
    }

    /// Returns all review comments sorted deterministically by `(timeline_ms, id)`.
    #[must_use]
    pub fn list_comments(&self) -> Vec<ReviewCommentDto> {
        let val = self.comments_map().get_deep_value();
        let LoroValue::Map(map) = val else {
            return Vec::new();
        };

        let mut comments = Vec::with_capacity(map.len());
        for (key, entry) in map.iter() {
            let id = map_get_str(entry, "id").unwrap_or_else(|| key.clone());
            let timeline_ms = map_get_i64(entry, "timeline_ms")
                .and_then(|v| u64::try_from(v).ok())
                .unwrap_or(0);
            let author = map_get_str(entry, "author").unwrap_or_default();
            let body = map_get_str(entry, "body").unwrap_or_default();
            let resolved = map_get_bool(entry, "resolved").unwrap_or(false);
            let branch_name = map_get_str(entry, "branch_name")
                .unwrap_or_else(|| self.branch_name());
            comments.push(ReviewCommentDto {
                id,
                timeline_ms,
                author,
                body,
                resolved,
                branch_name,
            });
        }
        comments.sort_by(|a, b| a.timeline_ms.cmp(&b.timeline_ms).then(a.id.cmp(&b.id)));
        comments
    }

    /// Materializes the complete deterministic review branch snapshot.
    #[must_use]
    pub fn snapshot(&self) -> ReviewBranchSnapshot {
        ReviewBranchSnapshot {
            branch_name: self.branch_name(),
            comments: self.list_comments(),
        }
    }

    /// Returns the current Loro CRDT [`VersionVector`] of this document.
    #[must_use]
    pub fn version_vector(&self) -> VersionVector {
        self.doc.commit();
        self.doc.oplog_vv()
    }

    /// Exports a full self-contained binary CRDT snapshot of the review branch.
    #[must_use]
    pub fn export_snapshot(&self) -> Vec<u8> {
        self.doc.commit();
        self.doc
            .export(ExportMode::Snapshot)
            .expect("exporting snapshot from valid in-memory LoroDoc must succeed")
    }

    /// Exports compact binary CRDT delta updates since `since`.
    #[must_use]
    pub fn export_delta(&self, since: &VersionVector) -> Vec<u8> {
        self.doc.commit();
        self.doc
            .export(ExportMode::updates(since))
            .expect("exporting delta updates from valid in-memory LoroDoc must succeed")
    }

    /// Imports a binary CRDT delta (or snapshot) exported by another peer.
    ///
    /// Fails closed on empty or corrupt binary payloads without mutating state.
    pub fn import_delta(&self, bytes: &[u8]) -> CollabResult<()> {
        if bytes.is_empty() {
            return Err(CollabError::InvalidPayload(
                "review branch delta cannot be empty".to_owned(),
            ));
        }
        self.doc
            .import(bytes)
            .map_err(|err| CollabError::InvalidPayload(err.to_string()))?;
        Ok(())
    }

    fn has_comment(&self, comment_id: &str) -> bool {
        let val = self.comments_map().get_deep_value();
        matches!(val, LoroValue::Map(map) if map.contains_key(comment_id))
    }
}

fn validate_non_empty(field: &str, value: &str) -> CollabResult<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(CollabError::InvalidOperation(format!(
            "{field} must not be empty"
        )));
    }
    Ok(trimmed.to_owned())
}

fn map_get_str(val: &LoroValue, key: &str) -> Option<String> {
    let LoroValue::Map(map) = val else {
        return None;
    };
    match map.get(key) {
        Some(LoroValue::String(s)) => Some(s.to_string()),
        _ => None,
    }
}

fn map_get_i64(val: &LoroValue, key: &str) -> Option<i64> {
    let LoroValue::Map(map) = val else {
        return None;
    };
    match map.get(key) {
        Some(LoroValue::I64(n)) => Some(*n),
        _ => None,
    }
}

fn map_get_bool(val: &LoroValue, key: &str) -> Option<bool> {
    let LoroValue::Map(map) = val else {
        return None;
    };
    match map.get(key) {
        Some(LoroValue::Bool(b)) => Some(*b),
        _ => None,
    }
}
