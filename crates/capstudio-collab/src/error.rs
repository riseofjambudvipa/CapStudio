// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Offline-First CRDT Collaborative Timeline Core
// Module:      crates/capstudio-collab/src/error.rs
// Purpose:     Typed error definitions for CRDT timeline mutations, binary
//              delta/snapshot import, and FFI/FRB-safe error propagation.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

//! Error types for `capstudio-collab`.

use thiserror::Error;

/// Result alias for collaborative timeline operations.
pub type CollabResult<T> = Result<T, CollabError>;

/// Errors produced by [`crate::CollabTimelineDoc`] operations.
#[derive(Debug, Error)]
pub enum CollabError {
    /// Underlying Loro CRDT engine error.
    #[error("loro CRDT error: {0}")]
    Loro(#[from] loro::LoroError),

    /// Corrupt, empty, or unrecognized binary snapshot/delta payload.
    #[error("invalid binary CRDT payload: {0}")]
    InvalidPayload(String),

    /// Referenced track, clip, compound clip, or marker was not found.
    #[error("node not found: {0}")]
    NodeNotFound(String),

    /// Requested timeline edit violates structural or numeric invariants.
    #[error("invalid timeline operation: {0}")]
    InvalidOperation(String),

    /// JSON serialization or deserialization failure.
    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}
