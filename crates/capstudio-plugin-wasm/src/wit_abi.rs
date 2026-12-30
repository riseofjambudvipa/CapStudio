// SPDX-License-Identifier: Apache-2.0

//! Milestone 39.4B — WIT ABI negotiation, zero-ambient-authority audit,
//! and overflow-checked linear-memory buffer validation for `.vskill` Wasm plugins.

use serde::{Deserialize, Serialize};

use crate::error::{PluginWasmError, PluginWasmResult};

/// Strict import namespace prefixes permitted for pure-compute Wasm effects.
const ALLOWED_IMPORT_PREFIXES: [&str; 2] = ["capstudio:", "capstudio::"];

/// Semantic version triple for the CapStudio WIT plugin ABI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WitAbiVersion {
    /// Breaking ABI generation number (must match between host and guest).
    pub major: u16,
    /// Backwards-compatible feature revision (`guest.minor <= host.minor`).
    pub minor: u16,
    /// Patch revision (informational).
    pub patch: u16,
}

/// Result of auditing guest Wasm imports for zero-ambient-authority compliance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WitCapabilityAudit {
    /// `true` when zero forbidden WASI ambient-authority imports were found.
    pub allowed: bool,
    /// List of offending import identifiers rejected by the audit.
    pub forbidden_imports: Vec<String>,
}

/// Negotiates compatibility between host and guest WIT ABI versions.
///
/// Requires `host.major == guest.major` and `guest.minor <= host.minor`.
pub fn negotiate_wit_abi(host: WitAbiVersion, guest: WitAbiVersion) -> PluginWasmResult<bool> {
    if host.major != guest.major {
        return Ok(false);
    }
    Ok(guest.minor <= host.minor)
}

/// Rejects ambient-authority WASI imports (`filesystem`, `sockets`, `http`, `cli/environment`)
/// for pure-compute plugin effects.
pub fn audit_zero_ambient_authority(imports: &[&str]) -> WitCapabilityAudit {
    let mut forbidden_imports = Vec::new();
    for &imp in imports {
        let trimmed = imp.trim().to_ascii_lowercase();
        let permitted = !trimmed.is_empty()
            && ALLOWED_IMPORT_PREFIXES
                .iter()
                .any(|prefix| trimmed.starts_with(prefix));
        if !permitted {
            forbidden_imports.push(imp.to_owned());
        }
    }
    WitCapabilityAudit {
        allowed: forbidden_imports.is_empty(),
        forbidden_imports,
    }
}

/// Validates an RGBA image buffer descriptor with overflow-checked arithmetic,
/// exact payload length verification, and linear-memory cap enforcement.
pub fn validate_checked_rgba_buffer(
    width: u32,
    height: u32,
    bytes_per_pixel: u32,
    payload_len: usize,
    max_memory_bytes: usize,
) -> PluginWasmResult<usize> {
    if width == 0 || height == 0 || bytes_per_pixel == 0 {
        return Err(PluginWasmError::InvalidConfig(
            "RGBA buffer dimensions and bytes_per_pixel must be non-zero".to_owned(),
        ));
    }
    let pixels = (width as usize)
        .checked_mul(height as usize)
        .ok_or_else(|| {
            PluginWasmError::InvalidConfig("RGBA width*height overflow".to_owned())
        })?;
    let expected = pixels
        .checked_mul(bytes_per_pixel as usize)
        .ok_or_else(|| {
            PluginWasmError::InvalidConfig("RGBA byte length overflow".to_owned())
        })?;
    if expected > max_memory_bytes {
        return Err(PluginWasmError::MemoryLimitExceeded {
            requested_bytes: expected,
            limit_bytes: max_memory_bytes,
        });
    }
    if payload_len != expected {
        return Err(PluginWasmError::InvalidConfig(format!(
            "RGBA payload length mismatch: expected {expected}, got {payload_len}"
        )));
    }
    Ok(expected)
}

/// Validates an interleaved `f32` PCM buffer descriptor with overflow-checked arithmetic,
/// exact sample count verification, and linear-memory cap enforcement.
pub fn validate_checked_pcm_buffer(
    channels: u32,
    frames: u32,
    sample_count: usize,
    max_memory_bytes: usize,
) -> PluginWasmResult<usize> {
    if channels == 0 || frames == 0 {
        return Err(PluginWasmError::InvalidConfig(
            "PCM channels and frames must be non-zero".to_owned(),
        ));
    }
    let expected_samples = (channels as usize)
        .checked_mul(frames as usize)
        .ok_or_else(|| {
            PluginWasmError::InvalidConfig("PCM channels*frames overflow".to_owned())
        })?;
    let byte_len = expected_samples
        .checked_mul(std::mem::size_of::<f32>())
        .ok_or_else(|| {
            PluginWasmError::InvalidConfig("PCM byte length overflow".to_owned())
        })?;
    if byte_len > max_memory_bytes {
        return Err(PluginWasmError::MemoryLimitExceeded {
            requested_bytes: byte_len,
            limit_bytes: max_memory_bytes,
        });
    }
    if sample_count != expected_samples {
        return Err(PluginWasmError::InvalidConfig(format!(
            "PCM sample count mismatch: expected {expected_samples}, got {sample_count}"
        )));
    }
    Ok(byte_len)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abi_negotiation_and_zero_ambient_authority() {
        let host = WitAbiVersion {
            major: 1,
            minor: 3,
            patch: 0,
        };
        assert_eq!(
            negotiate_wit_abi(
                host,
                WitAbiVersion {
                    major: 1,
                    minor: 2,
                    patch: 9
                }
            ),
            Ok(true)
        );
        assert_eq!(
            negotiate_wit_abi(
                host,
                WitAbiVersion {
                    major: 1,
                    minor: 4,
                    patch: 0
                }
            ),
            Ok(false)
        );
        assert_eq!(
            negotiate_wit_abi(
                host,
                WitAbiVersion {
                    major: 2,
                    minor: 0,
                    patch: 0
                }
            ),
            Ok(false)
        );

        let clean = audit_zero_ambient_authority(&["capstudio:host/metrics"]);
        assert!(clean.allowed);

        let dirty = audit_zero_ambient_authority(&[
            "wasi:filesystem/types",
            "wasi:sockets/tcp",
            "wasi:http/outgoing-handler",
            "wasi:cli/environment",
        ]);
        assert!(!dirty.allowed);
        assert_eq!(dirty.forbidden_imports.len(), 4);
    }

    #[test]
    fn checked_rgba_and_pcm_buffers_guard_overflow_and_bounds() {
        assert_eq!(
            validate_checked_rgba_buffer(16, 16, 4, 1024, 2048),
            Ok(1024)
        );
        assert!(validate_checked_rgba_buffer(u32::MAX, 4, 4, 16, usize::MAX).is_err());
        assert!(matches!(
            validate_checked_rgba_buffer(16, 16, 4, 1024, 512),
            Err(PluginWasmError::MemoryLimitExceeded { .. })
        ));
        assert!(validate_checked_rgba_buffer(16, 16, 4, 1020, 2048).is_err());

        assert_eq!(validate_checked_pcm_buffer(2, 256, 512, 4096), Ok(2048));
        assert!(matches!(
            validate_checked_pcm_buffer(2, 256, 512, 1024),
            Err(PluginWasmError::MemoryLimitExceeded { .. })
        ));
        assert!(validate_checked_pcm_buffer(2, 256, 500, 4096).is_err());
    }
}
