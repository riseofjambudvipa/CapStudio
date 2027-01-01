// SPDX-License-Identifier: Apache-2.0

//! CapStudio hardened localhost MCP (`2026-07-28`) security middleware,
//! RFC 6902 `json-patch` dry-run diff preview planner, stateless protocol
//! orchestrator, and Ed25519 `.vskill` verifier.

#![deny(clippy::all)]
#![deny(missing_docs)]

pub mod chat_edit_verifier;
pub mod cine_focus_tool;
pub mod prompt_mask_tool;
pub mod dry_run;
pub mod dubbing_lipsync_tool;
pub mod error;
pub mod gaussian_splat_tool;
pub mod realtime_speech_tool;
pub mod http_server;
pub mod neural_stem_six_tool;
pub mod neural_stem_tool;
pub mod protocol_2026;
pub mod protocol_2026_tasks;
/// Closed-loop MCP review-to-edit orchestrator (`M38.1`).
pub mod review_edit_loop;
pub mod security;
pub mod mask_composite_tool;
pub mod dubbing_timeline_tool;
pub mod realtime_diarized_tool;
pub mod render_3d_relight_tool;
pub mod nextgen_onnx_tool;
pub mod semantic_broll_tool;
pub mod semantic_search_tool;
pub mod vskill;

pub use chat_edit_verifier::{
    AnnotateChip, GapEditMode, NormalizedPoint, PlannedTimelineEdit, SpeechCleanupPreset,
    StructuralProof, TimelineItemInstance, TwoPassVerificationReport, VisualAudioProof,
    plan_clip_removal_edit, validate_annotate_chips, verify_chat_edit_two_pass,
};
pub use dry_run::{DryRunPreview, plan_dry_run_patch, plan_dry_run_patch_json};
pub use dubbing_lipsync_tool::{
    DubbingLipSyncRequest, DubbingShotKind, MAX_DUBBING_DURATION_MS, MAX_LOCALE_TAG_BYTES,
    MIN_DUBBING_DURATION_MS, dubbing_lipsync_tool_descriptor, execute_dubbing_lipsync,
    parse_dubbing_lipsync_request, validate_dubbing_lipsync_firewall,
};
pub use cine_focus_tool::{
    CineFocusMcpRequest, MAX_MCP_CINE_FOCUS_DIM, MAX_MCP_CINE_FOCUS_FRAMES,
    MOBILE_CINE_FOCUS_MCP_VRAM_CAP_BYTES, cine_focus_tool_descriptor,
    execute_cine_focus_relight, parse_cine_focus_request, validate_cine_focus_mcp_firewall,
};
pub use neural_stem_six_tool::{
    NeuralStemSixRequest, execute_neural_stem_six_remix, neural_stem_six_tool_descriptor,
    parse_neural_stem_six_request, validate_neural_stem_six_firewall,
};
pub use prompt_mask_tool::{
    MAX_MCP_PROMPT_MASK_DIM, MAX_MCP_PROMPT_MASK_FRAMES, MOBILE_PROMPT_MASK_MCP_RAM_CAP_BYTES,
    PromptMaskTrackMcpRequest, execute_prompt_mask_track, parse_prompt_mask_request,
    prompt_mask_tool_descriptor, validate_prompt_mask_mcp_firewall,
};
pub use realtime_speech_tool::{
    MAX_MCP_SPEECH_CHUNKS, MAX_MCP_SPEECH_LATENCY_MS, MOBILE_SPEECH_MCP_RAM_CAP_MIB,
    RealtimeSpeechMcpRequest, execute_realtime_speech_tool, parse_realtime_speech_args,
    realtime_speech_tool_descriptor, validate_realtime_speech_mcp_firewall,
};
pub use gaussian_splat_tool::{
    GaussianSplatMcpRequest, MAX_MCP_FLYTHROUGH_FRAMES, MAX_MCP_SPLAT_COUNT, MAX_MCP_SPLAT_DIM,
    MOBILE_3DGS_MCP_VRAM_CAP_BYTES, execute_gaussian_splat_render, gaussian_splat_tool_descriptor,
    parse_gaussian_splat_request, validate_gaussian_splat_mcp_firewall,
};
pub use neural_stem_tool::{
    MAX_STEM_DURATION_MS, MAX_STEM_GAIN, MIN_STEM_DURATION_MS, MOBILE_STEM_RAM_CAP_BYTES,
    NeuralStemMode, NeuralStemRequest, execute_neural_stem_separate, neural_stem_tool_descriptor,
    parse_neural_stem_request, validate_neural_stem_firewall,
};
pub use error::{McpError, McpResult};
pub use http_server::{
    LocalMcpHttpServer, LocalMcpServerHandle, LocalhostMcpGuard, MAX_MCP_HTTP_BODY_BYTES,
    McpToolDescriptor, ParsedHttpRequest, capstudio_mcp_tools,
};
pub use protocol_2026::{
    AsyncTaskRecord, AsyncTaskState, AtomicBatchReport, AtomicToolBatchStep,
    CachedToolsListResponse, DEFAULT_TOOLS_CACHE_SCOPE, DEFAULT_TOOLS_CACHE_TTL_MS,
    MCP_TASKS_EXTENSION_ID, McpTaskOrchestrator, ServerDiscoverResponse, SubscriptionFilter,
    SubscriptionRegistration, SubscriptionRegistry, ToolsCachePolicy, build_server_discover,
    capstudio_server_discover, compute_tools_etag, execute_atomic_tool_batch,
    handle_cacheable_tools_list,
};
pub use json_patch::Patch as JsonPatch;
pub use review_edit_loop::{
    MAX_LOOP_REVIEW_ITEMS, ReviewEditLoop, ReviewLoopItem, ReviewPatchProposal,
    ReviewResolutionReceipt,
};
pub use mask_composite_tool::{
    MCP_MASK_COMPOSITE_MAX_RAM_MIB, MaskCompositeToolRequest, execute_mask_composite_tool,
    mask_composite_tool_descriptor, parse_mask_composite_request,
    validate_mask_composite_mcp_firewall,
};
pub use render_3d_relight_tool::{
    MCP_RENDER_3D_RELIGHT_MAX_VRAM_MIB, Render3dRelightToolRequest, execute_render_3d_relight_tool,
    parse_render_3d_relight_request, render_3d_relight_tool_descriptor,
    validate_render_3d_relight_mcp_firewall,
};
pub use dubbing_timeline_tool::{
    DUBBING_BATCH_PLAN_TOOL_NAME, DubbingBatchToolRequest, dubbing_timeline_tool_descriptor,
    execute_dubbing_timeline_tool, parse_dubbing_timeline_request, validate_dubbing_timeline_mcp_firewall,
};
pub use realtime_diarized_tool::{
    MCP_REALTIME_DIARIZED_MAX_RAM_MIB, RealtimeDiarizedToolRequest,
    execute_realtime_diarized_tool, parse_realtime_diarized_request,
    realtime_diarized_tool_descriptor, validate_realtime_diarized_mcp_firewall,
};
pub use nextgen_onnx_tool::{
    MAX_MCP_ONNX_STAGES, NextGenOnnxMcpStage, NextGenOnnxPlanMcpRequest,
    ONNX_MCP_RAM_CEILING_MIB, execute_nextgen_onnx_plan, nextgen_onnx_tool_descriptor,
    parse_nextgen_onnx_request, validate_nextgen_onnx_mcp_stage,
};
pub use semantic_broll_tool::{
    BROLL_MCP_RAM_CEILING_MIB, DEFAULT_BROLL_MCP_MODEL, MAX_MCP_BROLL_CUES,
    SemanticBrollPlanRequest, execute_semantic_broll_plan, parse_semantic_broll_request,
    semantic_broll_tool_descriptor, validate_semantic_broll_firewall,
};
pub use semantic_search_tool::{
    MAX_SEMANTIC_MEDIA_IDS, MAX_SEMANTIC_QUERY_BYTES, MAX_SEMANTIC_TOP_K, SEMANTIC_RRF_K,
    SemanticSearchMode, SemanticSearchRequest, execute_semantic_search,
    parse_semantic_search_request, semantic_search_tool_descriptor,
};
pub use security::{
    MCP_PROTOCOL_VERSION, MIN_BEARER_TOKEN_BYTES, McpHttpRequestMeta, McpSecurityPolicy,
    validate_localhost_request,
};
pub use vskill::{SignedVSkillBundle, VSkillManifest, sign_vskill_bundle, verify_vskill_bundle};

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn test_policy() -> McpSecurityPolicy {
        McpSecurityPolicy {
            bearer_token: "capstudio_session_token_0123456789abcdef".to_string(),
            allowed_ports: vec![43_120],
            max_body_bytes: 64 * 1024,
        }
    }

    #[test]
    fn localhost_mcp_middleware_accepts_valid_post_and_blocks_attacks() {
        let policy = test_policy();
        let auth = format!("Bearer {}", policy.bearer_token);

        let valid = McpHttpRequestMeta {
            method: "POST",
            host: Some("127.0.0.1:43120"),
            origin: Some("http://localhost:43120"),
            authorization: Some(&auth),
            protocol_version: Some(MCP_PROTOCOL_VERSION),
            content_type: Some("application/json; charset=utf-8"),
            body_bytes: 256,
        };
        validate_localhost_request(&policy, &valid).expect("valid localhost request");

        // Block GET requests
        let mut get_req = valid.clone();
        get_req.method = "GET";
        assert!(matches!(
            validate_localhost_request(&policy, &get_req),
            Err(McpError::MethodNotAllowed(_))
        ));

        // Block outdated protocol version
        let mut bad_proto = valid.clone();
        bad_proto.protocol_version = Some("2025-03-26");
        assert!(matches!(
            validate_localhost_request(&policy, &bad_proto),
            Err(McpError::InvalidProtocolVersion(_))
        ));

        // Block DNS rebinding Host
        let mut rebind = valid.clone();
        rebind.host = Some("attacker.example:43120");
        assert!(matches!(
            validate_localhost_request(&policy, &rebind),
            Err(McpError::ForbiddenHost(_))
        ));

        // Block cross-origin browser request
        let mut csrf = valid.clone();
        csrf.origin = Some("https://evil.example");
        assert!(matches!(
            validate_localhost_request(&policy, &csrf),
            Err(McpError::ForbiddenOrigin(_))
        ));

        // Block bad bearer token
        let mut bad_auth = valid;
        bad_auth.authorization = Some("Bearer wrong_token_000000000000000000000000");
        assert!(matches!(
            validate_localhost_request(&policy, &bad_auth),
            Err(McpError::Unauthorized(_))
        ));
    }

    #[test]
    fn json_patch_dry_run_previews_changes_without_mutating_live_state() {
        let live_state = json!({
            "project": "capstudio_demo",
            "fps": 30,
            "tracks": [
                { "id": "v1", "muted": false }
            ]
        });

        let patch_json = r#"[
            { "op": "test", "path": "/fps", "value": 30 },
            { "op": "replace", "path": "/fps", "value": 60 },
            { "op": "replace", "path": "/tracks/0/muted", "value": true }
        ]"#;

        let preview =
            plan_dry_run_patch_json(&live_state, patch_json).expect("dry run should succeed");

        assert!(preview.has_changes);
        assert_eq!(live_state["fps"], 30);
        assert_eq!(preview.after["fps"], 60);
        assert_eq!(preview.after["tracks"][0]["muted"], true);
        assert_eq!(
            preview.touched_paths,
            vec!["/fps".to_string(), "/tracks/0/muted".to_string()]
        );

        // Failing `test` precondition must fail closed.
        let bad_patch = r#"[{ "op": "test", "path": "/fps", "value": 24 }]"#;
        assert!(matches!(
            plan_dry_run_patch_json(&live_state, bad_patch),
            Err(McpError::DryRunPatchFailed(_))
        ));
    }

    #[test]
    fn vskill_ed25519_verification_accepts_signed_bundle_and_rejects_tampering() {
        let seed = [0x42_u8; 32];
        let manifest = VSkillManifest {
            skill_id: "org.capstudio.kinetic_captions".to_string(),
            version: "0.1.0".to_string(),
            author: "CapStudio Maintainers".to_string(),
            capabilities: vec!["timeline.read".to_string(), "captions.preview".to_string()],
            min_capstudio_version: "0.1.0".to_string(),
        };

        let bundle = sign_vskill_bundle(manifest, b"{\"preset\":\"captiono_typewriter\"}".to_vec(), &seed)
            .expect("sign vskill");

        let trusted_keys = [bundle.public_key_hex.as_str()];
        verify_vskill_bundle(&bundle, &trusted_keys).expect("verify trusted vskill");

        // Reject untrusted signer
        let untrusted_err = verify_vskill_bundle(&bundle, &[]);
        assert!(matches!(
            untrusted_err,
            Err(McpError::InvalidSkillSignature(_))
        ));

        // Reject tampered payload
        let mut tampered_payload = bundle.clone();
        tampered_payload.payload[0] ^= 0x01;
        assert!(matches!(
            verify_vskill_bundle(&tampered_payload, &trusted_keys),
            Err(McpError::InvalidSkillSignature(_))
        ));

        // Reject tampered manifest capabilities
        let mut tampered_manifest = bundle.clone();
        tampered_manifest
            .manifest
            .capabilities
            .push("shell.exec".to_string());
        assert!(matches!(
            verify_vskill_bundle(&tampered_manifest, &trusted_keys),
            Err(McpError::InvalidSkillSignature(_))
        ));
    }
}
