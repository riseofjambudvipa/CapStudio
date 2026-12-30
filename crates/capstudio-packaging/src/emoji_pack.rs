// SPDX-License-Identifier: Apache-2.0

//! `ADR-005` Downloadable Ultra-HD Emoji Pack verifier and installer (`pack.json`,
//! Zero-GPL license allowlist, `typed-path` Zip-Slip guard, and SHA-256 verification).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::archive::sha256_hex;
use crate::error::{PackagingError, PackagingResult};
use crate::path_guard::NormalizedArchivePath;

/// Permissive licenses allowed for downloadable Ultra-HD Emoji Packs (Zero-GPL).
const ALLOWED_PACK_LICENSES: &[&str] = &["Apache-2.0", "MIT", "CC-BY-4.0", "CC0-1.0", "OFL-1.1"];

/// A single dual-resolution emoji asset entry inside `pack.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmojiAssetEntry {
    /// Unicode codepoint sequence (for example `"1f525"` for 🔥).
    pub codepoint: String,
    /// Relative path to lightweight preview asset (e.g. `preview/1f525.webp`).
    pub preview_path: String,
    /// Expected SHA-256 hex digest of `preview_path`.
    pub preview_sha256: String,
    /// Relative path to Ultra-HD export asset (e.g. `export/1f525.png` or `.svg`).
    pub export_path: String,
    /// Expected SHA-256 hex digest of `export_path`.
    pub export_sha256: String,
}

/// `ADR-005` `pack.json` descriptor for a downloadable Ultra-HD Emoji Pack.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmojiPackManifest {
    /// Unique pack identifier (e.g. `"fluent-3d-uhd"`, `"twemoji-uhd"`).
    pub pack_id: String,
    /// Human-readable display title.
    pub display_name: String,
    /// Pack schema version (`"1.0"`).
    pub pack_version: String,
    /// SPDX license identifier (must be in the Zero-GPL allowlist).
    pub license: String,
    /// List of dual-resolution emoji assets in this pack.
    pub assets: Vec<EmojiAssetEntry>,
}

/// Verified installation plan returned by [`verify_emoji_pack`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedEmojiPack {
    /// Validated `pack.json` manifest.
    pub manifest: EmojiPackManifest,
    /// Canonical relative asset paths mapped to verified SHA-256 digests.
    pub verified_files: BTreeMap<NormalizedArchivePath, String>,
}

/// Verifies an `ADR-005` `pack.json` manifest and its extracted payload map against
/// Zero-GPL licensing, `typed-path` Zip-Slip guards, and per-asset SHA-256 digests.
pub fn verify_emoji_pack(
    pack_json_bytes: &[u8],
    extracted_files: &BTreeMap<NormalizedArchivePath, Vec<u8>>,
) -> PackagingResult<VerifiedEmojiPack> {
    const MAX_EMOJI_MANIFEST_BYTES: usize = 16 * 1024 * 1024;
    const MAX_EMOJI_ASSETS: usize = 10_000;
    if pack_json_bytes.len() > MAX_EMOJI_MANIFEST_BYTES {
        return Err(PackagingError::SizeLimitExceeded {
            reason: format!("emoji pack manifest {} bytes exceeds {MAX_EMOJI_MANIFEST_BYTES}", pack_json_bytes.len()),
        });
    }
    let manifest: EmojiPackManifest = serde_json::from_slice(pack_json_bytes)
        .map_err(|e| PackagingError::Serialization(e.to_string()))?;

    if manifest.assets.len() > MAX_EMOJI_ASSETS {
        return Err(PackagingError::SizeLimitExceeded {
            reason: format!("emoji pack asset count {} exceeds {MAX_EMOJI_ASSETS}", manifest.assets.len()),
        });
    }
    if manifest.pack_id.trim().is_empty() || manifest.assets.is_empty() {
        return Err(PackagingError::InvalidEmojiPack {
            pack_id: manifest.pack_id.clone(),
            reason: "pack_id and assets list must be non-empty".to_owned(),
        });
    }
    if manifest.pack_version.trim() != "1.0" {
        return Err(PackagingError::InvalidEmojiPack {
            pack_id: manifest.pack_id.clone(),
            reason: format!(
                "unsupported pack_version `{}`; expected `1.0`",
                manifest.pack_version
            ),
        });
    }

    if !ALLOWED_PACK_LICENSES
        .iter()
        .any(|lic| lic.eq_ignore_ascii_case(manifest.license.trim()))
    {
        return Err(PackagingError::InvalidEmojiPack {
            pack_id: manifest.pack_id.clone(),
            reason: format!(
                "license `{}` is rejected by CapStudio Zero-GPL policy",
                manifest.license
            ),
        });
    }

    let mut verified_files = BTreeMap::new();
    for asset in &manifest.assets {
        if asset.codepoint.trim().is_empty() {
            return Err(PackagingError::InvalidEmojiPack {
                pack_id: manifest.pack_id.clone(),
                reason: "emoji asset codepoint cannot be empty".to_owned(),
            });
        }
        verify_asset_file(
            &manifest.pack_id,
            &asset.preview_path,
            &asset.preview_sha256,
            extracted_files,
            &mut verified_files,
        )?;
        verify_asset_file(
            &manifest.pack_id,
            &asset.export_path,
            &asset.export_sha256,
            extracted_files,
            &mut verified_files,
        )?;
    }

    for extra_path in extracted_files.keys() {
        if !verified_files.contains_key(extra_path) {
            return Err(PackagingError::InvalidEmojiPack {
                pack_id: manifest.pack_id.clone(),
                reason: format!("unverified extra file `{}` in emoji pack", extra_path.as_str()),
            });
        }
    }

    Ok(VerifiedEmojiPack {
        manifest,
        verified_files,
    })
}

fn verify_asset_file(
    pack_id: &str,
    raw_path: &str,
    expected_sha256: &str,
    extracted_files: &BTreeMap<NormalizedArchivePath, Vec<u8>>,
    verified_files: &mut BTreeMap<NormalizedArchivePath, String>,
) -> PackagingResult<()> {
    let safe_path = NormalizedArchivePath::parse(raw_path)?;
    let bytes = extracted_files.get(&safe_path).ok_or_else(|| {
        PackagingError::InvalidEmojiPack {
            pack_id: pack_id.to_owned(),
            reason: format!("missing declared emoji asset `{}`", safe_path.as_str()),
        }
    })?;
    let actual = sha256_hex(bytes);
    if !actual.eq_ignore_ascii_case(expected_sha256) {
        return Err(PackagingError::ChecksumMismatch {
            path: safe_path.as_str().to_owned(),
            expected: expected_sha256.to_owned(),
            actual,
        });
    }
    if verified_files.contains_key(&safe_path) {
        return Err(PackagingError::InvalidEmojiPack {
            pack_id: pack_id.to_owned(),
            reason: format!("duplicate emoji asset path `{}`", safe_path.as_str()),
        });
    }
    verified_files.insert(safe_path, actual);
    Ok(())
}
