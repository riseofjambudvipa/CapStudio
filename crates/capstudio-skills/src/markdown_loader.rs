// SPDX-License-Identifier: Apache-2.0

//! Zero-dependency frontmatter parser for `SKILL.md` and `Motion.md` specifications.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::{SkillsError, SkillsResult};

/// Permissive SPDX license allowlist enforced by ADR-001.
const ALLOWED_LICENSES: &[&str] = &[
    "Apache-2.0",
    "MIT",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "ISC",
    "CC0-1.0",
];

/// Document kind distinguishing a behavioral `SKILL.md` from a procedural `Motion.md` preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SkillDocumentKind {
    Skill,
    Motion,
}

/// Parsed `SKILL.md` or `Motion.md` document with validated frontmatter and Markdown body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParsedSkillDocument {
    pub name: String,
    pub description: String,
    pub license: String,
    pub kind: SkillDocumentKind,
    pub metadata: BTreeMap<String, String>,
    pub body_markdown: String,
}

/// Validates that a skill ID uses safe lowercase ASCII kebab-case (`[a-z0-9-]`).
pub fn validate_skill_id(id: &str) -> SkillsResult<()> {
    if id.is_empty()
        || id.len() > 64
        || id.starts_with('-')
        || id.ends_with('-')
        || !id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        return Err(SkillsError::InvalidSkillId { id: id.to_owned() });
    }
    Ok(())
}

/// Validates that a declared SPDX license satisfies the Zero-GPL firewall.
pub fn validate_permissive_license(license: &str) -> SkillsResult<()> {
    if ALLOWED_LICENSES.contains(&license.trim()) {
        Ok(())
    } else {
        Err(SkillsError::DisallowedLicense {
            license: license.to_owned(),
        })
    }
}

/// Parses a `SKILL.md` or `Motion.md` file with `---` YAML-style frontmatter.
pub fn parse_skill_markdown(
    content: &str,
    expected_kind: SkillDocumentKind,
) -> SkillsResult<ParsedSkillDocument> {
    let normalized = content.replace("\r\n", "\n");
    let rest = normalized
        .strip_prefix("---\n")
        .ok_or(SkillsError::InvalidFrontmatter {
            reason: "document must start with '---' frontmatter delimiter",
        })?;

    let (frontmatter, body) = rest
        .split_once("\n---\n")
        .ok_or(SkillsError::InvalidFrontmatter {
            reason: "missing closing '---' frontmatter delimiter",
        })?;

    let mut metadata = BTreeMap::new();
    for raw_line in frontmatter.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let (key, value) = trimmed
            .split_once(':')
            .ok_or(SkillsError::InvalidFrontmatter {
                reason: "frontmatter lines must be 'key: value' pairs",
            })?;
        let k = key.trim().to_owned();
        let v = value
            .trim()
            .trim_matches(|c: char| c == '"' || c == '\'')
            .to_owned();
        metadata.insert(k, v);
    }

    let name = metadata
        .get("name")
        .cloned()
        .filter(|v| !v.is_empty())
        .ok_or(SkillsError::MissingField { field: "name" })?;
    validate_skill_id(&name)?;

    let description = metadata
        .get("description")
        .cloned()
        .filter(|v| !v.is_empty())
        .ok_or(SkillsError::MissingField {
            field: "description",
        })?;

    let license = metadata
        .get("license")
        .cloned()
        .filter(|v| !v.is_empty())
        .ok_or(SkillsError::MissingField { field: "license" })?;
    validate_permissive_license(&license)?;

    let body_markdown = body.trim().to_owned();
    if body_markdown.is_empty() {
        return Err(SkillsError::MissingField {
            field: "body_markdown",
        });
    }

    Ok(ParsedSkillDocument {
        name,
        description,
        license,
        kind: expected_kind,
        metadata,
        body_markdown,
    })
}
