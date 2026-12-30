// SPDX-License-Identifier: Apache-2.0

use capstudio_c2pa::lineage_verify::{
    C2PA_JUMBF_SUPERBOX_UUID, C2paManifestNode, verify_c2pa_edit_lineage,
};

#[test]
fn created_node_must_not_declare_parent_instance_id() {
    let valid_root = C2paManifestNode {
        instance_id: "urn:uuid:root-1".into(),
        jumbf_uuid: C2PA_JUMBF_SUPERBOX_UUID,
        label: "c2pa".into(),
        first_action: "c2pa.created".into(),
        parent_instance_id: None,
        ingredient_ids: vec![],
        assertions: vec!["c2pa.actions.v2".into()],
        payload_sha256_hex: "a".repeat(64),
        expected_sha256_hex: "a".repeat(64),
        trust_anchor_verified: true,
    };
    let ok = verify_c2pa_edit_lineage(&[valid_root]).expect("lineage report");
    assert!(ok.valid);

    let invalid_root = C2paManifestNode {
        instance_id: "urn:uuid:root-bad".into(),
        jumbf_uuid: C2PA_JUMBF_SUPERBOX_UUID,
        label: "c2pa".into(),
        first_action: "c2pa.created".into(),
        parent_instance_id: Some("urn:uuid:dangling-parent".into()),
        ingredient_ids: vec![],
        assertions: vec!["c2pa.actions.v2".into()],
        payload_sha256_hex: "a".repeat(64),
        expected_sha256_hex: "a".repeat(64),
        trust_anchor_verified: true,
    };
    let report = verify_c2pa_edit_lineage(&[invalid_root]).expect("lineage report");
    assert!(!report.valid);
    assert!(report.violations.iter().any(|v| v.contains("forbidden parent_instance_id")));
}
