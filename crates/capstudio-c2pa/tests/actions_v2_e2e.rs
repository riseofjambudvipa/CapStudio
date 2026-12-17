// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for Milestone 16.5b C2PA 2.5 `c2pa.actions.v2` assertions
//! and post-2025-12-31 Conformance Program Trust List policy enforcement.

use capstudio_c2pa::{
    ACTIONS_V2_LABEL, ActionV2, ActionsV2Assertion, C2paError, DigitalSourceType,
    INTERIM_TRUST_LIST_DEPRECATION_DATE, IngredientReference, SoftwareAgentInfo, TrustAnchorRecord,
    TrustListPolicy, TrustListSource,
};

fn valid_sha256_hex(fill: char) -> String {
    std::iter::repeat_n(fill, 64).collect()
}

fn sample_actions_v2() -> ActionsV2Assertion {
    ActionsV2Assertion::new(vec![
        ActionV2 {
            action: "c2pa.created".to_owned(),
            when: "2026-12-17T10:15:30Z".to_owned(),
            software_agent: SoftwareAgentInfo {
                name: "CapStudio".to_owned(),
                version: "0.1.0".to_owned(),
                operating_system: Some("Linux".to_owned()),
            },
            digital_source_type: DigitalSourceType::DigitalCapture,
            ingredients: vec![IngredientReference {
                instance_id: "urn:uuid:a1b2c3d4-e5f6-4789-9abc-def012345678".to_owned(),
                title: "camera_a_take01.mov".to_owned(),
                relationship: "parentOf".to_owned(),
            }],
        },
        ActionV2 {
            action: "c2pa.edited".to_owned(),
            when: "2026-12-17T11:00:00Z".to_owned(),
            software_agent: SoftwareAgentInfo {
                name: "CapStudio".to_owned(),
                version: "0.1.0".to_owned(),
                operating_system: None,
            },
            digital_source_type: DigitalSourceType::CompositeWithTrainedAlgorithmicMedia,
            ingredients: vec![IngredientReference {
                instance_id: "urn:uuid:99887766-5544-4332-8110-aabbccddeeff".to_owned(),
                title: "matting-v2-model".to_owned(),
                relationship: "inputTo".to_owned(),
            }],
        },
    ])
    .expect("valid C2PA 2.5 actions v2 assertion")
}

#[test]
fn actions_v2_json_serialization_and_parsing_roundtrip() {
    let assertion = sample_actions_v2();
    assert_eq!(assertion.label, ACTIONS_V2_LABEL);
    assert!(assertion.contains_synthetic_media());

    let json = assertion.to_json().expect("actions v2 serializes to JSON");
    assert!(json.contains("\"c2pa.actions.v2\""));
    assert!(json.contains("compositeWithTrainedAlgorithmicMedia"));
    assert!(json.contains("digitalCapture"));

    let decoded = ActionsV2Assertion::from_json(&json).expect("actions v2 parses from JSON");
    assert_eq!(decoded, assertion);
}

#[test]
fn conformance_program_trust_list_accepts_valid_active_anchor() {
    let fp = valid_sha256_hex('a');
    let anchor = TrustAnchorRecord {
        subject_cn: "C2PA Conformance Root CA 2026".to_owned(),
        sha256_fingerprint_hex: fp.clone(),
        source: TrustListSource::ConformanceProgramTrustList,
        not_after_utc: "2030-12-31T23:59:59Z".to_owned(),
        revoked: false,
    };
    let policy = TrustListPolicy::c2pa_2_5_conformance(vec![anchor.clone()]);

    // Case-insensitive hex fingerprint verification must succeed before expiry
    let verified = policy
        .verify_signer_fingerprint(&fp.to_ascii_uppercase(), "2026-12-17T12:00:00Z")
        .expect("active C2PA Conformance Program anchor must be accepted");
    assert_eq!(verified, anchor);
}

#[test]
fn trust_list_policy_rejects_deprecated_interim_expired_revoked_and_malformed_anchors() {
    assert_eq!(INTERIM_TRUST_LIST_DEPRECATION_DATE, "2025-12-31");

    let interim_fp = valid_sha256_hex('b');
    let expired_fp = valid_sha256_hex('c');
    let revoked_fp = valid_sha256_hex('d');
    let custom_fp = valid_sha256_hex('e');

    let policy = TrustListPolicy::c2pa_2_5_conformance(vec![
        TrustAnchorRecord {
            subject_cn: "Legacy Interim Test Root".to_owned(),
            sha256_fingerprint_hex: interim_fp.clone(),
            source: TrustListSource::InterimTrustList,
            not_after_utc: "2028-01-01T00:00:00Z".to_owned(),
            revoked: false,
        },
        TrustAnchorRecord {
            subject_cn: "Expired Conformance Root".to_owned(),
            sha256_fingerprint_hex: expired_fp.clone(),
            source: TrustListSource::ConformanceProgramTrustList,
            not_after_utc: "2026-12-16T23:59:59Z".to_owned(),
            revoked: false,
        },
        TrustAnchorRecord {
            subject_cn: "Revoked Conformance Root".to_owned(),
            sha256_fingerprint_hex: revoked_fp.clone(),
            source: TrustListSource::ConformanceProgramTrustList,
            not_after_utc: "2030-01-01T00:00:00Z".to_owned(),
            revoked: true,
        },
        TrustAnchorRecord {
            subject_cn: "Private Enterprise Root".to_owned(),
            sha256_fingerprint_hex: custom_fp.clone(),
            source: TrustListSource::CustomEnterpriseTrustList,
            not_after_utc: "2030-01-01T00:00:00Z".to_owned(),
            revoked: false,
        },
    ]);

    let eval_now = "2026-12-17T12:00:00Z";

    let interim_err = policy
        .verify_signer_fingerprint(&interim_fp, eval_now)
        .expect_err("InterimTrustList must be rejected fail-closed");
    assert!(matches!(
        interim_err,
        C2paError::InvalidClaim { ref reason } if reason.contains("InterimTrustList") && reason.contains("2025-12-31")
    ));

    let expired_err = policy
        .verify_signer_fingerprint(&expired_fp, eval_now)
        .expect_err("expired anchor must be rejected");
    assert!(matches!(
        expired_err,
        C2paError::InvalidClaim { ref reason } if reason.contains("expired")
    ));

    let revoked_err = policy
        .verify_signer_fingerprint(&revoked_fp, eval_now)
        .expect_err("revoked anchor must be rejected");
    assert!(matches!(
        revoked_err,
        C2paError::InvalidClaim { ref reason } if reason.contains("revoked")
    ));

    let custom_err = policy
        .verify_signer_fingerprint(&custom_fp, eval_now)
        .expect_err("custom enterprise anchor must be rejected under strict conformance policy");
    assert!(matches!(custom_err, C2paError::InvalidClaim { .. }));

    // Empty, short, and non-hex SHA-256 fingerprints fail closed
    assert!(matches!(
        policy.verify_signer_fingerprint("", eval_now).unwrap_err(),
        C2paError::InvalidCryptoMaterial { .. }
    ));
    assert!(matches!(
        policy.verify_signer_fingerprint("deadbeef", eval_now).unwrap_err(),
        C2paError::InvalidCryptoMaterial { .. }
    ));
    let non_hex: String = std::iter::repeat_n('z', 64).collect();
    assert!(matches!(
        policy.verify_signer_fingerprint(&non_hex, eval_now).unwrap_err(),
        C2paError::InvalidCryptoMaterial { .. }
    ));
}

#[test]
fn actions_v2_rejects_invalid_actions_timestamps_and_labels() {
    // Empty actions list
    assert!(ActionsV2Assertion::new(vec![]).is_err());

    // Non-c2pa action verb
    let bad_verb = ActionV2 {
        action: "custom.edited".to_owned(),
        when: "2026-12-17T10:00:00Z".to_owned(),
        software_agent: SoftwareAgentInfo {
            name: "CapStudio".to_owned(),
            version: "0.1.0".to_owned(),
            operating_system: None,
        },
        digital_source_type: DigitalSourceType::TrainedAlgorithmicMedia,
        ingredients: vec![],
    };
    assert!(ActionsV2Assertion::new(vec![bad_verb]).is_err());

    // Invalid ISO-8601 date (2026 is not a leap year)
    let bad_ts = ActionV2 {
        action: "c2pa.created".to_owned(),
        when: "2026-02-29T10:00:00Z".to_owned(),
        software_agent: SoftwareAgentInfo {
            name: "CapStudio".to_owned(),
            version: "0.1.0".to_owned(),
            operating_system: None,
        },
        digital_source_type: DigitalSourceType::TrainedAlgorithmicMedia,
        ingredients: vec![],
    };
    assert!(ActionsV2Assertion::new(vec![bad_ts]).is_err());

    // Wrong assertion label in JSON
    let wrong_label_json = r#"{
        "label": "c2pa.actions",
        "actions": [{
            "action": "c2pa.created",
            "when": "2026-12-17T10:00:00Z",
            "softwareAgent": { "name": "CapStudio", "version": "0.1.0" },
            "digitalSourceType": "http://cv.iptc.org/newscodes/digitalsourcetype/trainedAlgorithmicMedia"
        }]
    }"#;
    assert!(ActionsV2Assertion::from_json(wrong_label_json).is_err());
}
