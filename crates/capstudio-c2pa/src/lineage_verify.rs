// SPDX-License-Identifier: Apache-2.0

//! Milestone 39.4A — C2PA JUMBF edit-lineage verification.
//!
//! Validates a chain of C2PA manifest nodes for:
//! - JUMBF superbox UUID and `"c2pa"` label compliance.
//! - Valid initial action (`c2pa.opened` or `c2pa.created`), requiring matching parent
//!   ingredient IDs when `c2pa.opened` is declared.
//! - Rejection of deprecated assertion labels (`c2pa.hash.bmff`, `c2pa.ai_training`,
//!   `c2pa.data_mining`).
//! - Hard-binding SHA-256 tamper detection (`hard_binding_ok`).
//! - Cycle detection across `instance_id` / `parent_instance_id` edges.
//! - Distinction between structurally `valid` lineage and `trusted` anchor status.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::error::C2paResult;

/// Standard C2PA JUMBF superbox UUID (`c2pa`).
pub const C2PA_JUMBF_SUPERBOX_UUID: [u8; 16] = [
    0x63, 0x32, 0x70, 0x61, 0x00, 0x11, 0x00, 0x10,
    0x80, 0x00, 0x00, 0xAA, 0x00, 0x38, 0x9B, 0x71,
];

/// Deprecated C2PA assertion labels rejected during lineage verification.
const DEPRECATED_ASSERTIONS: [&str; 3] = [
    "c2pa.hash.bmff",
    "c2pa.ai_training",
    "c2pa.data_mining",
];

/// A single manifest node inside a C2PA edit-lineage chain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct C2paManifestNode {
    /// Unique manifest instance identifier.
    pub instance_id: String,
    /// JUMBF superbox label (must be `"c2pa"`).
    pub label: String,
    /// JUMBF superbox UUID (must equal [`C2PA_JUMBF_SUPERBOX_UUID`]).
    pub jumbf_uuid: [u8; 16],
    /// First action declared in the manifest (`"c2pa.opened"` or `"c2pa.created"`).
    pub first_action: String,
    /// Referenced parent ingredient instance IDs.
    pub ingredient_ids: Vec<String>,
    /// Assertion labels carried by this manifest node.
    pub assertions: Vec<String>,
    /// Actual SHA-256 hex digest computed over the bound payload.
    pub payload_sha256_hex: String,
    /// Expected SHA-256 hex digest declared in the hard-binding assertion.
    pub expected_sha256_hex: String,
    /// Optional parent manifest `instance_id` for edit lineage linkage.
    pub parent_instance_id: Option<String>,
    /// Whether this node's signing certificate chains to a verified trust anchor.
    pub trust_anchor_verified: bool,
}

/// Summary report returned by [`verify_c2pa_edit_lineage`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineageVerifyReport {
    /// `true` when structure, bindings, actions, assertions, and acyclicity all pass.
    pub valid: bool,
    /// Number of manifest nodes in the verified chain.
    pub lineage_depth: usize,
    /// `true` when `valid` is `true` AND every node's trust anchor is verified.
    pub trusted: bool,
    /// `true` when every node's payload SHA-256 matches its expected hard-binding digest.
    pub hard_binding_ok: bool,
    /// Human-readable list of violations detected (empty when `valid`).
    pub violations: Vec<String>,
}

pub(crate) fn hex_digests_match_constant_time(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.is_empty()
        || ab.len() != bb.len()
        || !ab.iter().all(u8::is_ascii_hexdigit)
        || !bb.iter().all(u8::is_ascii_hexdigit)
    {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in ab.iter().zip(bb.iter()) {
        diff |= x.to_ascii_lowercase() ^ y.to_ascii_lowercase();
    }
    diff == 0
}

fn hashes_match_constant_time(a: &str, b: &str) -> bool {
    a.len() == 64 && hex_digests_match_constant_time(a, b)
}

fn has_cycle(nodes: &HashMap<&str, &C2paManifestNode>) -> bool {
    let mut state: HashMap<&str, u8> = HashMap::new(); // 0=unvisited, 1=visiting, 2=done
    for &start in nodes.keys() {
        let mut cursor = Some(start);
        let mut path = Vec::new();
        while let Some(id) = cursor {
            match state.get(id).copied().unwrap_or(0) {
                1 => return true,
                2 => break,
                _ => {
                    state.insert(id, 1);
                    path.push(id);
                    cursor = nodes.get(id).and_then(|n| n.parent_instance_id.as_deref()).filter(|p| nodes.contains_key(p));
                }
            }
        }
        for id in path { state.insert(id, 2); }
    }
    false
}

/// Verifies a C2PA edit-lineage chain, distinguishing structural validity from trust.
pub fn verify_c2pa_edit_lineage(chain: &[C2paManifestNode]) -> C2paResult<LineageVerifyReport> {
    if chain.is_empty() {
        return Ok(LineageVerifyReport {
            valid: false,
            lineage_depth: 0,
            trusted: false,
            hard_binding_ok: false,
            violations: vec!["empty C2PA manifest chain".to_owned()],
        });
    }

    let mut violations = Vec::new();
    let mut hard_binding_ok = true;
    let mut all_trusted = true;
    let mut index_by_id: HashMap<&str, &C2paManifestNode> = HashMap::new();
    let mut seen_ids = HashSet::new();

    for node in chain {
        if node.instance_id.trim().is_empty() {
            violations.push("manifest node has empty instance_id".to_owned());
        } else if !seen_ids.insert(node.instance_id.as_str()) {
            violations.push(format!("duplicate instance_id `{}`", node.instance_id));
        } else {
            index_by_id.insert(node.instance_id.as_str(), node);
        }
    }

    for node in chain {
        if node.jumbf_uuid != C2PA_JUMBF_SUPERBOX_UUID {
            violations.push(format!("node `{}` has invalid JUMBF UUID", node.instance_id));
        }
        if node.label != "c2pa" {
            violations.push(format!("node `{}` has invalid label `{}` (expected `c2pa`)", node.instance_id, node.label));
        }

        match node.first_action.as_str() {
            "c2pa.created" => {
                if let Some(parent_id) = &node.parent_instance_id {
                    violations.push(format!(
                        "node `{}` declares `c2pa.created` with forbidden parent_instance_id `{parent_id}`",
                        node.instance_id
                    ));
                }
            }
            "c2pa.opened" => {
                if node.ingredient_ids.is_empty() {
                    violations.push(format!("node `{}` declares `c2pa.opened` with empty ingredient_ids", node.instance_id));
                }
                if let Some(parent_id) = &node.parent_instance_id {
                    if !node.ingredient_ids.iter().any(|id| id == parent_id) {
                        violations.push(format!("node `{}` ingredient_ids do not match parent `{parent_id}`", node.instance_id));
                    }
                    if !index_by_id.contains_key(parent_id.as_str()) {
                        violations.push(format!("node `{}` references missing parent `{parent_id}`", node.instance_id));
                    }
                } else {
                    violations.push(format!("node `{}` declares `c2pa.opened` without parent_instance_id", node.instance_id));
                }
            }
            other => violations.push(format!("node `{}` has unsupported first_action `{other}`", node.instance_id)),
        }

        for assertion in &node.assertions {
            if DEPRECATED_ASSERTIONS.contains(&assertion.as_str()) {
                violations.push(format!("node `{}` contains deprecated assertion `{assertion}`", node.instance_id));
            }
        }

        if !hashes_match_constant_time(&node.payload_sha256_hex, &node.expected_sha256_hex) {
            hard_binding_ok = false;
            violations.push(format!("node `{}` hard-binding SHA-256 mismatch", node.instance_id));
        }
        if !node.trust_anchor_verified {
            all_trusted = false;
        }
    }

    if has_cycle(&index_by_id) {
        violations.push("cyclic parent_instance_id relationship detected".to_owned());
    }

    let valid = violations.is_empty();
    Ok(LineageVerifyReport {
        valid,
        lineage_depth: chain.len(),
        trusted: valid && all_trusted,
        hard_binding_ok,
        violations,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root_node() -> C2paManifestNode {
        C2paManifestNode {
            instance_id: "urn:uuid:root".to_owned(),
            label: "c2pa".to_owned(),
            jumbf_uuid: C2PA_JUMBF_SUPERBOX_UUID,
            first_action: "c2pa.created".to_owned(),
            ingredient_ids: vec![],
            assertions: vec!["c2pa.hash.bmff.v3".to_owned(), "c2pa.actions.v2".to_owned()],
            payload_sha256_hex: "a".repeat(64),
            expected_sha256_hex: "a".repeat(64),
            parent_instance_id: None,
            trust_anchor_verified: true,
        }
    }

    fn edit_node(parent: &str) -> C2paManifestNode {
        C2paManifestNode {
            instance_id: "urn:uuid:edit-1".to_owned(),
            label: "c2pa".to_owned(),
            jumbf_uuid: C2PA_JUMBF_SUPERBOX_UUID,
            first_action: "c2pa.opened".to_owned(),
            ingredient_ids: vec![parent.to_owned()],
            assertions: vec!["c2pa.hash.bmff.v3".to_owned()],
            payload_sha256_hex: "b".repeat(64),
            expected_sha256_hex: "b".repeat(64),
            parent_instance_id: Some(parent.to_owned()),
            trust_anchor_verified: false,
        }
    }

    #[test]
    fn valid_vs_trusted_and_tamper_detection() {
        let chain = vec![root_node(), edit_node("urn:uuid:root")];
        let report = verify_c2pa_edit_lineage(&chain).expect("verify");
        assert!(report.valid);
        assert!(report.hard_binding_ok);
        assert!(!report.trusted);
        assert_eq!(report.lineage_depth, 2);

        let mut tampered = chain;
        tampered[1].payload_sha256_hex = format!("c{}", "b".repeat(63));
        let bad = verify_c2pa_edit_lineage(&tampered).expect("verify tampered");
        assert!(!bad.valid);
        assert!(!bad.hard_binding_ok);
    }

    #[test]
    fn rejects_deprecated_assertions_and_cycles() {
        let mut deprecated = root_node();
        deprecated.assertions.push("c2pa.hash.bmff".to_owned());
        let r = verify_c2pa_edit_lineage(&[deprecated]).expect("verify");
        assert!(!r.valid);

        let mut a = edit_node("urn:uuid:b");
        a.instance_id = "urn:uuid:a".to_owned();
        let mut b = edit_node("urn:uuid:a");
        b.instance_id = "urn:uuid:b".to_owned();
        let c = verify_c2pa_edit_lineage(&[a, b]).expect("verify cycle");
        assert!(!c.valid);
        assert!(c.violations.iter().any(|v| v.contains("cyclic")));
    }
}
