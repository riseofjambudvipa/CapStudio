// SPDX-License-Identifier: Apache-2.0

//! Deterministic `.capstudio` portable project archive packager & verifier.
//!
//! Entries are sorted lexicographically by canonical UTF-8 path (`BTreeMap`) so identical
//! project inputs always produce bit-for-bit identical archive bytes and Merkle digests.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::{PackagingError, PackagingResult};
use crate::path_guard::NormalizedArchivePath;

/// 8-byte binary magic prefix identifying a CapStudio portable archive (`CAPSARC1`).
pub const ARCHIVE_MAGIC: &[u8; 8] = b"CAPSARC1";

/// Safety limits protecting against zip-bomb / resource exhaustion attacks during pack/unpack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArchiveLimits {
    /// Maximum number of entries allowed in a single archive.
    pub max_entries: usize,
    /// Maximum cumulative uncompressed payload bytes allowed.
    pub max_total_bytes: usize,
}

impl Default for ArchiveLimits {
    fn default() -> Self {
        Self {
            max_entries: 10_000,
            max_total_bytes: 512 * 1024 * 1024, // 512 MiB
        }
    }
}

/// Deterministic metadata entry recorded in `CapStudioArchiveManifest`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveEntryRecord {
    /// Canonical forward-slash relative path inside the `.capstudio` archive.
    pub path: NormalizedArchivePath,
    /// Uncompressed payload length in bytes.
    pub size_bytes: u64,
    /// Lowercase hex SHA-256 digest of the entry payload.
    pub sha256_hex: String,
}

/// Top-level manifest embedded at the start of every `.capstudio` portable archive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapStudioArchiveManifest {
    /// Portable archive schema version (`"1.0"`).
    pub format_version: String,
    /// Unique project identifier.
    pub project_id: String,
    /// Creator application version string (`"CapStudio 0.1.0"`).
    pub created_by: String,
    /// Deterministically sorted list of archive entries.
    pub entries: Vec<ArchiveEntryRecord>,
    /// Deterministic SHA-256 digest over the sorted `(path, size, sha256)` table.
    pub archive_digest_hex: String,
}

/// An unpacked and integrity-verified `.capstudio` archive in memory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnpackedArchive {
    /// Verified manifest header.
    pub manifest: CapStudioArchiveManifest,
    /// Deterministically ordered map of normalized path -> verified payload bytes.
    pub files: BTreeMap<NormalizedArchivePath, Vec<u8>>,
}

/// Builder that packs project files into a deterministic, Zip-Slip-free `.capstudio` archive.
pub struct PortableArchivePackager {
    project_id: String,
    limits: ArchiveLimits,
    entries: BTreeMap<NormalizedArchivePath, Vec<u8>>,
    total_bytes: usize,
}

impl PortableArchivePackager {
    /// Creates a new packager for `project_id` with the given resource limits.
    pub fn new(project_id: impl Into<String>, limits: ArchiveLimits) -> PackagingResult<Self> {
        let project_id = project_id.into();
        if project_id.trim().is_empty() {
            return Err(PackagingError::InvalidArchive {
                reason: "project_id cannot be empty".to_owned(),
            });
        }
        Ok(Self {
            project_id,
            limits,
            entries: BTreeMap::new(),
            total_bytes: 0,
        })
    }

    /// Validates `raw_path` via `NormalizedArchivePath` and stages `payload` for packing.
    pub fn add_file(&mut self, raw_path: &str, payload: Vec<u8>) -> PackagingResult<()> {
        let path = NormalizedArchivePath::parse(raw_path)?;
        if self.entries.contains_key(&path) {
            return Err(PackagingError::DuplicateEntry {
                path: path.as_str().to_owned(),
            });
        }
        if self.entries.len() >= self.limits.max_entries {
            return Err(PackagingError::SizeLimitExceeded {
                reason: format!("entry count exceeds limit of {}", self.limits.max_entries),
            });
        }
        let next_total = self
            .total_bytes
            .checked_add(payload.len())
            .ok_or_else(|| PackagingError::SizeLimitExceeded {
                reason: "archive byte count overflowed usize".to_owned(),
            })?;
        if next_total > self.limits.max_total_bytes {
            return Err(PackagingError::SizeLimitExceeded {
                reason: format!(
                    "total payload {next_total} bytes exceeds limit of {} bytes",
                    self.limits.max_total_bytes
                ),
            });
        }
        self.total_bytes = next_total;
        self.entries.insert(path, payload);
        Ok(())
    }

    /// Serializes all staged files in deterministic lexicographical order into a
    /// self-contained `.capstudio` binary archive.
    pub fn build_bytes(&self) -> PackagingResult<(CapStudioArchiveManifest, Vec<u8>)> {
        if self.entries.is_empty() {
            return Err(PackagingError::InvalidArchive {
                reason: "cannot build an empty .capstudio archive".to_owned(),
            });
        }

        let mut records = Vec::with_capacity(self.entries.len());
        let mut digest_entries = Vec::with_capacity(self.entries.len());

        for (path, bytes) in &self.entries {
            let digest = sha256_hex(bytes);
            let size_bytes = bytes.len() as u64;
            digest_entries.push((path.as_str().to_owned(), size_bytes, digest.clone()));

            records.push(ArchiveEntryRecord {
                path: path.clone(),
                size_bytes,
                sha256_hex: digest,
            });
        }

        let archive_digest_hex = compute_archive_digest(
            &self.project_id,
            digest_entries
                .iter()
                .map(|(p, s, d)| (p.as_str(), *s, d.as_str())),
        );

        let manifest = CapStudioArchiveManifest {
            format_version: "1.0".to_owned(),
            project_id: self.project_id.clone(),
            created_by: "CapStudio 0.1.0".to_owned(),
            entries: records,
            archive_digest_hex,
        };

        let manifest_json = serde_json::to_vec(&manifest)
            .map_err(|e| PackagingError::Serialization(e.to_string()))?;
        let manifest_len = u32::try_from(manifest_json.len()).map_err(|_| {
            PackagingError::SizeLimitExceeded {
                reason: "manifest JSON exceeds 4 GiB".to_owned(),
            }
        })?;

        let total_cap = 12usize
            .checked_add(manifest_json.len())
            .and_then(|v| v.checked_add(self.total_bytes))
            .ok_or_else(|| PackagingError::SizeLimitExceeded {
                reason: "archive byte size overflowed".to_owned(),
            })?;
        let mut out = Vec::with_capacity(total_cap);
        out.extend_from_slice(ARCHIVE_MAGIC);
        out.extend_from_slice(&manifest_len.to_be_bytes());
        out.extend_from_slice(&manifest_json);

        for bytes in self.entries.values() {
            out.extend_from_slice(bytes);
        }

        Ok((manifest, out))
    }
}

/// Unpacks a `.capstudio` binary archive, re-validating every path against Zip-Slip,
/// enforcing `limits`, verifying sorted order, and checking every entry's SHA-256 digest.
pub fn unpack_and_verify(bytes: &[u8], limits: ArchiveLimits) -> PackagingResult<UnpackedArchive> {
    if bytes.len() < 12 || &bytes[..8] != ARCHIVE_MAGIC {
        return Err(PackagingError::InvalidArchive {
            reason: "missing or invalid CAPSARC1 archive magic header".to_owned(),
        });
    }

    const MAX_ARCHIVE_MANIFEST_BYTES: usize = 16 * 1024 * 1024;
    let manifest_len = u32::from_be_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
    if manifest_len > MAX_ARCHIVE_MANIFEST_BYTES {
        return Err(PackagingError::SizeLimitExceeded {
            reason: format!("archive manifest {manifest_len} bytes exceeds {MAX_ARCHIVE_MANIFEST_BYTES} byte limit"),
        });
    }
    let manifest_end = 12usize
        .checked_add(manifest_len)
        .ok_or_else(|| PackagingError::InvalidArchive {
            reason: "manifest length overflowed".to_owned(),
        })?;
    if manifest_end > bytes.len() {
        return Err(PackagingError::InvalidArchive {
            reason: "truncated manifest header".to_owned(),
        });
    }

    let manifest: CapStudioArchiveManifest = serde_json::from_slice(&bytes[12..manifest_end])
        .map_err(|e| PackagingError::Serialization(e.to_string()))?;

    if manifest.format_version != "1.0" {
        return Err(PackagingError::InvalidArchive {
            reason: format!(
                "unsupported archive format_version `{}`",
                manifest.format_version
            ),
        });
    }

    if manifest.entries.is_empty() {
        return Err(PackagingError::InvalidArchive {
            reason: "archive manifest contains no entries".to_owned(),
        });
    }

    if manifest.entries.len() > limits.max_entries {
        return Err(PackagingError::SizeLimitExceeded {
            reason: format!(
                "manifest entry count {} exceeds limit {}",
                manifest.entries.len(),
                limits.max_entries
            ),
        });
    }

    let mut files = BTreeMap::new();
    let mut cursor = manifest_end;
    let mut total_unpacked = 0usize;
    let mut prev_path: Option<NormalizedArchivePath> = None;

    for record in &manifest.entries {
        // Re-validate every deserialized path against Zip-Slip!
        let safe_path = NormalizedArchivePath::parse(record.path.as_str())?;
        if let Some(prev) = &prev_path
            && safe_path <= *prev
        {
            return Err(PackagingError::InvalidArchive {
                reason: format!(
                    "manifest entries are not strictly sorted/unique at `{}`",
                    safe_path.as_str()
                ),
            });
        }
        prev_path = Some(safe_path.clone());

        let entry_len = usize::try_from(record.size_bytes).map_err(|_| {
            PackagingError::SizeLimitExceeded {
                reason: "entry size overflows usize".to_owned(),
            }
        })?;
        total_unpacked = total_unpacked
            .checked_add(entry_len)
            .ok_or_else(|| PackagingError::SizeLimitExceeded {
                reason: "unpacked byte count overflowed".to_owned(),
            })?;
        if total_unpacked > limits.max_total_bytes {
            return Err(PackagingError::SizeLimitExceeded {
                reason: format!(
                    "archive payload {} bytes exceeds unpack limit {} bytes",
                    total_unpacked, limits.max_total_bytes
                ),
            });
        }
        let end = cursor
            .checked_add(entry_len)
            .ok_or_else(|| PackagingError::InvalidArchive {
                reason: "entry offset overflowed".to_owned(),
            })?;
        if end > bytes.len() {
            return Err(PackagingError::InvalidArchive {
                reason: format!("truncated payload for `{}`", safe_path.as_str()),
            });
        }

        let payload = &bytes[cursor..end];
        let actual_hex = sha256_hex(payload);
        if actual_hex != record.sha256_hex {
            return Err(PackagingError::ChecksumMismatch {
                path: safe_path.as_str().to_owned(),
                expected: record.sha256_hex.clone(),
                actual: actual_hex,
            });
        }
        files.insert(safe_path, payload.to_vec());
        cursor = end;
    }

    if cursor != bytes.len() {
        return Err(PackagingError::InvalidArchive {
            reason: "unexpected trailing bytes after last archive entry".to_owned(),
        });
    }

    let expected_digest = compute_archive_digest(
        &manifest.project_id,
        manifest
            .entries
            .iter()
            .map(|r| (r.path.as_str(), r.size_bytes, r.sha256_hex.as_str())),
    );
    if manifest.archive_digest_hex != expected_digest {
        return Err(PackagingError::ChecksumMismatch {
            path: "<archive-manifest>".to_owned(),
            expected: manifest.archive_digest_hex,
            actual: expected_digest,
        });
    }

    Ok(UnpackedArchive { manifest, files })
}

fn compute_archive_digest<'a>(
    project_id: &str,
    entries: impl Iterator<Item = (&'a str, u64, &'a str)>,
) -> String {
    let mut merkle_hasher = Sha256::new();
    merkle_hasher.update(b"capstudio.archive.v1:");
    merkle_hasher.update(project_id.as_bytes());
    merkle_hasher.update(b"\n");
    for (path, size_bytes, digest_hex) in entries {
        merkle_hasher.update(path.as_bytes());
        merkle_hasher.update(b":");
        merkle_hasher.update(size_bytes.to_be_bytes());
        merkle_hasher.update(b":");
        merkle_hasher.update(digest_hex.as_bytes());
        merkle_hasher.update(b"\n");
    }
    hex_encode(&merkle_hasher.finalize())
}

/// Computes lowercase hex SHA-256 of `data`.
#[must_use]
pub fn sha256_hex(data: &[u8]) -> String {
    hex_encode(&Sha256::digest(data))
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}
