// SPDX-License-Identifier: Apache-2.0

//! `capstudio-c2pa`: C2PA 2.4/2.5 (`c2pa.hash.bmff.v3`, `c2pa.actions.v2`) Content Credentials
//! signer, verifier, Conformance Trust List policy, and ISO-BMFF hard-binding hasher for CapStudio.

pub mod actions_v2;
pub mod bmff;
pub mod error;
pub mod lineage_verify;
pub mod manifest;

pub use actions_v2::{
    ACTIONS_V2_LABEL, ActionV2, ActionsV2Assertion, INTERIM_TRUST_LIST_DEPRECATION_DATE,
    IngredientReference, SoftwareAgentInfo, TrustAnchorRecord, TrustListPolicy, TrustListSource,
};
pub use bmff::{
    BmffBoxSpan, BmffExclusion, BmffHashAlgorithm, BmffHashV3Assertion, C2PA_JUMBF_UUID,
    compute_bmff_hash_v3, embed_c2pa_uuid_box, extract_c2pa_uuid_box, parse_top_level_boxes,
};
pub use error::{C2paError, C2paResult};
pub use lineage_verify::{
    C2PA_JUMBF_SUPERBOX_UUID, C2paManifestNode, LineageVerifyReport, verify_c2pa_edit_lineage,
};
pub use manifest::{
    C2paAction, C2paClaimV2, C2paSpecVersion, ContentCredentialsSigner, ContentCredentialsVerifier,
    DigitalSourceType, Ed25519C2paSigner, Ed25519C2paVerifier, SignedC2paManifest,
    SigningRequest, VerificationReport,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn build_box(fourcc: &[u8; 4], payload: &[u8]) -> Vec<u8> {
        let len = (8 + payload.len()) as u32;
        let mut out = Vec::with_capacity(len as usize);
        out.extend_from_slice(&len.to_be_bytes());
        out.extend_from_slice(fourcc);
        out.extend_from_slice(payload);
        out
    }

    fn sample_mp4_bytes() -> Vec<u8> {
        let mut mp4 = Vec::new();
        mp4.extend_from_slice(&build_box(b"ftyp", b"isom\x00\x00\x02\x00isomiso2mp41"));
        mp4.extend_from_slice(&build_box(b"moov", b"capstudio-moov-header-v1"));
        mp4.extend_from_slice(&build_box(b"mdat", b"encoded-av1-video-frame-payload-0123456789"));
        mp4
    }

    fn sample_request() -> SigningRequest {
        SigningRequest {
            spec_version: C2paSpecVersion::V2_5,
            claim_generator: "CapStudio 0.1.0".to_owned(),
            instance_id: "urn:uuid:123e4567-e89b-12d3-a456-426614174000".to_owned(),
            created_at_utc: "2026-12-14T16:30:00Z".to_owned(),
            actions: vec![C2paAction {
                action: "c2pa.created".to_owned(),
                software_agent: "CapStudio 0.1.0".to_owned(),
                digital_source_type: DigitalSourceType::TrainedAlgorithmicMedia,
            }],
            hash_alg: BmffHashAlgorithm::Sha256,
            ai_training_opt_out: true,
        }
    }

    #[test]
    fn sign_embed_and_verify_bmff_v3_round_trip_succeeds() {
        let mp4 = sample_mp4_bytes();
        let signer = Ed25519C2paSigner::from_seed([0x42u8; 32]);
        let verifier = Ed25519C2paVerifier;

        let manifest = signer
            .sign_bmff(&mp4, &sample_request())
            .expect("signing valid MP4 must succeed");
        let manifest_bytes = serde_json::to_vec(&manifest).expect("manifest serializes");

        let signed_mp4 =
            embed_c2pa_uuid_box(&mp4, &manifest_bytes).expect("embedding C2PA uuid box succeeds");
        let extracted = extract_c2pa_uuid_box(&signed_mp4)
            .expect("extraction succeeds")
            .expect("C2PA uuid box must be present");
        let decoded: SignedC2paManifest =
            serde_json::from_slice(&extracted).expect("extracted manifest decodes");

        let report = verifier
            .verify_bmff(&signed_mp4, &decoded)
            .expect("verification must pass even after embedding C2PA uuid box");
        assert!(report.valid);
        assert_eq!(report.spec_version, C2paSpecVersion::V2_5);
        assert!(report.is_synthetic_media);
        assert_eq!(report.hashed_box_count, 3);
        assert_eq!(report.signer_key_fingerprint.len(), 16);
    }

    #[test]
    fn verifier_rejects_tampered_mdat_bytes_and_tampered_signatures() {
        let mp4 = sample_mp4_bytes();
        let signer = Ed25519C2paSigner::from_seed([0x99u8; 32]);
        let verifier = Ed25519C2paVerifier;

        let manifest = signer
            .sign_bmff(&mp4, &sample_request())
            .expect("signing succeeds");

        // Flip 1 byte in mdat payload
        let mut tampered_mp4 = mp4.clone();
        let last = tampered_mp4.len() - 1;
        tampered_mp4[last] ^= 0x01;
        let err = verifier
            .verify_bmff(&tampered_mp4, &manifest)
            .expect_err("tampered media payload must fail hard-binding hash check");
        assert!(matches!(err, C2paError::BmffHashMismatch { .. }));

        // Tamper with signed claim JSON
        let mut tampered_manifest = manifest.clone();
        tampered_manifest.canonical_claim_json = tampered_manifest
            .canonical_claim_json
            .replace("CapStudio 0.1.0", "EvilEditor 9.9.9");
        let sig_err = verifier
            .verify_bmff(&mp4, &tampered_manifest)
            .expect_err("tampered claim JSON must fail Ed25519 verification");
        assert_eq!(sig_err, C2paError::InvalidSignature);
    }

    #[test]
    fn parser_and_signer_reject_corrupt_bmff_and_invalid_claims() {
        // Missing ftyp box
        let no_ftyp = build_box(b"mdat", b"raw-data");
        assert_eq!(
            parse_top_level_boxes(&no_ftyp).unwrap_err(),
            C2paError::MissingRequiredBox {
                box_type: "ftyp".to_owned()
            }
        );

        // Truncated box length exceeding buffer
        let truncated = [0, 0, 0, 64, b'f', b't', b'y', b'p', b'i', b's'];
        assert!(matches!(
            parse_top_level_boxes(&truncated).unwrap_err(),
            C2paError::InvalidBmffContainer { .. }
        ));

        // Empty actions in signing request
        let signer = Ed25519C2paSigner::from_seed([0x11u8; 32]);
        let mut bad_req = sample_request();
        bad_req.actions.clear();
        assert!(matches!(
            signer.sign_bmff(&sample_mp4_bytes(), &bad_req).unwrap_err(),
            C2paError::InvalidClaim { .. }
        ));
    }
}
