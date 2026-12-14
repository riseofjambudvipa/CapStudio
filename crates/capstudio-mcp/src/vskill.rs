// SPDX-License-Identifier: Apache-2.0

//! Ed25519 cryptographic signing and strict verification for CapStudio `.vskill` bundles.

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};

use crate::error::{McpError, McpResult};

const VSKILL_SIGNING_DOMAIN: &[u8] = b"capstudio-vskill-v1\0";

/// Declarative metadata for a signed CapStudio `.vskill` automation package.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VSkillManifest {
    /// Unique reverse-DNS skill identifier (e.g. `"org.capstudio.auto_broll"`).
    pub skill_id: String,
    /// Semantic version of the `.vskill` package.
    pub version: String,
    /// Publisher or author name.
    pub author: String,
    /// Declared least-privilege MCP tool capabilities requested by the skill.
    pub capabilities: Vec<String>,
    /// Minimum required CapStudio core version.
    pub min_capstudio_version: String,
}

/// Signed `.vskill` package verified prior to loading into CapStudio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedVSkillBundle {
    /// Declared skill manifest.
    pub manifest: VSkillManifest,
    /// Skill definition payload (e.g. JSON workflow or Rhai/MCP recipe).
    pub payload: Vec<u8>,
    /// Hex-encoded 32-byte Ed25519 verifying public key.
    pub public_key_hex: String,
    /// Hex-encoded 64-byte Ed25519 signature over domain-separated manifest + payload.
    pub signature_hex: String,
}

/// Signs a `.vskill` manifest and payload with a 32-byte Ed25519 secret seed.
pub fn sign_vskill_bundle(
    manifest: VSkillManifest,
    payload: Vec<u8>,
    signing_key_seed: &[u8; 32],
) -> McpResult<SignedVSkillBundle> {
    validate_manifest(&manifest)?;
    let signing_key = SigningKey::from_bytes(signing_key_seed);
    let message = canonical_signing_bytes(&manifest, &payload)?;
    let signature: Signature = signing_key.sign(&message);
    let verifying_key = signing_key.verifying_key();

    Ok(SignedVSkillBundle {
        manifest,
        payload,
        public_key_hex: encode_hex(verifying_key.as_bytes()),
        signature_hex: encode_hex(&signature.to_bytes()),
    })
}

/// Verifies that `bundle` is signed by a trusted public key using strict Ed25519 verification.
///
/// Uses `VerifyingKey::verify_strict` to reject small-order / malleable signatures.
pub fn verify_vskill_bundle(
    bundle: &SignedVSkillBundle,
    trusted_public_keys_hex: &[&str],
) -> McpResult<()> {
    validate_manifest(&bundle.manifest)?;

    let normalized_pk = bundle.public_key_hex.trim().to_ascii_lowercase();
    let trusted = trusted_public_keys_hex
        .iter()
        .any(|key| key.trim().eq_ignore_ascii_case(&normalized_pk));
    if !trusted {
        return Err(McpError::InvalidSkillSignature(
            "signer public key is not in the trusted key set".to_string(),
        ));
    }

    let pk_bytes = decode_hex_array::<32>(&normalized_pk).map_err(|reason| {
        McpError::InvalidSkillSignature(format!("invalid public_key_hex: {reason}"))
    })?;
    let sig_bytes = decode_hex_array::<64>(&bundle.signature_hex).map_err(|reason| {
        McpError::InvalidSkillSignature(format!("invalid signature_hex: {reason}"))
    })?;

    let verifying_key = VerifyingKey::from_bytes(&pk_bytes).map_err(|err| {
        McpError::InvalidSkillSignature(format!("malformed Ed25519 public key: {err}"))
    })?;
    let signature = Signature::from_bytes(&sig_bytes);

    let message = canonical_signing_bytes(&bundle.manifest, &bundle.payload)?;
    verifying_key
        .verify_strict(&message, &signature)
        .map_err(|err| {
            McpError::InvalidSkillSignature(format!("Ed25519 strict verification failed: {err}"))
        })?;

    Ok(())
}

fn validate_manifest(manifest: &VSkillManifest) -> McpResult<()> {
    if manifest.skill_id.trim().is_empty() || manifest.version.trim().is_empty() {
        return Err(McpError::InvalidArgument(
            "vskill manifest skill_id and version must not be empty".to_string(),
        ));
    }
    Ok(())
}

fn canonical_signing_bytes(manifest: &VSkillManifest, payload: &[u8]) -> McpResult<Vec<u8>> {
    let manifest_bytes = serde_json::to_vec(manifest).map_err(|err| {
        McpError::InvalidArgument(format!("failed to serialize vskill manifest: {err}"))
    })?;
    let mut out = Vec::with_capacity(
        VSKILL_SIGNING_DOMAIN.len() + manifest_bytes.len() + 1 + payload.len(),
    );
    out.extend_from_slice(VSKILL_SIGNING_DOMAIN);
    out.extend_from_slice(&manifest_bytes);
    out.push(0);
    out.extend_from_slice(payload);
    Ok(out)
}

fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn decode_hex_array<const N: usize>(hex: &str) -> Result<[u8; N], String> {
    let trimmed = hex.trim();
    if trimmed.len() != N * 2 {
        return Err(format!(
            "expected {} hex chars, got {}",
            N * 2,
            trimmed.len()
        ));
    }
    let mut out = [0_u8; N];
    let bytes = trimmed.as_bytes();
    for i in 0..N {
        let hi = hex_nibble(bytes[2 * i])?;
        let lo = hex_nibble(bytes[2 * i + 1])?;
        out[i] = (hi << 4) | lo;
    }
    Ok(out)
}

fn hex_nibble(byte: u8) -> Result<u8, String> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        _ => Err(format!("invalid hex byte 0x{byte:02x}")),
    }
}
