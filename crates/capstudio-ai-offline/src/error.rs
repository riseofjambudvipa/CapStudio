// SPDX-License-Identifier: Apache-2.0

//! Error types for offline ONNX session management, neural VAD, Whisper STT,
//! teleprompter tracking, and semantic matching.

use thiserror::Error;

/// Unified result alias for `capstudio-ai-offline` operations.
pub type OfflineAiResult<T> = Result<T, OfflineAiError>;

/// Errors returned by offline AI model management, neural VAD, Whisper STT, and tracking.
#[derive(Debug, Error)]
pub enum OfflineAiError {
    /// Caller supplied an invalid parameter, empty script, or mismatched vector dimension.
    #[error("invalid offline AI argument: {0}")]
    InvalidArgument(String),

    /// Requested model ID has not been registered in the session manager.
    #[error("offline ONNX model `{0}` is not registered")]
    ModelNotRegistered(String),

    /// Expected local `.onnx` model file was not found on disk.
    #[error("offline ONNX model `{model_id}` not found at `{path}`")]
    ModelNotFound {
        /// Model identifier.
        model_id: String,
        /// Missing filesystem path.
        path: String,
    },

    /// Dynamic ONNX Runtime library is not loaded or the `onnx-runtime` feature is disabled.
    #[error("ONNX runtime not loaded: {0}")]
    RuntimeNotLoaded(String),

    /// ONNX Runtime session creation or inference execution failed.
    #[error("ONNX inference failed: {0}")]
    InferenceFailed(String),

    /// Model license violates CapStudio's Zero-GPL policy.
    #[error("model `{model_id}` has disallowed license `{license}` (Zero-GPL policy)")]
    DisallowedLicense {
        /// Offending model identifier.
        model_id: String,
        /// Declared SPDX license string.
        license: String,
    },

    /// Downloaded or cached ONNX weights failed SHA-256 verification.
    #[error("SHA-256 mismatch for model `{model_id}`: expected {expected}, actual {actual}")]
    IntegrityMismatch {
        /// Model identifier.
        model_id: String,
        /// Expected hex digest.
        expected: String,
        /// Actual computed hex digest.
        actual: String,
    },

    /// Loading the requested ONNX model would exceed the configured device RAM budget.
    #[error("ONNX RAM budget exceeded for `{model_id}`: required {required_mb} MiB > limit {limit_mb} MiB")]
    MemoryBudgetExceeded {
        /// Model identifier.
        model_id: String,
        /// Estimated model footprint in MiB.
        required_mb: u32,
        /// Device RAM ceiling in MiB.
        limit_mb: u32,
    },
}
