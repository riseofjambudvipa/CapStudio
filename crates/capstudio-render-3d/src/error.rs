// SPDX-License-Identifier: Apache-2.0

//! Typed errors for the CapStudio Blender-free 3D camera rig, CSG cutaway, actor nodes,
//! and 3D/4D Gaussian Splatting virtual studio relighting.

use thiserror::Error;

/// Result alias for `capstudio-render-3d` operations.
pub type Render3dResult<T> = Result<T, Render3dError>;

/// Failures raised while validating 3D camera rigs, CSG cutaway volumes, actor poses,
/// or 3D/4D Gaussian Splatting relighting requests.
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

    /// 3D/4D Gaussian Splatting model or license failed the commercial-safe Zero-GPL firewall.
    #[error("blocked 3DGS model or license: {reason}")]
    LicenseFirewallBlocked { reason: String },

    /// 3D/4D Gaussian Splatting relighting parameters or VRAM budget were invalid.
    #[error("invalid 3DGS studio relight request: {reason}")]
    InvalidSplatRelight { reason: String },
}
