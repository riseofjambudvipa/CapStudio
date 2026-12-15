// SPDX-License-Identifier: Apache-2.0

//! Error types for the CapStudio WGSL shader registry and GPU pass uniforms.

use thiserror::Error;

/// Unified result alias for shader registry, validation, and uniform operations.
pub type ShaderResult<T> = Result<T, ShaderError>;

/// Errors returned during WGSL parsing, validation, or uniform configuration.
#[derive(Debug, Error)]
pub enum ShaderError {
    /// WGSL source failed lexical/syntactic parsing in `naga`.
    #[error("WGSL parse failure for `{shader}`: {message}")]
    WgslParse {
        /// Logical shader identifier or label.
        shader: String,
        /// Formatted `naga` parser diagnostic.
        message: String,
    },

    /// WGSL module failed WebGPU type/control-flow validation in `naga`.
    #[error("WGSL validation failure for `{shader}`: {message}")]
    WgslValidation {
        /// Logical shader identifier or label.
        shader: String,
        /// Formatted `naga` validator diagnostic.
        message: String,
    },

    /// Requested shader ID was not found in the registry.
    #[error("unknown shader id: `{0}`")]
    UnknownShader(String),

    /// Caller supplied a non-finite or out-of-range GPU uniform parameter.
    #[error("invalid shader uniform `{field}`: {reason}")]
    InvalidUniform {
        /// Uniform field name.
        field: &'static str,
        /// Validation failure description.
        reason: String,
    },

    /// Adobe `.cube` 3D LUT file failed parsing or violated size/domain invariants.
    #[error("invalid `.cube` 3D LUT: {reason}")]
    InvalidCubeLut {
        /// Validation or parse failure description.
        reason: String,
    },

    /// Caller supplied a pixel buffer with invalid dimensions or byte length.
    #[error("invalid pixel buffer: {reason}")]
    InvalidBuffer {
        /// Buffer validation failure description.
        reason: String,
    },
}
