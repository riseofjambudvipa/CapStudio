// SPDX-License-Identifier: Apache-2.0

//! Typed error definitions for the Flutter-Rust FFI bridge and platform adapters.

use thiserror::Error;

/// Result alias for all `capstudio-bridge` operations.
pub type BridgeResult<T> = Result<T, BridgeError>;

/// Errors surfaced across the Flutter-Rust FFI boundary and OS surface lifecycle.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum BridgeError {
    /// Viewport or surface dimensions are zero or exceed the 8K safety ceiling.
    #[error("invalid surface or viewport dimensions: {width}x{height}")]
    InvalidDimensions { width: u32, height: u32 },

    /// Device pixel ratio is non-finite or non-positive.
    #[error("invalid device pixel ratio")]
    InvalidDevicePixelRatio,

    /// Rational time denominator is zero or negative.
    #[error("invalid rational frame denominator: {denominator}")]
    InvalidFrameDenominator { denominator: i64 },

    /// Encoded FFI message exceeds the configured byte limit.
    #[error("FFI payload size {actual_bytes} exceeds maximum {max_bytes} bytes")]
    PayloadTooLarge { actual_bytes: usize, max_bytes: usize },

    /// Pixel buffer byte length does not match the surface geometry and pixel format.
    #[error("invalid RGBA buffer length: expected {expected} bytes, got {actual}")]
    InvalidBufferLength { expected: usize, actual: usize },

    /// Surface lookup failed because the handle is not registered.
    #[error("surface {surface_id} is not registered")]
    UnknownSurface { surface_id: u64 },

    /// Operation is forbidden in the surface's current lifecycle state.
    #[error("surface {surface_id} cannot perform '{operation}' while in state {state}")]
    InvalidSurfaceState {
        surface_id: u64,
        operation: &'static str,
        state: &'static str,
    },

    /// Platform failed a mandatory runtime compliance gate (e.g., Android 16 KB or Web COOP/COEP).
    #[error("platform compliance gate failed on {platform}: {reason}")]
    PlatformComplianceFailed {
        platform: &'static str,
        reason: String,
    },

    /// JSON wire serialization or deserialization failed.
    #[error("FFI codec error: {0}")]
    CodecError(String),
}
