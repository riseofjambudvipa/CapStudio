// SPDX-License-Identifier: Apache-2.0

//! Typed error definitions for 3D VFX scene nodes and L1 video stabilization.

use thiserror::Error;

/// Result alias for all `capstudio-vfx` operations.
pub type VfxResult<T> = Result<T, VfxError>;

/// Errors returned by 3D scene graph evaluation or L1 video stabilization.
#[derive(Debug, Error, Clone, PartialEq)]
pub enum VfxError {
    /// Transform contains NaN/infinite components or non-positive scale.
    #[error("invalid 3D transform: {reason}")]
    InvalidTransform { reason: &'static str },

    /// Node identifier already exists in the scene graph.
    #[error("duplicate VFX scene node id: '{node_id}'")]
    DuplicateNodeId { node_id: String },

    /// Referenced parent node does not exist.
    #[error("unknown parent node id: '{parent_id}'")]
    UnknownParentNode { parent_id: String },

    /// Reparenting or insertion would introduce a cycle in the scene hierarchy.
    #[error("cycle detected involving node '{node_id}'")]
    CycleDetected { node_id: String },

    /// Cutaway clipping plane normal is zero-length or non-finite.
    #[error("invalid cutaway clipping plane: {reason}")]
    InvalidCutawayPlane { reason: &'static str },

    /// Camera or stabilizer configuration parameter is invalid.
    #[error("invalid VFX configuration: {reason}")]
    InvalidConfig { reason: &'static str },

    /// Motion track has fewer than the minimum required frames or non-finite values.
    #[error("invalid motion track: {reason}")]
    InvalidMotionTrack { reason: &'static str },
}
