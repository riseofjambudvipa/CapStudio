// SPDX-License-Identifier: Apache-2.0

use capstudio_c2pa::actions_v2::{TrustAnchorRecord, TrustListPolicy, TrustListSource};

#[test]
fn trust_list_policy_rejects_revoked_duplicate_fingerprint() {
    let fp = "a".repeat(64);
    let active = TrustAnchorRecord {
        subject_cn: "Active Anchor".to_owned(),
        sha256_fingerprint_hex: fp.clone(),
        source: TrustListSource::ConformanceProgramTrustList,
        not_after_utc: "2028-01-01T00:00:00Z".to_owned(),
        revoked: false,
    };
    let revoked = TrustAnchorRecord {
        subject_cn: "Revoked Duplicate".to_owned(),
        sha256_fingerprint_hex: fp.clone(),
        source: TrustListSource::ConformanceProgramTrustList,
        not_after_utc: "2028-01-01T00:00:00Z".to_owned(),
        revoked: true,
    };

    // Positive: single active anchor passes.
    let ok_policy = TrustListPolicy::c2pa_2_5_conformance(vec![active.clone()]);
    assert!(
        ok_policy
            .verify_signer_fingerprint(&fp, "2026-06-01T00:00:00Z")
            .is_ok()
    );

    // Negative: duplicate entry with revoked=true later in the list must fail closed.
    let dup_policy = TrustListPolicy::c2pa_2_5_conformance(vec![active, revoked]);
    assert!(
        dup_policy
            .verify_signer_fingerprint(&fp, "2026-06-01T00:00:00Z")
            .is_err()
    );
}
