// SPDX-License-Identifier: Apache-2.0

//! Typed errors for the CapStudio Blender-free 3D camera rig, CSG cutaway, and actor nodes.

use thiserror::Error;

/// Result alias for `capstudio-render-3d` operations.
pub type Render3dResult<T> = Result<T, Render3dError>;

/// Failures raised while validating 3D camera rigs, CSG cutaway volumes, or actor poses.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum Render3dError {
    /// Camera eye/target, FOV, aspect ratio, or clipping planes were invalid.
    #[error("invalid 3D camera configuration: {reason}")]
    InvalidCamera { reason: String },

    /// Parabolic `flyTo` rig parameters or evaluation time were invalid.
    #[error("invalid parabolic flyTo configuration: {reason}")]
    InvalidFlyTo { reason: String },

    /// CSG cutaway plane, primitive, or boolean tree was invalid.
    #[error("invalid CSG cutaway volume: {reason}")]
    InvalidCsgCutaway { reason: String },

    /// Roundfolk/stickman animation node inputs were invalid.
    #[error("invalid 3D actor rig input: {reason}")]
    InvalidActorRig { reason: String },
}
