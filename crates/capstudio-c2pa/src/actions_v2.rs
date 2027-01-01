// SPDX-License-Identifier: Apache-2.0

//! C2PA 2.5 `c2pa.actions.v2` assertion model and post-2025-12-31 Conformance Program
//! Trust List policy enforcement.

use serde::{Deserialize, Serialize};

use crate::error::{C2paError, C2paResult};
pub use crate::manifest::DigitalSourceType;

/// Standard C2PA 2.5 assertion label for v2 actions.
pub const ACTIONS_V2_LABEL: &str = "c2pa.actions.v2";

/// Official deprecation date for the legacy C2PA Interim Trust List.
pub const INTERIM_TRUST_LIST_DEPRECATION_DATE: &str = "2025-12-31";

/// Structured software agent metadata embedded inside a `c2pa.actions.v2` action.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SoftwareAgentInfo {
    /// Application or tool name (e.g., `"CapStudio"`).
    pub name: String,
    /// Application or tool version (e.g., `"0.1.0"`).
    pub version: String,
    /// Optional operating system or runtime descriptor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operating_system: Option<String>,
}

/// Reference to a source clip or AI model ingredient linked by a `c2pa.actions.v2` entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IngredientReference {
    /// Unique URN/UUID of the referenced ingredient.
    pub instance_id: String,
    /// Human-readable title (e.g., `"source_clip.mov"` or `"whisper-large-v3"`).
    pub title: String,
    /// C2PA ingredient relationship (`"parentOf"`, `"componentOf"`, `"inputTo"`).
    pub relationship: String,
}

/// C2PA 2.5 `c2pa.actions.v2` action entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionV2 {
    /// Standard C2PA action verb (must start with `"c2pa."`, e.g. `"c2pa.created"`).
    pub action: String,
    /// ISO-8601 UTC timestamp (`YYYY-MM-DDTHH:MM:SSZ`).
    pub when: String,
    /// Software agent metadata that executed the action.
    #[serde(rename = "softwareAgent")]
    pub software_agent: SoftwareAgentInfo,
    /// IPTC / C2PA `digitalSourceType` classification.
    #[serde(rename = "digitalSourceType")]
    pub digital_source_type: DigitalSourceType,
    /// Optional linked ingredients (source footage, AI models, or audio stems).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ingredients: Vec<IngredientReference>,
}

impl ActionV2 {
    /// Validates all required C2PA 2.5 `c2pa.actions.v2` invariants fail-closed.
    pub fn validate(&self) -> C2paResult<()> {
        if !self.action.starts_with("c2pa.") || self.action.len() <= "c2pa.".len() {
            return Err(C2paError::InvalidClaim {
                reason: format!("invalid C2PA v2 action verb `{}`", self.action),
            });
        }
        parse_iso8601_utc(&self.when)?;
        if self.software_agent.name.trim().is_empty()
            || self.software_agent.version.trim().is_empty()
        {
            return Err(C2paError::InvalidClaim {
                reason: "softwareAgent name and version must be non-empty".to_owned(),
            });
        }
        for ing in &self.ingredients {
            if ing.instance_id.trim().is_empty()
                || ing.title.trim().is_empty()
                || ing.relationship.trim().is_empty()
            {
                return Err(C2paError::InvalidClaim {
                    reason: "ingredient instance_id, title, and relationship must be non-empty"
                        .to_owned(),
                });
            }
        }
        Ok(())
    }
}

/// Complete C2PA 2.5 `c2pa.actions.v2` assertion container.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionsV2Assertion {
    /// Assertion label; must equal `"c2pa.actions.v2"`.
    pub label: String,
    /// Ordered list of C2PA v2 actions.
    pub actions: Vec<ActionV2>,
}

impl ActionsV2Assertion {
    /// Creates and validates a new `c2pa.actions.v2` assertion.
    pub fn new(actions: Vec<ActionV2>) -> C2paResult<Self> {
        let assertion = Self {
            label: ACTIONS_V2_LABEL.to_owned(),
            actions,
        };
        assertion.validate()?;
        Ok(assertion)
    }

    /// Validates assertion label and every contained [`ActionV2`].
    pub fn validate(&self) -> C2paResult<()> {
        if self.label != ACTIONS_V2_LABEL {
            return Err(C2paError::InvalidClaim {
                reason: format!(
                    "expected `{ACTIONS_V2_LABEL}` assertion label, found `{}`",
                    self.label
                ),
            });
        }
        if self.actions.is_empty() {
            return Err(C2paError::InvalidClaim {
                reason: "c2pa.actions.v2 assertion requires at least one action".to_owned(),
            });
        }
        for action in &self.actions {
            action.validate()?;
        }
        Ok(())
    }

    /// Serializes a validated `c2pa.actions.v2` assertion to JSON.
    pub fn to_json(&self) -> C2paResult<String> {
        self.validate()?;
        serde_json::to_string_pretty(self).map_err(|e| C2paError::Serialization(e.to_string()))
    }

    /// Deserializes and validates a `c2pa.actions.v2` assertion from JSON.
    pub fn from_json(json_text: &str) -> C2paResult<Self> {
        let assertion: Self = serde_json::from_str(json_text)
            .map_err(|e| C2paError::Serialization(e.to_string()))?;
        assertion.validate()?;
        Ok(assertion)
    }

    /// Returns `true` if any action declares synthetic/AI-generated media.
    #[must_use]
    pub fn contains_synthetic_media(&self) -> bool {
        self.actions
            .iter()
            .any(|a| a.digital_source_type.is_synthetic_media())
    }
}

/// Origin of a C2PA Trust Anchor certificate record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrustListSource {
    /// Active C2PA Conformance Program Trust List.
    ConformanceProgramTrustList,
    /// Deprecated C2PA Interim Trust List (deprecated 2025-12-31; rejected fail-closed).
    InterimTrustList,
    /// Private/enterprise trust anchor (only permitted when explicitly configured).
    CustomEnterpriseTrustList,
}

/// Trust anchor metadata evaluated against [`TrustListPolicy`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrustAnchorRecord {
    /// Common name of the issuing Certificate Authority / Trust Anchor.
    pub subject_cn: String,
    /// 64-character hex-encoded SHA-256 certificate fingerprint.
    pub sha256_fingerprint_hex: String,
    /// Trust list provenance for this anchor.
    pub source: TrustListSource,
    /// ISO-8601 UTC expiration timestamp (`YYYY-MM-DDTHH:MM:SSZ`).
    pub not_after_utc: String,
    /// Explicit revocation flag.
    #[serde(default)]
    pub revoked: bool,
}

impl TrustAnchorRecord {
    /// Validates basic structural invariants (non-empty CN, 64-hex SHA-256 fingerprint, valid UTC timestamp).
    pub fn validate_format(&self) -> C2paResult<()> {
        if self.subject_cn.trim().is_empty() {
            return Err(C2paError::InvalidClaim {
                reason: "trust anchor subject_cn cannot be empty".to_owned(),
            });
        }
        validate_sha256_hex(&self.sha256_fingerprint_hex)?;
        parse_iso8601_utc(&self.not_after_utc)?;
        Ok(())
    }
}

/// Trust List policy enforcing the C2PA 2.5 Conformance Program Trust List.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrustListPolicy {
    /// When `true`, only [`TrustListSource::ConformanceProgramTrustList`] anchors are trusted.
    pub require_conformance_trust_list: bool,
    /// Allows [`TrustListSource::CustomEnterpriseTrustList`] when `require_conformance_trust_list` is `false`.
    pub allow_custom_enterprise_anchors: bool,
    /// Configured trust anchor records.
    pub anchors: Vec<TrustAnchorRecord>,
}

impl TrustListPolicy {
    /// Constructs the default production C2PA 2.5 Conformance Program Trust List policy.
    #[must_use]
    pub fn c2pa_2_5_conformance(anchors: Vec<TrustAnchorRecord>) -> Self {
        Self {
            require_conformance_trust_list: true,
            allow_custom_enterprise_anchors: false,
            anchors,
        }
    }

    /// Evaluates a single [`TrustAnchorRecord`] at `evaluation_time_utc` fail-closed.
    pub fn validate_anchor(
        &self,
        anchor: &TrustAnchorRecord,
        evaluation_time_utc: &str,
    ) -> C2paResult<()> {
        anchor.validate_format()?;
        let eval_ts = parse_iso8601_utc(evaluation_time_utc)?;
        let expiry_ts = parse_iso8601_utc(&anchor.not_after_utc)?;

        if anchor.source == TrustListSource::InterimTrustList {
            return Err(C2paError::InvalidClaim {
                reason: format!(
                    "C2PA InterimTrustList anchor `{}` rejected (deprecated {INTERIM_TRUST_LIST_DEPRECATION_DATE})",
                    anchor.subject_cn
                ),
            });
        }
        if self.require_conformance_trust_list
            && anchor.source != TrustListSource::ConformanceProgramTrustList
        {
            return Err(C2paError::InvalidClaim {
                reason: format!(
                    "anchor `{}` is not on the C2PA Conformance Program Trust List",
                    anchor.subject_cn
                ),
            });
        }
        if anchor.source == TrustListSource::CustomEnterpriseTrustList
            && !self.allow_custom_enterprise_anchors
        {
            return Err(C2paError::InvalidClaim {
                reason: format!(
                    "custom enterprise anchor `{}` is disallowed by policy",
                    anchor.subject_cn
                ),
            });
        }
        if anchor.revoked {
            return Err(C2paError::InvalidClaim {
                reason: format!("trust anchor `{}` has been revoked", anchor.subject_cn),
            });
        }
        if expiry_ts <= eval_ts {
            return Err(C2paError::InvalidClaim {
                reason: format!(
                    "trust anchor `{}` expired at {} (evaluation time {})",
                    anchor.subject_cn, anchor.not_after_utc, evaluation_time_utc
                ),
            });
        }
        Ok(())
    }

    /// Looks up a signer's SHA-256 fingerprint against configured anchors and enforces policy.
    pub fn verify_signer_fingerprint(
        &self,
        signer_sha256_hex: &str,
        evaluation_time_utc: &str,
    ) -> C2paResult<TrustAnchorRecord> {
        validate_sha256_hex(signer_sha256_hex)?;
        parse_iso8601_utc(evaluation_time_utc)?;

        let target = signer_sha256_hex.to_ascii_lowercase();
        let matches: Vec<&TrustAnchorRecord> = self
            .anchors
            .iter()
            .filter(|a| a.sha256_fingerprint_hex.to_ascii_lowercase() == target)
            .collect();
        if matches.is_empty() {
            return Err(C2paError::InvalidClaim {
                reason: format!("untrusted signer fingerprint `{target}`"),
            });
        }
        for anchor in &matches {
            self.validate_anchor(anchor, evaluation_time_utc)?;
        }
        Ok(matches[0].clone())
    }
}

fn validate_sha256_hex(hex: &str) -> C2paResult<()> {
    if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(C2paError::InvalidCryptoMaterial {
            reason: format!(
                "SHA-256 fingerprint must be exactly 64 hex characters, got length {}",
                hex.len()
            ),
        });
    }
    Ok(())
}

/// Strictly parses an ISO-8601 UTC timestamp in `YYYY-MM-DDTHH:MM:SSZ` format.
fn parse_iso8601_utc(raw: &str) -> C2paResult<(u16, u8, u8, u8, u8, u8)> {
    let b = raw.as_bytes();
    if b.len() != 20
        || b[4] != b'-'
        || b[7] != b'-'
        || b[10] != b'T'
        || b[13] != b':'
        || b[16] != b':'
        || b[19] != b'Z'
    {
        return Err(C2paError::InvalidClaim {
            reason: format!("invalid ISO-8601 UTC timestamp `{raw}` (expected YYYY-MM-DDTHH:MM:SSZ)"),
        });
    }
    let year: u16 = raw[0..4].parse().map_err(|_| invalid_ts(raw))?;
    let month: u8 = raw[5..7].parse().map_err(|_| invalid_ts(raw))?;
    let day: u8 = raw[8..10].parse().map_err(|_| invalid_ts(raw))?;
    let hour: u8 = raw[11..13].parse().map_err(|_| invalid_ts(raw))?;
    let minute: u8 = raw[14..16].parse().map_err(|_| invalid_ts(raw))?;
    let second: u8 = raw[17..19].parse().map_err(|_| invalid_ts(raw))?;

    if !(1970..=9999).contains(&year) || !(1..=12).contains(&month) {
        return Err(invalid_ts(raw));
    }
    let max_day = days_in_month(year, month);
    if day == 0 || day > max_day || hour > 23 || minute > 59 || second > 59 {
        return Err(invalid_ts(raw));
    }
    Ok((year, month, day, hour, minute, second))
}

fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

fn invalid_ts(raw: &str) -> C2paError {
    C2paError::InvalidClaim {
        reason: format!("invalid ISO-8601 UTC timestamp `{raw}`"),
    }
}
