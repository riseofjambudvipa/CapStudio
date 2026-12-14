// SPDX-License-Identifier: Apache-2.0

//! Typed error definitions for the deterministic Code-to-Video scene compiler.

use thiserror::Error;

/// Result alias for all `capstudio-code2video` operations.
pub type Code2VideoResult<T> = Result<T, Code2VideoError>;

/// Errors returned while validating, compiling, or evaluating a Code-to-Video scene program.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum Code2VideoError {
    /// Canvas dimensions are zero or exceed the 8K UHD safety cap.
    #[error("invalid scene canvas dimensions: {width}x{height}")]
    InvalidCanvas { width: u32, height: u32 },

    /// Frame rate or duration is zero or exceeds the deterministic safety ceiling.
    #[error("invalid scene timing: {reason}")]
    InvalidTiming { reason: &'static str },

    /// Scene contains no renderable elements.
    #[error("scene program must contain at least one element")]
    EmptyScene,

    /// Individual scene element failed validation (bad frame range, empty text, negative value).
    #[error("invalid element '{element_id}': {reason}")]
    InvalidElement {
        element_id: String,
        reason: &'static str,
    },

    /// Procedural motion curve parameters are invalid (e.g., non-positive spring stiffness).
    #[error("invalid motion curve parameter: {reason}")]
    InvalidMotionCurve { reason: &'static str },

    /// WGSL effect references an unregistered or unsafe shader identifier.
    #[error("unknown WGSL shader effect id: '{shader_id}'")]
    UnknownShaderEffect { shader_id: String },

    /// Requested evaluation frame index is outside `[0, total_frames)`.
    #[error("frame index {frame_index} out of range (total_frames={total_frames})")]
    FrameOutOfRange { frame_index: u64, total_frames: u64 },
}
