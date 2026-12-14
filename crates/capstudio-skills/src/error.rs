// SPDX-License-Identifier: Apache-2.0

//! Typed error definitions for `.vskill` verification, `SKILL.md`/`Motion.md` loading, and
//! sandboxed skill registration.

use thiserror::Error;

/// Result alias for all `capstudio-skills` operations.
pub type SkillsResult<T> = Result<T, SkillsError>;

/// Errors returned by skill parsing, cryptographic verification, or sandbox enforcement.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum SkillsError {
    /// Frontmatter block is missing or malformed.
    #[error("invalid markdown frontmatter: {reason}")]
    InvalidFrontmatter { reason: &'static str },

    /// Required metadata field is missing or empty.
    #[error("missing required skill field: '{field}'")]
    MissingField { field: &'static str },

    /// Skill identifier fails strict kebab-case or safety validation.
    #[error("invalid skill identifier: '{id}'")]
    InvalidSkillId { id: String },

    /// Skill declares a non-permissive or copyleft license blocked by ADR-001.
    #[error("disallowed skill license '{license}' (Zero-GPL policy)")]
    DisallowedLicense { license: String },

    /// Publisher key ID is not present in the trusted keyring.
    #[error("untrusted publisher key id: '{key_id}'")]
    UntrustedPublisher { key_id: String },

    /// SHA-256 digest of the bundle payload does not match the signed manifest.
    #[error("payload SHA-256 mismatch: expected {expected}, actual {actual}")]
    PayloadHashMismatch { expected: String, actual: String },

    /// Ed25519 signature is malformed or fails strict cryptographic verification.
    #[error("invalid Ed25519 signature for skill '{skill_id}'")]
    InvalidSignature { skill_id: String },

    /// Skill requests a capability forbidden by the active sandbox policy.
    #[error("sandbox policy denied permission '{permission}' for skill '{skill_id}'")]
    PermissionDenied {
        skill_id: String,
        permission: String,
    },

    /// Skill payload exceeds the configured sandbox byte cap.
    #[error("skill payload size {actual_bytes} exceeds sandbox limit {max_bytes}")]
    PayloadTooLarge {
        actual_bytes: usize,
        max_bytes: usize,
    },

    /// Skill ID is already installed in the registry.
    #[error("duplicate skill id already registered: '{skill_id}'")]
    DuplicateSkill { skill_id: String },

    /// Requested skill ID was not found in the registry.
    #[error("skill not found: '{skill_id}'")]
    SkillNotFound { skill_id: String },
}
