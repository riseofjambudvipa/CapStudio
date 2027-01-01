// SPDX-License-Identifier: Apache-2.0

//! Compound (nested) timeline clip definitions, acyclic DAG validation,
//! duration computation, and exact rational-time flattening.

use std::collections::BTreeMap;
use std::fmt;

use capstudio_api::{ApiError, Clip, RationalTime, Track};
use serde::{Deserialize, Serialize};

/// Maximum permitted nesting depth for compound clips.
pub const MAX_NEST_DEPTH: usize = 8;
/// Maximum total flattened clip instances per compound flatten call (DAG DoS cap).
pub const MAX_FLATTENED_INSTANCES: usize = 16_384;

/// Errors returned by compound clip validation, duration, or flattening operations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompoundClipError {
    /// A dependency cycle was detected among compound clips.
    CycleDetected {
        /// Ordered compound IDs forming the cycle path.
        path: Vec<String>,
    },
    /// Nesting depth exceeded `MAX_NEST_DEPTH`.
    MaxDepthExceeded {
        /// Maximum allowed nesting depth.
        max_depth: usize,
        /// Observed nesting depth.
        depth: usize,
        /// Compound ID where the limit was exceeded.
        compound_id: String,
    },
    /// Referenced compound clip definition was not found in the registry.
    NotFound {
        /// Missing compound clip identifier.
        compound_id: String,
    },
    /// Placement or trim range is invalid (e.g. negative start/in or non-positive duration).
    InvalidRange {
        /// Human-readable reason for rejection.
        reason: String,
    },
    /// Rational time construction or arithmetic failed (e.g. overflow).
    InvalidRationalTime {
        /// Human-readable reason for failure.
        reason: String,
    },
}

impl fmt::Display for CompoundClipError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CycleDetected { path } => {
                write!(f, "compound clip cycle detected: {}", path.join(" -> "))
            }
            Self::MaxDepthExceeded {
                max_depth,
                depth,
                compound_id,
            } => write!(
                f,
                "compound clip '{compound_id}' exceeded max nesting depth {max_depth} (depth={depth})"
            ),
            Self::NotFound { compound_id } => {
                write!(f, "compound clip '{compound_id}' not found")
            }
            Self::InvalidRange { reason } => write!(f, "invalid compound clip range: {reason}"),
            Self::InvalidRationalTime { reason } => {
                write!(f, "invalid rational time in compound clip: {reason}")
            }
        }
    }
}

impl std::error::Error for CompoundClipError {}

fn map_time_err(err: ApiError) -> CompoundClipError {
    CompoundClipError::InvalidRationalTime {
        reason: err.to_string(),
    }
}

/// Placement of a nested child compound clip inside a parent compound clip.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChildCompoundRef {
    /// Unique identifier for this nested placement within the parent compound.
    pub id: String,
    /// Identifier of the referenced child `CompoundClipDef`.
    pub compound_id: String,
    /// Track identifier inside the parent compound on which this reference sits.
    pub track_id: String,
    /// Start time inside the parent compound's local timeline (`>= 0`).
    pub start: RationalTime,
    /// In-point offset into the child compound's local timeline (`>= 0`).
    pub source_in: RationalTime,
    /// Duration of this nested placement (`> 0`).
    pub duration: RationalTime,
}

impl ChildCompoundRef {
    /// Returns the exclusive end time (`start + duration`).
    pub fn end(&self) -> Result<RationalTime, CompoundClipError> {
        self.start.checked_add(self.duration).map_err(map_time_err)
    }
}

/// Definition of a reusable compound (nested) timeline sequence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompoundClipDef {
    /// Unique identifier of this compound clip definition.
    pub id: String,
    /// Human-readable label shown in the timeline UI.
    pub label: String,
    /// Internal tracks belonging to this compound sequence.
    pub internal_tracks: Vec<Track>,
    /// Leaf media/generator clips inside this compound sequence.
    pub internal_clips: Vec<Clip>,
    /// Nested child compound references placed inside this sequence.
    pub child_compound_refs: Vec<ChildCompoundRef>,
}

/// Flattened leaf clip instance produced by expanding a nested compound clip.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlattenedClipInstance {
    /// Identifier of the original leaf `Clip`.
    pub source_clip_id: String,
    /// Chain of compound IDs from outermost root down to the clip's direct parent.
    pub compound_path: Vec<String>,
    /// Exact start time on the outer timeline.
    pub timeline_start: RationalTime,
    /// Exact trimmed in-point into the leaf clip's source media.
    pub source_in: RationalTime,
    /// Exact clipped duration (`> 0`).
    pub duration: RationalTime,
    /// Deterministic flattened track identifier scoped to the compound path.
    pub effective_track_id: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VisitColor {
    Gray,
    Black,
}

/// Registry storing compound clip definitions and enforcing DAG/depth invariants.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CompoundRegistry {
    defs: BTreeMap<String, CompoundClipDef>,
}

impl CompoundRegistry {
    /// Maximum allowed nesting depth (`MAX_NEST_DEPTH = 8`).
    pub const MAX_NEST_DEPTH: usize = MAX_NEST_DEPTH;

    /// Creates an empty compound clip registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Inserts or replaces a compound clip definition in the registry.
    pub fn register(&mut self, def: CompoundClipDef) -> Result<(), CompoundClipError> {
        if def.id.is_empty() {
            return Err(CompoundClipError::InvalidRange {
                reason: "compound clip id cannot be empty".into(),
            });
        }
        self.defs.insert(def.id.clone(), def);
        Ok(())
    }

    /// Returns a compound clip definition by ID, if registered.
    #[must_use]
    pub fn get(&self, compound_id: &str) -> Option<&CompoundClipDef> {
        self.defs.get(compound_id)
    }

    /// Removes a compound clip definition by ID.
    pub fn remove(&mut self, compound_id: &str) -> Option<CompoundClipDef> {
        self.defs.remove(compound_id)
    }

    /// Returns the number of registered compound clip definitions.
    #[must_use]
    pub fn len(&self) -> usize {
        self.defs.len()
    }

    /// Returns `true` if no compound clip definitions are registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.defs.is_empty()
    }

    /// Validates that the dependency subgraph rooted at `root_id` is acyclic
    /// and does not exceed `MAX_NEST_DEPTH` using 3-color DFS.
    pub fn validate_acyclic(&self, root_id: &str) -> Result<(), CompoundClipError> {
        let mut colors: BTreeMap<String, VisitColor> = BTreeMap::new();
        let mut heights: BTreeMap<String, usize> = BTreeMap::new();
        let mut stack: Vec<String> = Vec::new();
        self.dfs_validate(root_id, 1, &mut colors, &mut heights, &mut stack)?;
        Ok(())
    }

    fn dfs_validate(
        &self,
        node_id: &str,
        depth: usize,
        colors: &mut BTreeMap<String, VisitColor>,
        heights: &mut BTreeMap<String, usize>,
        stack: &mut Vec<String>,
    ) -> Result<usize, CompoundClipError> {
        let def = self
            .defs
            .get(node_id)
            .ok_or_else(|| CompoundClipError::NotFound {
                compound_id: node_id.to_owned(),
            })?;

        if let Some(color) = colors.get(node_id) {
            match color {
                VisitColor::Gray => {
                    let mut path = if let Some(pos) = stack.iter().position(|id| id == node_id) {
                        stack[pos..].to_vec()
                    } else {
                        Vec::new()
                    };
                    path.push(node_id.to_owned());
                    return Err(CompoundClipError::CycleDetected { path });
                }
                VisitColor::Black => {
                    let subtree_h = heights.get(node_id).copied().unwrap_or(0);
                    let total_depth = depth.saturating_add(subtree_h);
                    if total_depth > Self::MAX_NEST_DEPTH {
                        return Err(CompoundClipError::MaxDepthExceeded {
                            max_depth: Self::MAX_NEST_DEPTH,
                            depth: total_depth,
                            compound_id: node_id.to_owned(),
                        });
                    }
                    return Ok(subtree_h);
                }
            }
        }

        if depth > Self::MAX_NEST_DEPTH {
            return Err(CompoundClipError::MaxDepthExceeded {
                max_depth: Self::MAX_NEST_DEPTH,
                depth,
                compound_id: node_id.to_owned(),
            });
        }

        colors.insert(node_id.to_owned(), VisitColor::Gray);
        stack.push(node_id.to_owned());

        let mut max_child_h = 0usize;
        for child in &def.child_compound_refs {
            let child_h = self.dfs_validate(&child.compound_id, depth + 1, colors, heights, stack)?;
            max_child_h = max_child_h.max(child_h.saturating_add(1));
        }

        stack.pop();
        colors.insert(node_id.to_owned(), VisitColor::Black);
        heights.insert(node_id.to_owned(), max_child_h);
        Ok(max_child_h)
    }

    /// Computes the exact total duration of `compound_id` as the maximum end time
    /// across its internal clips and child compound placements (`RationalTime::ZERO` if empty).
    pub fn compute_compound_duration(
        &self,
        compound_id: &str,
    ) -> Result<RationalTime, CompoundClipError> {
        self.validate_acyclic(compound_id)?;
        let def = self
            .defs
            .get(compound_id)
            .ok_or_else(|| CompoundClipError::NotFound {
                compound_id: compound_id.to_owned(),
            })?;

        let mut max_end = RationalTime::ZERO;
        for clip in &def.internal_clips {
            validate_range(clip.start, clip.source_in, clip.duration, &clip.id)?;
            let end = clip.end().map_err(map_time_err)?;
            if end > max_end {
                max_end = end;
            }
        }
        for child in &def.child_compound_refs {
            validate_range(child.start, child.source_in, child.duration, &child.id)?;
            let end = child.end()?;
            if end > max_end {
                max_end = end;
            }
        }
        Ok(max_end)
    }

    /// Flattens an outer placement of `compound_id` into leaf `FlattenedClipInstance`s
    /// using exact `RationalTime` interval clipping and shifting (zero floating-point drift).
    pub fn flatten_compound_instance(
        &self,
        compound_id: &str,
        outer_start: RationalTime,
        outer_in: RationalTime,
        outer_duration: RationalTime,
    ) -> Result<Vec<FlattenedClipInstance>, CompoundClipError> {
        validate_range(outer_start, outer_in, outer_duration, compound_id)?;
        self.validate_acyclic(compound_id)?;

        let mut out = Vec::new();
        let mut path = Vec::new();
        self.flatten_recursive(
            compound_id,
            outer_start,
            outer_in,
            outer_duration,
            &mut path,
            &mut out,
        )?;
        Ok(out)
    }

    fn flatten_recursive(
        &self,
        compound_id: &str,
        target_origin: RationalTime,
        window_in: RationalTime,
        window_duration: RationalTime,
        path: &mut Vec<String>,
        out: &mut Vec<FlattenedClipInstance>,
    ) -> Result<(), CompoundClipError> {
        let def = self
            .defs
            .get(compound_id)
            .ok_or_else(|| CompoundClipError::NotFound {
                compound_id: compound_id.to_owned(),
            })?;

        let window_end = window_in
            .checked_add(window_duration)
            .map_err(map_time_err)?;

        path.push(compound_id.to_owned());
        let path_prefix = path.join("/");

        for clip in &def.internal_clips {
            validate_range(clip.start, clip.source_in, clip.duration, &clip.id)?;
            let clip_end = clip.end().map_err(map_time_err)?;
            let overlap_start = clip.start.max(window_in);
            let overlap_end = clip_end.min(window_end);
            if overlap_start < overlap_end {
                let trim_left = overlap_start.checked_sub(clip.start).map_err(map_time_err)?;
                let shift_out = overlap_start.checked_sub(window_in).map_err(map_time_err)?;
                let eff_start = target_origin.checked_add(shift_out).map_err(map_time_err)?;
                let eff_in = clip.source_in.checked_add(trim_left).map_err(map_time_err)?;
                let eff_dur = overlap_end.checked_sub(overlap_start).map_err(map_time_err)?;

                if out.len() >= MAX_FLATTENED_INSTANCES {
                    return Err(CompoundClipError::InvalidRange {
                        reason: format!(
                            "compound clip flattening exceeded MAX_FLATTENED_INSTANCES ({MAX_FLATTENED_INSTANCES})"
                        ),
                    });
                }
                out.push(FlattenedClipInstance {
                    source_clip_id: clip.id.clone(),
                    compound_path: path.clone(),
                    timeline_start: eff_start,
                    source_in: eff_in,
                    duration: eff_dur,
                    effective_track_id: format!("{path_prefix}:{}", clip.track_id),
                });
            }
        }

        for child in &def.child_compound_refs {
            validate_range(child.start, child.source_in, child.duration, &child.id)?;
            let child_end = child.end()?;
            let overlap_start = child.start.max(window_in);
            let overlap_end = child_end.min(window_end);
            if overlap_start < overlap_end {
                let trim_left = overlap_start.checked_sub(child.start).map_err(map_time_err)?;
                let shift_out = overlap_start.checked_sub(window_in).map_err(map_time_err)?;
                let child_target_origin =
                    target_origin.checked_add(shift_out).map_err(map_time_err)?;
                let child_window_in = child
                    .source_in
                    .checked_add(trim_left)
                    .map_err(map_time_err)?;
                let child_window_dur = overlap_end
                    .checked_sub(overlap_start)
                    .map_err(map_time_err)?;

                self.flatten_recursive(
                    &child.compound_id,
                    child_target_origin,
                    child_window_in,
                    child_window_dur,
                    path,
                    out,
                )?;
            }
        }

        path.pop();
        Ok(())
    }
}

fn validate_range(
    start: RationalTime,
    source_in: RationalTime,
    duration: RationalTime,
    label: &str,
) -> Result<(), CompoundClipError> {
    if start.is_negative() {
        return Err(CompoundClipError::InvalidRange {
            reason: format!("'{label}' start must be non-negative"),
        });
    }
    if source_in.is_negative() {
        return Err(CompoundClipError::InvalidRange {
            reason: format!("'{label}' source_in must be non-negative"),
        });
    }
    if !duration.is_positive() {
        return Err(CompoundClipError::InvalidRange {
            reason: format!("'{label}' duration must be strictly positive"),
        });
    }
    Ok(())
}
