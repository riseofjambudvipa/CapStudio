// SPDX-License-Identifier: Apache-2.0

//! Cryptographic `.vskill` bundle verifier using SHA-256 content addressing and strict Ed25519.

use std::collections::BTreeMap;

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::{SkillsError, SkillsResult};
use crate::markdown_loader::{validate_permissive_license, validate_skill_id};

/// Domain-separated signing prefix preventing cross-protocol signature replay.
const VSKILL_SIGNING_DOMAIN: &str = "capstudio-vskill-v1";

/// Sandboxed capability requested by a `.vskill` bundle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SkillPermission {
    ReadTimeline,
    EmitCode2VideoScene,
    ReadBrandKit,
    WriteLocalExport,
    NetworkAccess,
}

impl SkillPermission {
    /// Stable permission label for audit logs and sandbox errors.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ReadTimeline => "read_timeline",
            Self::EmitCode2VideoScene => "emit_code2video_scene",
            Self::ReadBrandKit => "read_brand_kit",
            Self::WriteLocalExport => "write_local_export",
            Self::NetworkAccess => "network_access",
        }
    }
}

/// Signed metadata manifest embedded in a `.vskill` package.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VskillManifest {
    pub skill_id: String,
    pub version: String,
    pub license: String,
    pub publisher_key_id: String,
    pub payload_sha256_hex: String,
    pub requested_permissions: Vec<SkillPermission>,
}

/// Portable `.vskill` bundle containing manifest, `SKILL.md`, optional `Motion.md`, and signature.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VskillBundle {
    pub manifest: VskillManifest,
    pub skill_markdown: String,
    pub motion_markdown: Option<String>,
    /// 64-byte Ed25519 signature encoded as 128 lowercase hex characters.
    pub signature_hex: String,
}

/// Computes the deterministic SHA-256 hex digest over `skill_markdown` and optional `motion_markdown`.
#[must_use]
pub fn compute_vskill_payload_sha256(
    skill_markdown: &str,
    motion_markdown: Option<&str>,
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"SKILL.md\0");
    hasher.update((skill_markdown.len() as u64).to_le_bytes());
    hasher.update(skill_markdown.as_bytes());
    match motion_markdown {
        Some(motion) => {
            hasher.update(b"\0Motion.md:present\0");
            hasher.update((motion.len() as u64).to_le_bytes());
            hasher.update(motion.as_bytes());
        }
        None => {
            hasher.update(b"\0Motion.md:absent\0");
        }
    }
    hex_encode(&hasher.finalize())
}

/// Builds the canonical signing message authenticated by Ed25519.
#[must_use]
pub fn canonical_signing_message(manifest: &VskillManifest) -> Vec<u8> {
    let perms = manifest
        .requested_permissions
        .iter()
        .map(|p| p.as_str())
        .collect::<Vec<_>>()
        .join(",");
    let fields: [&str; 7] = [
        VSKILL_SIGNING_DOMAIN,
        &manifest.skill_id,
        &manifest.version,
        &manifest.license,
        &manifest.publisher_key_id,
        &manifest.payload_sha256_hex,
        &perms,
    ];
    let mut out = Vec::new();
    for field in fields {
        let len = field.len().to_string();
        out.extend_from_slice(len.as_bytes());
        out.push(b':');
        out.extend_from_slice(field.as_bytes());
        out.push(b'\n');
    }
    out
}

/// Signs a `.vskill` bundle deterministically with an Ed25519 `SigningKey`.
#[must_use]
pub fn sign_vskill_bundle(
    signing_key: &SigningKey,
    mut manifest: VskillManifest,
    skill_markdown: String,
    motion_markdown: Option<String>,
) -> VskillBundle {
    manifest.payload_sha256_hex =
        compute_vskill_payload_sha256(&skill_markdown, motion_markdown.as_deref());
    let message = canonical_signing_message(&manifest);
    let signature = signing_key.sign(&message);
    VskillBundle {
        manifest,
        skill_markdown,
        motion_markdown,
        signature_hex: hex_encode(&signature.to_bytes()),
    }
}

/// Keyring of trusted Ed25519 publisher verifying keys.
#[derive(Debug, Default, Clone)]
pub struct TrustedSkillKeyring {
    keys: BTreeMap<String, VerifyingKey>,
}

impl TrustedSkillKeyring {
    /// Creates an empty keyring.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a trusted publisher `VerifyingKey` under `key_id`.
    pub fn add_publisher(&mut self, key_id: impl Into<String>, key: VerifyingKey) {
        self.keys.insert(key_id.into(), key);
    }

    /// Performs full Zero-GPL, SHA-256 content-address, and strict Ed25519 verification.
    pub fn verify_bundle(&self, bundle: &VskillBundle) -> SkillsResult<()> {
        validate_skill_id(&bundle.manifest.skill_id)?;
        validate_permissive_license(&bundle.manifest.license)?;

        let verifying_key = self
            .keys
            .get(&bundle.manifest.publisher_key_id)
            .ok_or_else(|| SkillsError::UntrustedPublisher {
                key_id: bundle.manifest.publisher_key_id.clone(),
            })?;

        let actual_hash = compute_vskill_payload_sha256(
            &bundle.skill_markdown,
            bundle.motion_markdown.as_deref(),
        );
        if actual_hash != bundle.manifest.payload_sha256_hex {
            return Err(SkillsError::PayloadHashMismatch {
                expected: bundle.manifest.payload_sha256_hex.clone(),
                actual: actual_hash,
            });
        }

        let sig_bytes = hex_decode_64(&bundle.signature_hex).ok_or_else(|| {
            SkillsError::InvalidSignature {
                skill_id: bundle.manifest.skill_id.clone(),
            }
        })?;
        let signature = Signature::from_bytes(&sig_bytes);
        let message = canonical_signing_message(&bundle.manifest);
        verifying_key
            .verify_strict(&message, &signature)
            .map_err(|_| SkillsError::InvalidSignature {
                skill_id: bundle.manifest.skill_id.clone(),
            })
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0F) as usize] as char);
    }
    out
}

fn hex_decode_64(hex: &str) -> Option<[u8; 64]> {
    if hex.len() != 128 {
        return None;
    }
    let mut out = [0_u8; 64];
    let bytes = hex.as_bytes();
    for i in 0..64 {
        let hi = from_hex_digit(bytes[i * 2])?;
        let lo = from_hex_digit(bytes[i * 2 + 1])?;
        out[i] = (hi << 4) | lo;
    }
    Some(out)
}

fn from_hex_digit(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}
