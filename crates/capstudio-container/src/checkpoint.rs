// SPDX-License-Identifier: Apache-2.0

//! Crash-resilient chunked fMP4 export session with atomic `checkpoint.json` persistence.

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::{ContainerError, ContainerResult};
use crate::mp4_init::{
    ContainerProfile, decode_ftyp_box, inspect_leading_box_type, is_valid_fragment_leading_box,
};

/// Current schema version persisted in `checkpoint.json`.
pub const CHECKPOINT_SCHEMA_VERSION: u32 = 1;

const CHECKPOINT_FILENAME: &str = "checkpoint.json";
const INIT_SEGMENT_FILENAME: &str = "init.mp4";

/// Immutable job configuration passed when opening or creating a [`ChunkedExportSession`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportJobConfig {
    /// Stable identifier for this export job (used to guard against mismatched staging dirs).
    pub job_id: String,
    /// Total number of media chunks expected before finalization.
    pub total_chunks: u32,
    /// Target ISO-BMFF container profile.
    pub profile: ContainerProfile,
}

impl ExportJobConfig {
    /// Validates basic invariants on the export job configuration.
    pub fn validate(&self) -> ContainerResult<()> {
        if self.job_id.trim().is_empty() {
            return Err(ContainerError::InvalidArgument(
                "job_id must not be empty".to_string(),
            ));
        }
        if self.total_chunks == 0 {
            return Err(ContainerError::InvalidArgument(
                "total_chunks must be greater than zero".to_string(),
            ));
        }
        Ok(())
    }
}

/// Metadata recorded for each atomically committed media chunk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChunkRecord {
    /// Zero-based sequential chunk index (`0..total_chunks`).
    pub index: u32,
    /// Relative filename inside the staging directory (e.g. `"chunk_000087.m4s"`).
    pub filename: String,
    /// Exact byte length of the chunk file.
    pub byte_len: u64,
    /// Duration covered by this media chunk in milliseconds.
    pub duration_ms: u64,
    /// Lowercase hex-encoded SHA-256 digest of the chunk file bytes.
    pub sha256_hex: String,
}

/// Serializable state persisted atomically to `checkpoint.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckpointState {
    /// Checkpoint format version.
    pub schema_version: u32,
    /// Export job identifier.
    pub job_id: String,
    /// Total expected chunk count.
    pub total_chunks: u32,
    /// ISO-BMFF profile for the export.
    pub profile: ContainerProfile,
    /// Hex-encoded SHA-256 digest of `init.mp4`, once committed.
    pub init_segment_sha256: Option<String>,
    /// Ordered map of committed chunk index -> [`ChunkRecord`].
    pub completed_chunks: BTreeMap<u32, ChunkRecord>,
    /// True once final assembly has atomically completed.
    pub finalized: bool,
}

/// Crash-resilient chunked fMP4 export coordinator.
///
/// Writes each fragment (`chunk_XXXXXX.m4s`), the initialization segment (`init.mp4`),
/// and `checkpoint.json` via temporary files + `sync_all()` + atomic rename so an unexpected
/// process crash or power loss at e.g. 87% can resume deterministically at chunk 87.
#[derive(Debug)]
pub struct ChunkedExportSession {
    staging_dir: PathBuf,
    state: CheckpointState,
}

impl ChunkedExportSession {
    /// Opens an existing export checkpoint in `staging_dir` or creates a new one atomically.
    ///
    /// When resuming an existing checkpoint, validates `schema_version`, `job_id`,
    /// `total_chunks`, and `profile`, and verifies SHA-256 digests of every committed artifact.
    pub fn open_or_create(
        staging_dir: impl AsRef<Path>,
        config: ExportJobConfig,
    ) -> ContainerResult<Self> {
        config.validate()?;
        let staging_dir = staging_dir.as_ref().to_path_buf();
        fs::create_dir_all(&staging_dir).map_err(|err| ContainerError::io(&staging_dir, err))?;

        let checkpoint_path = staging_dir.join(CHECKPOINT_FILENAME);
        if checkpoint_path.exists() {
            let meta = fs::metadata(&checkpoint_path)
                .map_err(|err| ContainerError::io(&checkpoint_path, err))?;
            if meta.len() > 16 * 1024 * 1024 {
                return Err(ContainerError::CheckpointCorrupted(format!(
                    "{CHECKPOINT_FILENAME} exceeds 16 MiB cap ({} bytes)", meta.len()
                )));
            }
            let raw = fs::read_to_string(&checkpoint_path)
                .map_err(|err| ContainerError::io(&checkpoint_path, err))?;
            let state: CheckpointState = serde_json::from_str(&raw).map_err(|err| {
                ContainerError::CheckpointCorrupted(format!(
                    "failed to parse {CHECKPOINT_FILENAME}: {err}"
                ))
            })?;

            validate_state_matches_config(&state, &config)?;
            let session = Self { staging_dir, state };
            session.verify_all_committed()?;
            Ok(session)
        } else {
            let state = CheckpointState {
                schema_version: CHECKPOINT_SCHEMA_VERSION,
                job_id: config.job_id,
                total_chunks: config.total_chunks,
                profile: config.profile,
                init_segment_sha256: None,
                completed_chunks: BTreeMap::new(),
                finalized: false,
            };
            let session = Self { staging_dir, state };
            session.persist_checkpoint()?;
            Ok(session)
        }
    }

    /// Returns an immutable view of the current [`CheckpointState`].
    #[must_use]
    pub fn state(&self) -> &CheckpointState {
        &self.state
    }

    /// Returns the completion percentage in `[0.0, 100.0]`.
    #[must_use]
    pub fn progress_percent(&self) -> f64 {
        let completed = self.state.completed_chunks.len() as f64;
        let total = f64::from(self.state.total_chunks);
        (completed / total) * 100.0
    }

    /// Returns the lowest zero-based chunk index that has not yet been committed, if any.
    #[must_use]
    pub fn next_pending_chunk(&self) -> Option<u32> {
        (0..self.state.total_chunks)
            .find(|idx| !self.state.completed_chunks.contains_key(idx))
    }

    /// Returns all zero-based chunk indices still missing from the checkpoint.
    #[must_use]
    pub fn missing_chunks(&self) -> Vec<u32> {
        (0..self.state.total_chunks)
            .filter(|idx| !self.state.completed_chunks.contains_key(idx))
            .collect()
    }

    /// Validates and atomically writes the fMP4 initialization segment (`init.mp4`).
    ///
    /// The buffer must begin with a valid ISO-BMFF `ftyp` box decodable by `shiguredo_mp4`.
    pub fn write_init_segment(&mut self, bytes: &[u8]) -> ContainerResult<String> {
        self.ensure_not_finalized()?;
        let _summary = decode_ftyp_box(bytes)?;

        let init_path = self.staging_dir.join(INIT_SEGMENT_FILENAME);
        atomic_write_file(&init_path, bytes)?;
        let digest = sha256_hex(bytes);

        self.state.init_segment_sha256 = Some(digest.clone());
        self.persist_checkpoint()?;
        Ok(digest)
    }

    /// Validates and atomically commits a single fMP4 media chunk at `index`.
    ///
    /// `bytes` must begin with a recognized ISO-BMFF fragment box (`styp`, `moof`, `mdat`, `sidx`, `emsg`).
    pub fn commit_chunk(
        &mut self,
        index: u32,
        duration_ms: u64,
        bytes: &[u8],
    ) -> ContainerResult<ChunkRecord> {
        self.ensure_not_finalized()?;
        if index >= self.state.total_chunks {
            return Err(ContainerError::ChunkOutOfRange {
                index,
                total: self.state.total_chunks,
            });
        }
        if bytes.is_empty() {
            return Err(ContainerError::InvalidArgument(
                "chunk payload must not be empty".to_string(),
            ));
        }

        let leading_fourcc = inspect_leading_box_type(bytes)?;
        if !is_valid_fragment_leading_box(leading_fourcc) {
            return Err(ContainerError::Mp4Codec(format!(
                "unsupported leading fragment box `{}`",
                String::from_utf8_lossy(&leading_fourcc)
            )));
        }

        let filename = format!("chunk_{index:06}.m4s");
        let chunk_path = self.staging_dir.join(&filename);
        atomic_write_file(&chunk_path, bytes)?;

        let record = ChunkRecord {
            index,
            filename,
            byte_len: bytes.len() as u64,
            duration_ms,
            sha256_hex: sha256_hex(bytes),
        };

        self.state.completed_chunks.insert(index, record.clone());
        self.persist_checkpoint()?;
        Ok(record)
    }

    /// Re-hashes `init.mp4` (if committed) and every recorded chunk against `checkpoint.json`.
    pub fn verify_all_committed(&self) -> ContainerResult<()> {
        if let Some(expected_init) = &self.state.init_segment_sha256 {
            let init_path = self.staging_dir.join(INIT_SEGMENT_FILENAME);
            verify_file_sha256(&init_path, INIT_SEGMENT_FILENAME, expected_init)?;
        }

        for record in self.state.completed_chunks.values() {
            let chunk_path = self.staging_dir.join(&record.filename);
            verify_file_sha256(&chunk_path, &record.filename, &record.sha256_hex)?;
        }

        Ok(())
    }

    /// Verifies completeness and SHA-256 integrity, then atomically assembles the final MP4 file.
    pub fn finalize(&mut self, output_path: impl AsRef<Path>) -> ContainerResult<u64> {
        self.ensure_not_finalized()?;

        let completed = self.state.completed_chunks.len() as u32;
        let init_present = self.state.init_segment_sha256.is_some();
        if !init_present || completed != self.state.total_chunks {
            return Err(ContainerError::IncompleteExport {
                completed,
                total: self.state.total_chunks,
                init_present,
            });
        }

        self.verify_all_committed()?;

        let output_path = output_path.as_ref();
        if let Some(parent) = output_path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).map_err(|err| ContainerError::io(parent, err))?;
        }

        let partial_path = sibling_temp_path(output_path, "partial");
        let mut out_file = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(&partial_path)
            .map_err(|err| ContainerError::io(&partial_path, err))?;

        let mut total_written: u64 = 0;

        let init_path = self.staging_dir.join(INIT_SEGMENT_FILENAME);
        total_written += stream_copy(&init_path, &mut out_file)?;

        for index in 0..self.state.total_chunks {
            let record = self.state.completed_chunks.get(&index).ok_or(
                ContainerError::IncompleteExport {
                    completed,
                    total: self.state.total_chunks,
                    init_present,
                },
            )?;
            let chunk_path = self.staging_dir.join(&record.filename);
            total_written += stream_copy(&chunk_path, &mut out_file)?;
        }

        out_file
            .sync_all()
            .map_err(|err| ContainerError::io(&partial_path, err))?;
        drop(out_file);

        fs::rename(&partial_path, output_path)
            .map_err(|err| ContainerError::io(output_path, err))?;

        self.state.finalized = true;
        self.persist_checkpoint()?;
        Ok(total_written)
    }

    fn ensure_not_finalized(&self) -> ContainerResult<()> {
        if self.state.finalized {
            return Err(ContainerError::AlreadyFinalized {
                job_id: self.state.job_id.clone(),
            });
        }
        Ok(())
    }

    fn persist_checkpoint(&self) -> ContainerResult<()> {
        let checkpoint_path = self.staging_dir.join(CHECKPOINT_FILENAME);
        let serialized = serde_json::to_vec_pretty(&self.state).map_err(|err| {
            ContainerError::CheckpointCorrupted(format!("failed to serialize checkpoint: {err}"))
        })?;
        atomic_write_file(&checkpoint_path, &serialized)
    }
}

fn validate_state_matches_config(
    state: &CheckpointState,
    config: &ExportJobConfig,
) -> ContainerResult<()> {
    if state.schema_version != CHECKPOINT_SCHEMA_VERSION {
        return Err(ContainerError::CheckpointCorrupted(format!(
            "unsupported schema_version {} (expected {CHECKPOINT_SCHEMA_VERSION})",
            state.schema_version
        )));
    }
    if state.job_id != config.job_id {
        return Err(ContainerError::CheckpointCorrupted(format!(
            "job_id mismatch: checkpoint has `{}`, requested `{}`",
            state.job_id, config.job_id
        )));
    }
    if state.total_chunks != config.total_chunks {
        return Err(ContainerError::CheckpointCorrupted(format!(
            "total_chunks mismatch: checkpoint has {}, requested {}",
            state.total_chunks, config.total_chunks
        )));
    }
    if state.profile != config.profile {
        return Err(ContainerError::CheckpointCorrupted(format!(
            "container profile mismatch: checkpoint has {:?}, requested {:?}",
            state.profile, config.profile
        )));
    }
    for (&map_index, record) in &state.completed_chunks {
        if map_index != record.index || record.index >= state.total_chunks {
            return Err(ContainerError::CheckpointCorrupted(format!(
                "invalid chunk index {map_index} / {} (total {})",
                record.index, state.total_chunks
            )));
        }
        let expected_filename = format!("chunk_{:06}.m4s", record.index);
        if record.filename != expected_filename {
            return Err(ContainerError::CheckpointCorrupted(format!(
                "unsafe chunk filename `{}` (expected `{expected_filename}`)",
                record.filename
            )));
        }
    }
    Ok(())
}

fn atomic_write_file(target: &Path, bytes: &[u8]) -> ContainerResult<()> {
    let temp_path = sibling_temp_path(target, "tmp");
    let mut file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(&temp_path)
        .map_err(|err| ContainerError::io(&temp_path, err))?;
    file.write_all(bytes)
        .map_err(|err| ContainerError::io(&temp_path, err))?;
    file.sync_all()
        .map_err(|err| ContainerError::io(&temp_path, err))?;
    drop(file);
    fs::rename(&temp_path, target).map_err(|err| ContainerError::io(target, err))
}

fn sibling_temp_path(target: &Path, suffix: &str) -> PathBuf {
    let file_name = target
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("artifact");
    target.with_file_name(format!(".{file_name}.{suffix}"))
}

fn stream_copy(src_path: &Path, dst: &mut File) -> ContainerResult<u64> {
    let mut src = File::open(src_path).map_err(|err| ContainerError::io(src_path, err))?;
    let mut buffer = [0_u8; 64 * 1024];
    let mut copied: u64 = 0;
    loop {
        let read_bytes = src
            .read(&mut buffer)
            .map_err(|err| ContainerError::io(src_path, err))?;
        if read_bytes == 0 {
            break;
        }
        dst.write_all(&buffer[..read_bytes])
            .map_err(|err| ContainerError::io(src_path, err))?;
        copied += read_bytes as u64;
    }
    Ok(copied)
}

fn verify_file_sha256(path: &Path, item_name: &str, expected_hex: &str) -> ContainerResult<()> {
    let mut file = File::open(path).map_err(|err| ContainerError::io(path, err))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 64 * 1024];
    loop {
        let read_bytes = file
            .read(&mut buffer)
            .map_err(|err| ContainerError::io(path, err))?;
        if read_bytes == 0 {
            break;
        }
        hasher.update(&buffer[..read_bytes]);
    }
    let actual_hex = encode_hex(&hasher.finalize());
    if actual_hex != expected_hex {
        return Err(ContainerError::IntegrityMismatch {
            item: item_name.to_string(),
            expected: expected_hex.to_string(),
            actual: actual_hex,
        });
    }
    Ok(())
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    encode_hex(&digest)
}

fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}
