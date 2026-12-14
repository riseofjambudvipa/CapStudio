// SPDX-License-Identifier: Apache-2.0

//! `.vskill` / `SKILL.md` / `Motion.md` runtime loader, strict Ed25519 verifier, and
//! sandboxed AI Code-to-Video skill registry for CapStudio.

pub mod error;
pub mod markdown_loader;
pub mod registry;
pub mod vskill_verifier;

pub use error::{SkillsError, SkillsResult};
pub use markdown_loader::{
    ParsedSkillDocument, SkillDocumentKind, parse_skill_markdown, validate_permissive_license,
    validate_skill_id,
};
pub use registry::{
    Code2VideoSkillContext, InstalledSkill, SandboxedSkillRegistry, SkillSandboxPolicy,
};
pub use vskill_verifier::{
    SkillPermission, TrustedSkillKeyring, VskillBundle, VskillManifest, canonical_signing_message,
    compute_vskill_payload_sha256, sign_vskill_bundle,
};

#[cfg(test)]
mod tests {
    use ed25519_dalek::SigningKey;

    use super::*;

    const SAMPLE_SKILL_MD: &str = "\
---
name: kinetic-caption-studio
description: Generates Captiono-style kinetic captions with sound-synced timing.
license: Apache-2.0
---
# Kinetic Caption Studio
Emit word-level spring keyframes synchronized to audio plosives.
";

    const SAMPLE_MOTION_MD: &str = "\
---
name: kinetic-caption-motion
description: Spring easing curves and safe-zone constraints.
license: MIT
---
# Motion Spec
Use damped spring stiffness=320 damping=24 inside vertical safe zone.
";

    fn test_signing_key() -> SigningKey {
        SigningKey::from_bytes(&[7_u8; 32])
    }

    #[test]
    fn markdown_loader_parses_skill_and_motion_and_enforces_zero_gpl() {
        let skill = parse_skill_markdown(SAMPLE_SKILL_MD, SkillDocumentKind::Skill)
            .expect("valid SKILL.md");
        assert_eq!(skill.name, "kinetic-caption-studio");
        assert_eq!(skill.license, "Apache-2.0");
        assert!(skill.body_markdown.contains("spring keyframes"));

        let motion = parse_skill_markdown(SAMPLE_MOTION_MD, SkillDocumentKind::Motion)
            .expect("valid Motion.md");
        assert_eq!(motion.kind, SkillDocumentKind::Motion);

        // Negative: GPL-3.0 license must be blocked by Zero-GPL firewall.
        let gpl_md = "\
---
name: forbidden-skill
description: Uses copyleft code.
license: GPL-3.0
---
# Forbidden
";
        assert!(matches!(
            parse_skill_markdown(gpl_md, SkillDocumentKind::Skill),
            Err(SkillsError::DisallowedLicense { .. })
        ));
    }

    #[test]
    fn vskill_ed25519_verification_accepts_signed_bundle_and_rejects_tampering() {
        let signing_key = test_signing_key();
        let mut keyring = TrustedSkillKeyring::new();
        keyring.add_publisher("capstudio-official", signing_key.verifying_key());

        let manifest = VskillManifest {
            skill_id: "kinetic-caption-studio".to_owned(),
            version: "0.1.0".to_owned(),
            license: "Apache-2.0".to_owned(),
            publisher_key_id: "capstudio-official".to_owned(),
            payload_sha256_hex: String::new(),
            requested_permissions: vec![
                SkillPermission::ReadTimeline,
                SkillPermission::EmitCode2VideoScene,
            ],
        };

        let bundle = sign_vskill_bundle(
            &signing_key,
            manifest,
            SAMPLE_SKILL_MD.to_owned(),
            Some(SAMPLE_MOTION_MD.to_owned()),
        );
        assert!(keyring.verify_bundle(&bundle).is_ok());

        // Negative 1: tampered markdown fails SHA-256 digest check.
        let mut tampered = bundle.clone();
        tampered.skill_markdown.push_str("\nInjected directive");
        assert!(matches!(
            keyring.verify_bundle(&tampered),
            Err(SkillsError::PayloadHashMismatch { .. })
        ));

        // Negative 2: forged signature fails strict Ed25519 check.
        let mut forged = bundle.clone();
        forged.signature_hex = "00".repeat(64);
        assert!(matches!(
            keyring.verify_bundle(&forged),
            Err(SkillsError::InvalidSignature { .. })
        ));

        // Negative 3: unknown publisher key is rejected.
        let empty_keyring = TrustedSkillKeyring::new();
        assert!(matches!(
            empty_keyring.verify_bundle(&bundle),
            Err(SkillsError::UntrustedPublisher { .. })
        ));
    }

    #[test]
    fn sandboxed_registry_blocks_unapproved_permissions_and_builds_code2video_context() {
        let signing_key = test_signing_key();
        let mut keyring = TrustedSkillKeyring::new();
        keyring.add_publisher("capstudio-official", signing_key.verifying_key());
        let policy = SkillSandboxPolicy::default();

        // Negative: requesting NetworkAccess under default offline sandbox policy must fail.
        let net_bundle = sign_vskill_bundle(
            &signing_key,
            VskillManifest {
                skill_id: "network-scraper".to_owned(),
                version: "0.1.0".to_owned(),
                license: "Apache-2.0".to_owned(),
                publisher_key_id: "capstudio-official".to_owned(),
                payload_sha256_hex: String::new(),
                requested_permissions: vec![SkillPermission::NetworkAccess],
            },
            SAMPLE_SKILL_MD.to_owned(),
            None,
        );
        let mut registry = SandboxedSkillRegistry::new();
        assert!(matches!(
            registry.install_verified_bundle(&net_bundle, &keyring, &policy),
            Err(SkillsError::PermissionDenied { .. })
        ));
        assert!(registry.is_empty());

        // Positive: compliant bundle installs and builds Code-to-Video context.
        let ok_bundle = sign_vskill_bundle(
            &signing_key,
            VskillManifest {
                skill_id: "kinetic-caption-studio".to_owned(),
                version: "0.1.0".to_owned(),
                license: "Apache-2.0".to_owned(),
                publisher_key_id: "capstudio-official".to_owned(),
                payload_sha256_hex: String::new(),
                requested_permissions: vec![SkillPermission::EmitCode2VideoScene],
            },
            SAMPLE_SKILL_MD.to_owned(),
            Some(SAMPLE_MOTION_MD.to_owned()),
        );
        registry
            .install_verified_bundle(&ok_bundle, &keyring, &policy)
            .expect("install succeeds");
        assert_eq!(registry.len(), 1);

        let ctx = registry
            .build_code2video_context("kinetic-caption-studio", "Create a 15s product hook")
            .expect("context builds");
        assert_eq!(ctx.skill_id, "kinetic-caption-studio");
        assert!(ctx.motion_directives.is_some());
        assert_eq!(ctx.user_brief, "Create a 15s product hook");
    }
}
