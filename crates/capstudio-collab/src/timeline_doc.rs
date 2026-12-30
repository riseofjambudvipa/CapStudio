// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Offline-First CRDT Collaborative Timeline Core
// Module:      crates/capstudio-collab/src/timeline_doc.rs
// Purpose:     LoroDoc + LoroTree wrapper providing conflict-free offline
//              timeline mutations, binary delta/snapshot sync, and deterministic
//              materialization into owned FFI/FRB-safe DTOs.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

//! Collaborative CRDT timeline document backed by [`loro::LoroDoc`].

use std::sync::atomic::AtomicU64;

use loro::{ExportMode, LoroDoc, LoroMap, LoroTree, TreeParentId, VersionVector};

use crate::materialize::{
    NODE_TYPE_CLIP, NODE_TYPE_COMPOUND, NODE_TYPE_TRACK, materialize_markers,
    materialize_track,
};
use crate::{CollabError, CollabResult, CollabSnapshot};

const TREE_CONTAINER: &str = "timeline_tree";
const MARKERS_CONTAINER: &str = "markers";

/// Offline-first collaborative timeline document wrapping a [`LoroDoc`].
///
/// Tracks, clips, and nested compound clips live in a fractional-indexed
/// [`LoroTree`], while per-clip keyframes and global timeline markers live in
/// [`LoroMap`] containers for conflict-free concurrent edits.
pub struct CollabTimelineDoc {
    doc: LoroDoc,
    marker_seq: AtomicU64,
}

impl std::fmt::Debug for CollabTimelineDoc {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CollabTimelineDoc")
            .field("peer_id", &self.doc.peer_id())
            .finish()
    }
}

impl Default for CollabTimelineDoc {
    fn default() -> Self {
        Self::new()
    }
}

impl CollabTimelineDoc {
    /// Creates a new empty collaborative timeline document with a random peer ID.
    #[must_use]
    pub fn new() -> Self {
        let doc = LoroDoc::new();
        Self::init_doc(doc)
    }

    /// Creates a new empty collaborative timeline document with an explicit peer ID.
    pub fn with_peer_id(peer_id: u64) -> CollabResult<Self> {
        let doc = LoroDoc::new();
        doc.set_peer_id(peer_id)?;
        Ok(Self::init_doc(doc))
    }

    /// Reconstructs a collaborative timeline document from an exported binary snapshot.
    pub fn from_snapshot(bytes: &[u8]) -> CollabResult<Self> {
        const MAX_CRDT_PAYLOAD_BYTES: usize = 16 * 1024 * 1024;
        if bytes.is_empty() || bytes.len() > MAX_CRDT_PAYLOAD_BYTES {
            return Err(CollabError::InvalidPayload(
                "snapshot payload must be non-empty and <= 16 MiB".to_owned(),
            ));
        }
        let doc = LoroDoc::from_snapshot(bytes)
            .map_err(|err| CollabError::InvalidPayload(err.to_string()))?;
        Ok(Self::init_doc(doc))
    }

    fn init_doc(doc: LoroDoc) -> Self {
        let tree = doc.get_tree(TREE_CONTAINER);
        tree.enable_fractional_index(0);
        let _ = doc.get_map(MARKERS_CONTAINER);
        Self {
            doc,
            marker_seq: AtomicU64::new(0),
        }
    }

    fn tree(&self) -> LoroTree {
        let tree = self.doc.get_tree(TREE_CONTAINER);
        tree.enable_fractional_index(0);
        tree
    }

    fn markers_map(&self) -> LoroMap {
        self.doc.get_map(MARKERS_CONTAINER)
    }

    /// Returns the numeric CRDT peer identifier for this local replica.
    #[must_use]
    pub fn peer_id(&self) -> u64 {
        self.doc.peer_id()
    }

    /// Appends a new top-level track and returns its stable CRDT node ID.
    pub fn add_track(&self, name: &str, kind: &str) -> CollabResult<String> {
        let tree = self.tree();
        let node_id = tree.create(TreeParentId::Root)?;
        let meta = tree.get_meta(node_id)?;
        meta.insert("node_type", NODE_TYPE_TRACK)?;
        meta.insert("name", name)?;
        meta.insert("track_kind", kind)?;
        meta.insert("muted", false)?;
        meta.insert("locked", false)?;
        self.doc.commit();
        Ok(node_id.to_string())
    }

    /// Reorders an existing track to `new_index` among root tracks.
    pub fn reorder_track(&self, track_id: &str, new_index: usize) -> CollabResult<()> {
        let tree = self.tree();
        let node_id = self.resolve_live_node(&tree, track_id)?;
        if self.node_type(&tree, node_id).as_deref() != Some(NODE_TYPE_TRACK) {
            return Err(CollabError::InvalidOperation(format!(
                "node '{track_id}' is not a track"
            )));
        }
        let root_count = tree.roots().len();
        let clamped_index = new_index.min(root_count.saturating_sub(1));
        tree.mov_to(node_id, TreeParentId::Root, clamped_index)?;
        self.doc.commit();
        Ok(())
    }

    /// Updates mute and lock flags on an existing track.
    pub fn set_track_flags(&self, track_id: &str, muted: bool, locked: bool) -> CollabResult<()> {
        let tree = self.tree();
        let node_id = self.resolve_live_node(&tree, track_id)?;
        let meta = tree.get_meta(node_id)?;
        meta.insert("muted", muted)?;
        meta.insert("locked", locked)?;
        self.doc.commit();
        Ok(())
    }

    /// Deletes a track (and its descendant clips) from the timeline tree.
    pub fn delete_track(&self, track_id: &str) -> CollabResult<()> {
        let tree = self.tree();
        let node_id = self.resolve_live_node(&tree, track_id)?;
        tree.delete(node_id)?;
        self.doc.commit();
        Ok(())
    }

    /// Inserts a clip under a track or compound clip and returns its stable CRDT node ID.
    pub fn insert_clip(
        &self,
        parent_id: &str,
        label: &str,
        asset_id: &str,
        start_us: i64,
        source_in_us: i64,
        duration_us: i64,
    ) -> CollabResult<String> {
        self.insert_clip_inner(
            parent_id,
            NODE_TYPE_CLIP,
            label,
            asset_id,
            start_us,
            source_in_us,
            duration_us,
        )
    }

    /// Inserts a nested compound clip container under a track or another compound clip.
    pub fn insert_compound_clip(
        &self,
        parent_id: &str,
        label: &str,
        start_us: i64,
        duration_us: i64,
    ) -> CollabResult<String> {
        self.insert_clip_inner(
            parent_id,
            NODE_TYPE_COMPOUND,
            label,
            "",
            start_us,
            0,
            duration_us,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn insert_clip_inner(
        &self,
        parent_id: &str,
        node_type: &str,
        label: &str,
        asset_id: &str,
        start_us: i64,
        source_in_us: i64,
        duration_us: i64,
    ) -> CollabResult<String> {
        validate_clip_timing(start_us, source_in_us, duration_us)?;
        let tree = self.tree();
        let parent_node = self.resolve_clip_parent(&tree, parent_id)?;
        let clip_node = tree.create(TreeParentId::Node(parent_node))?;
        let meta = tree.get_meta(clip_node)?;
        meta.insert("node_type", node_type)?;
        meta.insert("label", label)?;
        meta.insert("asset_id", asset_id)?;
        meta.insert("start_us", start_us)?;
        meta.insert("source_in_us", source_in_us)?;
        meta.insert("duration_us", duration_us)?;
        self.doc.commit();
        Ok(clip_node.to_string())
    }

    /// Trims a clip's timeline start, media source in-point, and duration.
    pub fn trim_clip(
        &self,
        clip_id: &str,
        start_us: i64,
        source_in_us: i64,
        duration_us: i64,
    ) -> CollabResult<()> {
        validate_clip_timing(start_us, source_in_us, duration_us)?;
        let tree = self.tree();
        let clip_node = self.resolve_live_clip(&tree, clip_id)?;
        let meta = tree.get_meta(clip_node)?;
        meta.insert("start_us", start_us)?;
        meta.insert("source_in_us", source_in_us)?;
        meta.insert("duration_us", duration_us)?;
        self.doc.commit();
        Ok(())
    }

    /// Moves a clip (or compound clip) to another track or compound clip, optionally updating its start time.
    pub fn move_clip(
        &self,
        clip_id: &str,
        target_parent_id: &str,
        new_start_us: Option<i64>,
    ) -> CollabResult<()> {
        if let Some(start) = new_start_us
            && start < 0
        {
            return Err(CollabError::InvalidOperation(
                "clip start_us must be non-negative".to_owned(),
            ));
        }
        let tree = self.tree();
        let clip_node = self.resolve_live_clip(&tree, clip_id)?;
        let target_parent = self.resolve_clip_parent(&tree, target_parent_id)?;
        tree.mov(clip_node, TreeParentId::Node(target_parent))?;
        if let Some(start) = new_start_us {
            let meta = tree.get_meta(clip_node)?;
            meta.insert("start_us", start)?;
        }
        self.doc.commit();
        Ok(())
    }

    /// Deletes a clip (and any nested children if compound) from the timeline tree.
    pub fn delete_clip(&self, clip_id: &str) -> CollabResult<()> {
        let tree = self.tree();
        let clip_node = self.resolve_live_clip(&tree, clip_id)?;
        tree.delete(clip_node)?;
        self.doc.commit();
        Ok(())
    }

    /// Sets or updates a keyframe on a clip property at `time_us`.
    pub fn set_keyframe(
        &self,
        clip_id: &str,
        property: &str,
        time_us: i64,
        value: f64,
        easing: &str,
    ) -> CollabResult<()> {
        if property.is_empty() || time_us < 0 || !value.is_finite() {
            return Err(CollabError::InvalidOperation(
                "keyframe requires non-empty property, non-negative time_us, and finite value"
                    .to_owned(),
            ));
        }
        let tree = self.tree();
        let clip_node = self.resolve_live_clip(&tree, clip_id)?;
        let meta = tree.get_meta(clip_node)?;
        let kf_map = meta.ensure_mergeable_map("keyframes")?;
        let key = format!("{property}:{time_us}");
        let entry = kf_map.ensure_mergeable_map(&key)?;
        entry.insert("property", property)?;
        entry.insert("time_us", time_us)?;
        entry.insert("value", value)?;
        entry.insert("easing", easing)?;
        self.doc.commit();
        Ok(())
    }

    /// Removes a keyframe on a clip property at `time_us`.
    pub fn remove_keyframe(&self, clip_id: &str, property: &str, time_us: i64) -> CollabResult<()> {
        let tree = self.tree();
        let clip_node = self.resolve_live_clip(&tree, clip_id)?;
        let meta = tree.get_meta(clip_node)?;
        let kf_map = meta.ensure_mergeable_map("keyframes")?;
        let key = format!("{property}:{time_us}");
        kf_map.delete(&key)?;
        self.doc.commit();
        Ok(())
    }

    /// Exports a full self-contained binary CRDT snapshot of the timeline.
    #[must_use]
    pub fn export_snapshot(&self) -> Vec<u8> {
        self.doc.commit();
        self.doc
            .export(ExportMode::Snapshot)
            .unwrap_or_default()
    }

    /// Exports only the binary CRDT updates that occurred after `since`.
    #[must_use]
    pub fn export_delta_since(&self, since: &VersionVector) -> Vec<u8> {
        self.doc.commit();
        self.doc
            .export(ExportMode::updates(since))
            .unwrap_or_default()
    }

    /// Imports a binary snapshot or delta update exported by another peer.
    pub fn import_bytes(&self, bytes: &[u8]) -> CollabResult<()> {
        const MAX_CRDT_PAYLOAD_BYTES: usize = 16 * 1024 * 1024;
        if bytes.is_empty() || bytes.len() > MAX_CRDT_PAYLOAD_BYTES {
            return Err(CollabError::InvalidPayload(
                "delta/snapshot payload must be non-empty and <= 16 MiB".to_owned(),
            ));
        }
        self.doc
            .import(bytes)
            .map_err(|err| CollabError::InvalidPayload(err.to_string()))?;
        Ok(())
    }

    /// Returns the current CRDT [`VersionVector`] of this document.
    #[must_use]
    pub fn version_vector(&self) -> VersionVector {
        self.doc.commit();
        self.doc.oplog_vv()
    }

    /// Materializes the current CRDT state into a deterministic, owned [`CollabSnapshot`].
    #[must_use]
    pub fn materialized_state(&self) -> CollabSnapshot {
        let tree = self.tree();
        let mut tracks = Vec::new();

        for root_id in tree.roots() {
            if tree.is_node_deleted(&root_id).unwrap_or(true) {
                continue;
            }
            if let Some(track) = materialize_track(&tree, root_id) {
                tracks.push(track);
            }
        }

        let markers = materialize_markers(&self.markers_map());
        CollabSnapshot { tracks, markers }
    }

}

#[path = "timeline_doc_helpers.rs"]
mod timeline_doc_helpers;
use timeline_doc_helpers::validate_clip_timing;
