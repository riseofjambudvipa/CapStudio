// SPDX-License-Identifier: Apache-2.0

//! Marker mutations and node-resolution helpers for [`super::CollabTimelineDoc`].

use std::sync::atomic::Ordering;

use loro::{LoroTree, TreeID};

use super::CollabTimelineDoc;
use crate::materialize::{NODE_TYPE_CLIP, NODE_TYPE_COMPOUND, NODE_TYPE_TRACK, map_get_str};
use crate::{CollabError, CollabResult};

impl CollabTimelineDoc {
    /// Adds a timeline marker with a peer-unique generated ID and returns that ID.
    pub fn add_marker(
        &self,
        time_us: i64,
        label: &str,
        color: &str,
        comment: &str,
    ) -> CollabResult<String> {
        let seq = self.marker_seq.fetch_add(1, Ordering::Relaxed);
        let peer = self.doc.peer_id();
        let vv_counter = self.doc.oplog_vv().get(&peer).copied().unwrap_or(0);
        let marker_id = format!("m:{peer}:{vv_counter}:{seq}");
        self.add_marker_with_id(&marker_id, time_us, label, color, comment)
    }

    /// Adds or updates a timeline marker with an explicit caller-provided ID.
    pub fn add_marker_with_id(
        &self,
        marker_id: &str,
        time_us: i64,
        label: &str,
        color: &str,
        comment: &str,
    ) -> CollabResult<String> {
        if marker_id.is_empty() || time_us < 0 {
            return Err(CollabError::InvalidOperation(
                "marker requires non-empty id and non-negative time_us".to_owned(),
            ));
        }
        let markers = self.markers_map();
        let entry = markers.ensure_mergeable_map(marker_id)?;
        entry.insert("id", marker_id)?;
        entry.insert("time_us", time_us)?;
        entry.insert("label", label)?;
        entry.insert("color", color)?;
        entry.insert("comment", comment)?;
        self.doc.commit();
        Ok(marker_id.to_owned())
    }

    /// Deletes a timeline marker by ID.
    pub fn delete_marker(&self, marker_id: &str) -> CollabResult<()> {
        let markers = self.markers_map();
        markers.delete(marker_id)?;
        self.doc.commit();
        Ok(())
    }


    pub(super) fn resolve_live_node(&self, tree: &LoroTree, id_str: &str) -> CollabResult<TreeID> {
        let node_id = TreeID::try_from(id_str)
            .map_err(|_| CollabError::NodeNotFound(format!("invalid node id '{id_str}'")))?;
        if !tree.contains(node_id) || tree.is_node_deleted(&node_id).unwrap_or(true) {
            return Err(CollabError::NodeNotFound(id_str.to_owned()));
        }
        Ok(node_id)
    }

    pub(super) fn resolve_live_clip(&self, tree: &LoroTree, clip_id: &str) -> CollabResult<TreeID> {
        let node_id = self.resolve_live_node(tree, clip_id)?;
        match self.node_type(tree, node_id).as_deref() {
            Some(NODE_TYPE_CLIP | NODE_TYPE_COMPOUND) => Ok(node_id),
            _ => Err(CollabError::InvalidOperation(format!(
                "node '{clip_id}' is not a clip"
            ))),
        }
    }

    pub(super) fn resolve_clip_parent(&self, tree: &LoroTree, parent_id: &str) -> CollabResult<TreeID> {
        let node_id = self.resolve_live_node(tree, parent_id)?;
        match self.node_type(tree, node_id).as_deref() {
            Some(NODE_TYPE_TRACK | NODE_TYPE_COMPOUND) => Ok(node_id),
            _ => Err(CollabError::InvalidOperation(format!(
                "node '{parent_id}' cannot contain clips (must be a track or compound clip)"
            ))),
        }
    }

    pub(super) fn node_type(&self, tree: &LoroTree, node_id: TreeID) -> Option<String> {
        let meta = tree.get_meta(node_id).ok()?;
        let val = meta.get_deep_value();
        map_get_str(&val, "node_type")
    }
}

pub(super) fn validate_clip_timing(start_us: i64, source_in_us: i64, duration_us: i64) -> CollabResult<()> {
    if start_us < 0 || source_in_us < 0 || duration_us <= 0 {
        return Err(CollabError::InvalidOperation(
            "clip requires start_us >= 0, source_in_us >= 0, and duration_us > 0".to_owned(),
        ));
    }
    Ok(())
}
