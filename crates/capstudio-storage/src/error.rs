// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Storage Error Types
// Module:      crates/capstudio-storage/src/error.rs
// Purpose:     Typed, non-panicking error definitions for SQLite WAL project
//              storage, schema migrations, and atomic snapshot operations.
// Platforms:   Windows, macOS, Linux, Android, iOS
// Invariants:  All storage failures surface structured variants; zero panics.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

use thiserror::Error;

/// Result alias for `capstudio-storage` operations.
pub type StorageResult<T> = Result<T, StorageError>;

/// Errors returned by [`crate::ProjectStore`] operations.
#[derive(Debug, Error)]
pub enum StorageError {
    /// Input validation failed before touching SQLite.
    #[error("validation error: {0}")]
    InvalidInput(String),

    /// Requested project was not found in the database.
    #[error("project not found: {0}")]
    NotFound(String),

    /// Database schema version is newer than this CapStudio build supports.
    #[error("unsupported schema version {found} (max supported: {max_supported})")]
    UnsupportedSchemaVersion {
        /// Version stored in SQLite `PRAGMA user_version`.
        found: u32,
        /// Highest schema version supported by this binary.
        max_supported: u32,
    },

    /// Database integrity check reported corruption.
    #[error("database integrity check failed: {0}")]
    IntegrityFailure(String),

    /// Underlying SQLite error.
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),

    /// JSON serialization/deserialization error.
    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    /// Filesystem I/O error while preparing parent directories.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}
