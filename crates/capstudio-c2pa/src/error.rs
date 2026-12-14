// SPDX-License-Identifier: Apache-2.0

//! Typed errors for C2PA 2.4/2.5 Content Credentials signing and verification.

use thiserror::Error;

/// Result alias for `capstudio-c2pa` operations.
pub type C2paResult<T> = Result<T, C2paError>;

/// Failures raised while parsing ISO-BMFF containers, computing `c2pa.hash.bmff.v3`
/// assertions, signing claims, or verifying Content Credentials manifests.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum C2paError {
    /// Input container is empty or not a valid ISO-BMFF stream.
    #[error("invalid ISO-BMFF container: {reason}")]
    InvalidBmffContainer { reason: String },

    /// Required top-level ISO-BMFF box (such as `ftyp`) is missing.
    #[error("missing required ISO-BMFF box `{box_type}`")]
    MissingRequiredBox { box_type: String },

    /// Claim or manifest metadata violated C2PA 2.4/2.5 invariants.
    #[error("invalid C2PA claim: {reason}")]
    InvalidClaim { reason: String },

    /// Ed25519 key material or signature bytes are malformed.
    #[error("invalid cryptographic key or signature: {reason}")]
    InvalidCryptoMaterial { reason: String },

    /// Ed25519 signature did not verify against the canonical claim payload.
    #[error("C2PA manifest signature verification failed")]
    InvalidSignature,

    /// Computed `c2pa.hash.bmff.v3` digest does not match the signed assertion.
    #[error("BMFF hard-binding hash mismatch: expected `{expected}`, computed `{actual}`")]
    BmffHashMismatch { expected: String, actual: String },

    /// JSON serialization/deserialization failed.
    #[error("manifest serialization error: {0}")]
    Serialization(String),
}
