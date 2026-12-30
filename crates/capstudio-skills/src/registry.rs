// SPDX-License-Identifier: Apache-2.0

//! Sandboxed skill registry and AI Code-to-Video directive bridge.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::error::{SkillsError, SkillsResult};
use crate::markdown_loader::{ParsedSkillDocument, SkillDocumentKind, parse_skill_markdown};
use crate::vskill_verifier::{SkillPermission, TrustedSkillKeyring, VskillBundle};

/// Security policy governing which capabilities and payload sizes may be installed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillSandboxPolicy {
    pub allowed_permissions: BTreeSet<SkillPermission>,
    pub max_payload_bytes: usize,
}

impl Default for SkillSandboxPolicy {
    fn default() -> Self {
        let mut allowed_permissions = BTreeSet::new();
        allowed_permissions.insert(SkillPermission::ReadTimeline);
        allowed_permissions.insert(SkillPermission::EmitCode2VideoScene);
        allowed_permissions.insert(SkillPermission::ReadBrandKit);
        Self {
            allowed_permissions,
            max_payload_bytes: 256 * 1024,
        }
    }
}

/// Verified, sandbox-approved skill entry installed in memory.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstalledSkill {
    pub skill_id: String,
    pub version: String,
    pub publisher_key_id: String,
    pub permissions: Vec<SkillPermission>,
    pub skill_doc: ParsedSkillDocument,
    pub motion_doc: Option<ParsedSkillDocument>,
}

/// Structured context handed to the AI Code-to-Video compiler for a verified skill.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Code2VideoSkillContext {
    pub skill_id: String,
    pub skill_instructions: String,
    pub motion_directives: Option<String>,
    pub user_brief: String,
}

/// Deterministic, sandboxed registry of cryptographically verified `.vskill` packages.
#[derive(Debug, Default)]
pub struct SandboxedSkillRegistry {
    installed: BTreeMap<String, InstalledSkill>,
}

impl SandboxedSkillRegistry {
    /// Creates an empty `SandboxedSkillRegistry`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Verifies signature, SHA-256 integrity, Zero-GPL license, frontmatter syntax, and
    /// sandbox permissions before installing `bundle`.
    pub fn install_verified_bundle(
        &mut self,
        bundle: &VskillBundle,
        keyring: &TrustedSkillKeyring,
        policy: &SkillSandboxPolicy,
    ) -> SkillsResult<&InstalledSkill> {
        let total_bytes = bundle
            .skill_markdown
            .len()
            .checked_add(bundle.motion_markdown.as_ref().map_or(0, String::len))
            .ok_or(SkillsError::PayloadTooLarge {
                actual_bytes: usize::MAX,
                max_bytes: policy.max_payload_bytes,
            })?;
        if total_bytes > policy.max_payload_bytes {
            return Err(SkillsError::PayloadTooLarge {
                actual_bytes: total_bytes,
                max_bytes: policy.max_payload_bytes,
            });
        }

        keyring.verify_bundle(bundle)?;

        if self.installed.contains_key(&bundle.manifest.skill_id) {
            return Err(SkillsError::DuplicateSkill {
                skill_id: bundle.manifest.skill_id.clone(),
            });
        }

        for perm in &bundle.manifest.requested_permissions {
            if !policy.allowed_permissions.contains(perm) {
                return Err(SkillsError::PermissionDenied {
                    skill_id: bundle.manifest.skill_id.clone(),
                    permission: perm.as_str().to_owned(),
                });
            }
        }

        let skill_doc = parse_skill_markdown(&bundle.skill_markdown, SkillDocumentKind::Skill)?;
        if skill_doc.name != bundle.manifest.skill_id {
            return Err(SkillsError::InvalidFrontmatter {
                reason: "SKILL.md name does not match signed manifest skill_id",
            });
        }
        if !skill_doc
            .license
            .trim()
            .eq_ignore_ascii_case(bundle.manifest.license.trim())
        {
            return Err(SkillsError::InvalidFrontmatter {
                reason: "SKILL.md license does not match signed manifest license",
            });
        }
        let motion_doc = match bundle.motion_markdown.as_deref() {
            Some(md) => Some(parse_skill_markdown(md, SkillDocumentKind::Motion)?),
            None => None,
        };

        let skill_id = bundle.manifest.skill_id.clone();
        let entry = InstalledSkill {
            skill_id: skill_id.clone(),
            version: bundle.manifest.version.clone(),
            publisher_key_id: bundle.manifest.publisher_key_id.clone(),
            permissions: bundle.manifest.requested_permissions.clone(),
            skill_doc,
            motion_doc,
        };
        self.installed.insert(skill_id.clone(), entry);
        self.installed
            .get(&skill_id)
            .ok_or(SkillsError::SkillNotFound { skill_id })
    }

    /// Builds a Code-to-Video prompt context for an installed skill that holds `EmitCode2VideoScene`.
    pub fn build_code2video_context(
        &self,
        skill_id: &str,
        user_brief: impl Into<String>,
    ) -> SkillsResult<Code2VideoSkillContext> {
        let skill = self
            .installed
            .get(skill_id)
            .ok_or_else(|| SkillsError::SkillNotFound {
                skill_id: skill_id.to_owned(),
            })?;
        if !skill
            .permissions
            .contains(&SkillPermission::EmitCode2VideoScene)
        {
            return Err(SkillsError::PermissionDenied {
                skill_id: skill_id.to_owned(),
                permission: SkillPermission::EmitCode2VideoScene.as_str().to_owned(),
            });
        }

        Ok(Code2VideoSkillContext {
            skill_id: skill.skill_id.clone(),
            skill_instructions: skill.skill_doc.body_markdown.clone(),
            motion_directives: skill
                .motion_doc
                .as_ref()
                .map(|m| m.body_markdown.clone()),
            user_brief: user_brief.into(),
        })
    }

    /// Returns the number of installed verified skills.
    #[must_use]
    pub fn len(&self) -> usize {
        self.installed.len()
    }

    /// Returns `true` if no skills are installed.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.installed.is_empty()
    }
}
