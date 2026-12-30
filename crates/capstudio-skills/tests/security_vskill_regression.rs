// SPDX-License-Identifier: Apache-2.0

use capstudio_skills::{
    SkillDocumentKind, SkillPermission, SandboxedSkillRegistry, SkillSandboxPolicy, TrustedSkillKeyring,
    VskillManifest, canonical_signing_message, parse_motion_spec, parse_skill_markdown,
    sign_vskill_bundle,
};
use ed25519_dalek::SigningKey;

#[test]
fn canonical_signing_message_prevents_colon_delimiter_collision() {
    let m1 = VskillManifest {
        skill_id: "cinematic-grade".to_owned(),
        version: "1.0:MIT".to_owned(),
        license: "Apache-2.0".to_owned(),
        publisher_key_id: "pub-1".to_owned(),
        payload_sha256_hex: "aa".repeat(32),
        requested_permissions: vec![SkillPermission::ReadTimeline],
    };
    let m2 = VskillManifest {
        skill_id: "cinematic-grade".to_owned(),
        version: "1.0".to_owned(),
        license: "MIT:Apache-2.0".to_owned(),
        publisher_key_id: "pub-1".to_owned(),
        payload_sha256_hex: "aa".repeat(32),
        requested_permissions: vec![SkillPermission::ReadTimeline],
    };
    assert_ne!(
        canonical_signing_message(&m1),
        canonical_signing_message(&m2),
        "length-prefixed signing message must prevent field-boundary collision"
    );
}

#[test]
fn registry_rejects_frontmatter_name_or_license_mismatch() {
    let signing_key = SigningKey::from_bytes(&[7u8; 32]);
    let mut keyring = TrustedSkillKeyring::new();
    keyring.add_publisher("pub-1", signing_key.verifying_key());
    let policy = SkillSandboxPolicy::default();

    let good_md = "---\nname: reel-cut\ndescription: Clean cut\nlicense: Apache-2.0\n---\nCut cleanly.";
    let manifest = VskillManifest {
        skill_id: "reel-cut".to_owned(),
        version: "1.0.0".to_owned(),
        license: "Apache-2.0".to_owned(),
        publisher_key_id: "pub-1".to_owned(),
        payload_sha256_hex: String::new(),
        requested_permissions: vec![SkillPermission::ReadTimeline],
    };

    let good_bundle = sign_vskill_bundle(&signing_key, manifest.clone(), good_md.to_owned(), None);
    let mut registry = SandboxedSkillRegistry::new();
    assert!(registry.install_verified_bundle(&good_bundle, &keyring, &policy).is_ok());

    let bad_name_md = "---\nname: other-skill\ndescription: Spoof\nlicense: Apache-2.0\n---\nSpoof.";
    let bad_bundle = sign_vskill_bundle(&signing_key, manifest, bad_name_md.to_owned(), None);
    let mut registry2 = SandboxedSkillRegistry::new();
    assert!(registry2.install_verified_bundle(&bad_bundle, &keyring, &policy).is_err());
}

#[test]
fn motion_spec_rejects_excessive_directives_during_parse() {
    let mut body = String::from("---\nname: motion-cap\ndescription: Motion\nlicense: MIT\n---\n");
    for idx in 0..80 {
        body.push_str(&format!(
            "- motion: target=layer_{idx} | property=opacity | duration_ms=300\n"
        ));
    }
    let doc = parse_skill_markdown(&body, SkillDocumentKind::Motion).expect("valid markdown");
    assert!(parse_motion_spec(&doc).is_err());
}
