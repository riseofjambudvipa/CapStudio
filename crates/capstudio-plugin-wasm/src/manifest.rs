// SPDX-License-Identifier: Apache-2.0

//! `.vskill` plugin manifest schema, capability declarations, and fail-closed SHA-256 verification.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::PluginWasmError;

const SHA256_BYTE_LEN: usize = 32;
const SHA256_HEX_LEN: usize = SHA256_BYTE_LEN * 2;

/// Explicit capability declarations for a `.vskill` WebAssembly plugin.
///
/// The CapStudio sandbox is deny-by-default: network, raw filesystem, and process spawning
/// are disabled by default and rejected fail-closed if requested.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VskillCapabilities {
    /// Permits calling the minimal `capstudio::log_metric(i32, i64)` host telemetry ABI.
    #[serde(default = "default_true")]
    pub allow_metrics_logging: bool,

    /// Network access (sockets, HTTP, DNS). Permanently denied by the offline sandbox.
    #[serde(default)]
    pub allow_network: bool,

    /// Raw filesystem access. Permanently denied by the sandbox.
    #[serde(default)]
    pub allow_raw_filesystem: bool,

    /// Subprocess spawning. Permanently denied by the sandbox.
    #[serde(default)]
    pub allow_process_spawn: bool,
}

impl Default for VskillCapabilities {
    fn default() -> Self {
        Self {
            allow_metrics_logging: true,
            allow_network: false,
            allow_raw_filesystem: false,
            allow_process_spawn: false,
        }
    }
}

/// Declarative manifest accompanying a `.vskill` WebAssembly binary payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VskillManifest {
    /// Unique reverse-DNS or slug identifier for the plugin (e.g., `com.capstudio.luma-meter`).
    pub id: String,

    /// Human-readable plugin name.
    pub name: String,

    /// Semantic version string of the plugin.
    pub version: String,

    /// Expected 64-character hex SHA-256 digest of the `.wasm` payload.
    pub wasm_sha256: String,

    /// Default exported entry function name (defaults to `"run"`).
    #[serde(default = "default_entry_export")]
    pub entry_export: String,

    /// Explicit capability declarations (zero network, zero raw filesystem by default).
    #[serde(default)]
    pub capabilities: VskillCapabilities,
}

impl VskillManifest {
    /// Parses a [`VskillManifest`] from JSON and validates its fields and capabilities.
    pub fn from_json(json: &str) -> Result<Self, PluginWasmError> {
        let manifest: Self = serde_json::from_str(json)
            .map_err(|err| PluginWasmError::InvalidManifest(err.to_string()))?;
        manifest.validate()?;
        Ok(manifest)
    }

    /// Validates required metadata fields, SHA-256 hex syntax, and fail-closed capability rules.
    pub fn validate(&self) -> Result<(), PluginWasmError> {
        if self.id.trim().is_empty() {
            return Err(PluginWasmError::InvalidManifest(
                "field 'id' must not be empty".to_string(),
            ));
        }
        if self.name.trim().is_empty() {
            return Err(PluginWasmError::InvalidManifest(
                "field 'name' must not be empty".to_string(),
            ));
        }
        if self.version.trim().is_empty() {
            return Err(PluginWasmError::InvalidManifest(
                "field 'version' must not be empty".to_string(),
            ));
        }
        if self.entry_export.trim().is_empty() {
            return Err(PluginWasmError::InvalidManifest(
                "field 'entry_export' must not be empty".to_string(),
            ));
        }

        let _ = decode_sha256_hex(&self.wasm_sha256)?;

        if self.capabilities.allow_network {
            return Err(PluginWasmError::CapabilityDenied {
                capability: "allow_network".to_string(),
                reason: "network access is forbidden in the CapStudio .vskill sandbox".to_string(),
            });
        }
        if self.capabilities.allow_raw_filesystem {
            return Err(PluginWasmError::CapabilityDenied {
                capability: "allow_raw_filesystem".to_string(),
                reason: "raw filesystem access is forbidden in the CapStudio .vskill sandbox"
                    .to_string(),
            });
        }
        if self.capabilities.allow_process_spawn {
            return Err(PluginWasmError::CapabilityDenied {
                capability: "allow_process_spawn".to_string(),
                reason: "process spawning is forbidden in the CapStudio .vskill sandbox"
                    .to_string(),
            });
        }

        Ok(())
    }

    /// Verifies that `wasm_bytes` matches `self.wasm_sha256` using a constant-time digest check.
    ///
    /// Fails closed on empty/malformed hex digests or any byte mismatch.
    pub fn verify_wasm_sha256(&self, wasm_bytes: &[u8]) -> Result<(), PluginWasmError> {
        let expected_bytes = decode_sha256_hex(&self.wasm_sha256)?;
        let actual_digest = Sha256::digest(wasm_bytes);

        let mut diff: u8 = 0;
        for (a, b) in expected_bytes.iter().zip(actual_digest.iter()) {
            diff |= a ^ b;
        }

        if diff != 0 {
            return Err(PluginWasmError::Sha256Mismatch {
                expected: self.wasm_sha256.trim().to_ascii_lowercase(),
                actual: encode_hex_lower(&actual_digest),
            });
        }

        Ok(())
    }
}

/// Computes the lowercase 64-character hexadecimal SHA-256 digest of a `.wasm` payload.
#[must_use]
pub fn compute_wasm_sha256_hex(wasm_bytes: &[u8]) -> String {
    let digest = Sha256::digest(wasm_bytes);
    encode_hex_lower(&digest)
}

fn default_true() -> bool {
    true
}

fn default_entry_export() -> String {
    "run".to_string()
}

fn decode_sha256_hex(input: &str) -> Result<[u8; SHA256_BYTE_LEN], PluginWasmError> {
    let trimmed = input.trim();
    if trimmed.len() != SHA256_HEX_LEN || !trimmed.is_ascii() {
        return Err(PluginWasmError::InvalidSha256Hex {
            value: input.to_string(),
        });
    }

    let bytes = trimmed.as_bytes();
    let mut out = [0u8; SHA256_BYTE_LEN];
    for (idx, chunk) in bytes.as_chunks::<2>().0.iter().enumerate() {
        let hi = hex_nibble(chunk[0]).ok_or_else(|| PluginWasmError::InvalidSha256Hex {
            value: input.to_string(),
        })?;
        let lo = hex_nibble(chunk[1]).ok_or_else(|| PluginWasmError::InvalidSha256Hex {
            value: input.to_string(),
        })?;
        out[idx] = (hi << 4) | lo;
    }
    Ok(out)
}

fn hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn encode_hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}
