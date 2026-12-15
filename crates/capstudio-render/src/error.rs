// SPDX-License-Identifier: Apache-2.0

//! Error types for the CapStudio 1:1 Preview = Export render graph and GPU resource budgeter.

use thiserror::Error;

/// Unified result alias for `capstudio-render` operations.
pub type RenderResult<T> = Result<T, RenderError>;

/// Errors produced by render graph validation, GPU VRAM budgeting, shader validation, or parity checks.
#[derive(Debug, Error)]
pub enum RenderError {
    /// Canvas or layer dimensions are zero or exceed hardware limits.
    #[error("invalid render dimensions {width}x{height}: {reason}")]
    InvalidDimensions {
        /// Requested width in pixels.
        width: u32,
        /// Requested height in pixels.
        height: u32,
        /// Explanation of why the dimensions were rejected.
        reason: String,
    },

    /// Requested render graph exceeds configured GPU VRAM or texture limits.
    #[error("GPU resource budget exceeded: required {required_bytes} bytes, limit {limit_bytes} bytes")]
    BudgetExceeded {
        /// Estimated VRAM footprint in bytes.
        required_bytes: u64,
        /// Maximum allowed VRAM budget in bytes.
        limit_bytes: u64,
    },

    /// Render layer parameters (opacity, bounds, source texture, or color) failed validation.
    #[error("invalid render layer `{layer_id}`: {reason}")]
    InvalidLayer {
        /// Identifier of the offending layer.
        layer_id: String,
        /// Validation failure description.
        reason: String,
    },

    /// Preview and Export frames diverged beyond the permitted channel delta.
    #[error("Preview/Export parity mismatch: max channel delta {actual_delta} > allowed {max_delta}")]
    ParityMismatch {
        /// Maximum observed per-channel absolute difference (`0..=255`).
        actual_delta: u8,
        /// Maximum permitted difference.
        max_delta: u8,
    },

    /// WGSL compute shader parsing or `capstudio-shaders` validation failed.
    #[error("shader validation failed for `{shader}`: {reason}")]
    ShaderValidation {
        /// Name of the failing shader pass.
        shader: String,
        /// Detailed validation message.
        reason: String,
    },

    /// Caller supplied an invalid argument.
    #[error("invalid render argument: {0}")]
    InvalidArgument(String),
}
