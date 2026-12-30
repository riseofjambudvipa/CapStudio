// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Offline-First CRDT Collaborative Timeline Core
// Module:      crates/capstudio-collab/src/materialize.rs
// Purpose:     Deterministic materialization of LoroTree and LoroMap CRDT
//              containers into owned, FFI/FRB-safe timeline DTOs.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

//! Internal materialization helpers converting Loro containers into owned DTOs.

use loro::{LoroMap, LoroTree, LoroValue, TreeID, TreeParentId};

use crate::{CollabClipDto, CollabKeyframeDto, CollabMarkerDto, CollabTrackDto};

pub(crate) const NODE_TYPE_TRACK: &str = "track";
pub(crate) const NODE_TYPE_CLIP: &str = "clip";
pub(crate) const NODE_TYPE_COMPOUND: &str = "compound_clip";
const MAX_MATERIALIZE_DEPTH: usize = 32;

pub(crate) fn materialize_track(tree: &LoroTree, track_id: TreeID) -> Option<CollabTrackDto> {
    let meta = tree.get_meta(track_id).ok()?.get_deep_value();
    if map_get_str(&meta, "node_type").as_deref() != Some(NODE_TYPE_TRACK) {
        return None;
    }
    let track_id_str = track_id.to_string();
    let clips = tree
        .children(TreeParentId::Node(track_id))
        .unwrap_or_default()
        .into_iter()
        .filter(|child| !tree.is_node_deleted(child).unwrap_or(true))
        .filter_map(|child| materialize_clip(tree, child, &track_id_str, 0))
        .collect();

    Some(CollabTrackDto {
        id: track_id_str,
        name: map_get_str(&meta, "name").unwrap_or_default(),
        kind: map_get_str(&meta, "track_kind").unwrap_or_else(|| "video".to_owned()),
        muted: map_get_bool(&meta, "muted").unwrap_or(false),
        locked: map_get_bool(&meta, "locked").unwrap_or(false),
        clips,
    })
}

fn materialize_clip(
    tree: &LoroTree,
    clip_id: TreeID,
    parent_id: &str,
    depth: usize,
) -> Option<CollabClipDto> {
    if depth > MAX_MATERIALIZE_DEPTH {
        return None;
    }
    let meta = tree.get_meta(clip_id).ok()?.get_deep_value();
    let node_type = map_get_str(&meta, "node_type")?;
    if node_type != NODE_TYPE_CLIP && node_type != NODE_TYPE_COMPOUND {
        return None;
    }
    let clip_id_str = clip_id.to_string();
    let is_compound = node_type == NODE_TYPE_COMPOUND;
    let children = if is_compound {
        tree.children(TreeParentId::Node(clip_id))
            .unwrap_or_default()
            .into_iter()
            .filter(|child| !tree.is_node_deleted(child).unwrap_or(true))
            .filter_map(|child| materialize_clip(tree, child, &clip_id_str, depth + 1))
            .collect()
    } else {
        Vec::new()
    };

    Some(CollabClipDto {
        id: clip_id_str,
        parent_id: parent_id.to_owned(),
        label: map_get_str(&meta, "label").unwrap_or_default(),
        asset_id: map_get_str(&meta, "asset_id").unwrap_or_default(),
        is_compound,
        start_us: map_get_i64(&meta, "start_us").unwrap_or(0).max(0),
        source_in_us: map_get_i64(&meta, "source_in_us").unwrap_or(0).max(0),
        duration_us: map_get_i64(&meta, "duration_us").unwrap_or(1).max(1),
        keyframes: materialize_keyframes(&meta),
        children,
    })
}

fn materialize_keyframes(clip_meta: &LoroValue) -> Vec<CollabKeyframeDto> {
    let LoroValue::Map(root_map) = clip_meta else {
        return Vec::new();
    };
    let Some(LoroValue::Map(kf_map)) = root_map.get("keyframes") else {
        return Vec::new();
    };

    let mut keyframes = Vec::with_capacity(kf_map.len());
    for entry in kf_map.values() {
        let Some(property) = map_get_str(entry, "property") else {
            continue;
        };
        let time_us = map_get_i64(entry, "time_us").unwrap_or(0).max(0);
        let value = map_get_f64(entry, "value").unwrap_or(0.0);
        if !value.is_finite() {
            continue;
        }
        let easing = map_get_str(entry, "easing").unwrap_or_else(|| "linear".to_owned());
        keyframes.push(CollabKeyframeDto {
            property,
            time_us,
            value,
            easing,
        });
    }
    keyframes.sort_by(|a, b| a.property.cmp(&b.property).then(a.time_us.cmp(&b.time_us)));
    keyframes
}

pub(crate) fn materialize_markers(markers_map: &LoroMap) -> Vec<CollabMarkerDto> {
    let val = markers_map.get_deep_value();
    let LoroValue::Map(map) = val else {
        return Vec::new();
    };

    let mut markers = Vec::with_capacity(map.len());
    for (key, entry) in map.iter() {
        let id = map_get_str(entry, "id").unwrap_or_else(|| key.clone());
        let time_us = map_get_i64(entry, "time_us").unwrap_or(0).max(0);
        let label = map_get_str(entry, "label").unwrap_or_default();
        let color = map_get_str(entry, "color").unwrap_or_default();
        let comment = map_get_str(entry, "comment").unwrap_or_default();
        markers.push(CollabMarkerDto {
            id,
            time_us,
            label,
            color,
            comment,
        });
    }
    markers.sort_by(|a, b| a.time_us.cmp(&b.time_us).then(a.id.cmp(&b.id)));
    markers
}

pub(crate) fn map_get_str(val: &LoroValue, key: &str) -> Option<String> {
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

fn map_get_f64(val: &LoroValue, key: &str) -> Option<f64> {
    let LoroValue::Map(map) = val else {
        return None;
    };
    match map.get(key) {
        Some(LoroValue::Double(n)) => Some(*n),
        Some(LoroValue::I64(n)) => Some(*n as f64),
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
