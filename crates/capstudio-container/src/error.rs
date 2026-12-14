// SPDX-License-Identifier: Apache-2.0

//! Error types for the CapStudio MP4/fMP4 container and checkpoint resume crate.

use std::path::PathBuf;
use thiserror::Error;

/// Unified result alias for container and checkpoint operations.
pub type ContainerResult<T> = Result<T, ContainerError>;

/// Errors produced during MP4/fMP4 container encoding, decoding, or chunked export resume.
#[derive(Debug, Error)]
pub enum ContainerError {
    /// Filesystem I/O failure.
    #[error("container I/O failure at {path}: {source}")]
    Io {
        /// Path associated with the I/O operation.
        path: PathBuf,
        /// Underlying OS I/O error.
        #[source]
        source: std::io::Error,
    },

    /// Caller supplied an invalid parameter or configuration.
    #[error("invalid container argument: {0}")]
    InvalidArgument(String),

    /// ISO-BMFF / `shiguredo_mp4` box encoding or decoding failure.
    #[error("MP4 box codec error: {0}")]
    Mp4Codec(String),

    /// Persisted `checkpoint.json` could not be parsed or mismatched the active export job.
    #[error("corrupted or mismatched export checkpoint: {0}")]
    CheckpointCorrupted(String),

    /// SHA-256 integrity mismatch detected on the init segment or a staged chunk.
    #[error("SHA-256 integrity mismatch for {item}: expected {expected}, actual {actual}")]
    IntegrityMismatch {
        /// Logical item identifier (e.g., `"init.mp4"` or `"chunk_000042.m4s"`).
        item: String,
        /// Digest recorded in `checkpoint.json`.
        expected: String,
        /// Digest recomputed from disk.
        actual: String,
    },

    /// Attempted to finalize an export before all chunks and the init segment were committed.
    #[error("cannot finalize incomplete export: {completed}/{total} chunks committed (init_present={init_present})")]
    IncompleteExport {
        /// Number of chunks committed so far.
        completed: u32,
        /// Total chunks expected for the export.
        total: u32,
        /// Whether the initialization segment has been committed.
        init_present: bool,
    },

    /// Chunk index exceeded `total_chunks`.
    #[error("chunk index {index} out of range for total_chunks={total}")]
    ChunkOutOfRange {
        /// Requested zero-based chunk index.
        index: u32,
        /// Configured total chunk count.
        total: u32,
    },

    /// Attempted to mutate a session that has already been finalized.
    #[error("export session `{job_id}` is already finalized")]
    AlreadyFinalized {
        /// Identifier of the finalized export job.
        job_id: String,
    },
}

impl ContainerError {
    /// Constructs a contextual [`ContainerError::Io`] variant.
    pub(crate) fn io(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Self::Io {
            path: path.into(),
            source,
        }
    }
}
