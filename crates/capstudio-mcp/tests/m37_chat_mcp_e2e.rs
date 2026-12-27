// SPDX-License-Identifier: Apache-2.0

use std::io::{Read, Write};
use std::net::TcpStream;

use capstudio_mcp::{
    AnnotateChip, GapEditMode, LocalMcpHttpServer, MCP_PROTOCOL_VERSION, NormalizedPoint,
    SpeechCleanupPreset, StructuralProof, TimelineItemInstance, VisualAudioProof,
    plan_clip_removal_edit, validate_annotate_chips, verify_chat_edit_two_pass,
};
use serde_json::{Value, json};

fn send_mcp_post(addr: std::net::SocketAddr, session_id: &str, payload: &Value) -> Value {
    let body = serde_json::to_vec(payload).expect("serialize JSON-RPC");
    let mut stream = TcpStream::connect(addr).expect("connect localhost MCP");
    let req = format!(
        "POST /mcp HTTP/1.1\r\nHost: {addr}\r\nOrigin: http://localhost:{}\r\nContent-Type: application/json\r\nMcp-Protocol-Version: {MCP_PROTOCOL_VERSION}\r\nMcp-Session-Id: {session_id}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        addr.port(),
        body.len()
    );
    stream.write_all(req.as_bytes()).expect("write headers");
    stream.write_all(&body).expect("write body");
    let mut raw = String::new();
    stream.read_to_string(&mut raw).expect("read response");
    let (_, json_body) = raw.split_once("\r\n\r\n").expect("HTTP response split");
    serde_json::from_str(json_body).expect("valid JSON-RPC response")
}

#[test]
fn annotate_chips_and_gap_preserving_vs_ripple_planner_work_end_to_end() {
    let chips = vec![
        AnnotateChip::ClipRef {
            clip_id: "c2".to_owned(),
            track_id: "v1".to_owned(),
        },
        AnnotateChip::FrameRangeRef {
            start_frame: 30,
            end_frame: 90,
        },
        AnnotateChip::TranscriptSpanRef {
            start_word_idx: 4,
            end_word_idx: 8,
            excerpt: "um actually wait".to_owned(),
        },
        AnnotateChip::RegionBoxRef {
            x: 0.1,
            y: 0.2,
            w: 0.5,
            h: 0.4,
        },
        AnnotateChip::PenMaskRef {
            frame_index: 45,
            points: vec![
                NormalizedPoint { x: 0.2, y: 0.2 },
                NormalizedPoint { x: 0.4, y: 0.4 },
            ],
        },
    ];
    validate_annotate_chips(&chips).expect("all 5 chip kinds valid");
    assert_eq!(SpeechCleanupPreset::Tight.min_pause_ms(), 220);

    let items = vec![
        TimelineItemInstance {
            item_id: "c1".to_owned(),
            asset_id: "a1".to_owned(),
            track_id: "v1".to_owned(),
            start_frame: 0,
            duration_frames: 30,
        },
        TimelineItemInstance {
            item_id: "c2".to_owned(),
            asset_id: "a2".to_owned(),
            track_id: "v1".to_owned(),
            start_frame: 30,
            duration_frames: 60,
        },
        TimelineItemInstance {
            item_id: "c3".to_owned(),
            asset_id: "a3".to_owned(),
            track_id: "v1".to_owned(),
            start_frame: 90,
            duration_frames: 45,
        },
        TimelineItemInstance {
            item_id: "b1".to_owned(),
            asset_id: "a4".to_owned(),
            track_id: "v2".to_owned(),
            start_frame: 90,
            duration_frames: 45,
        },
    ];

    // Default PreserveGap leaves [30, 90) open and does NOT move c3.
    let gap_plan =
        plan_clip_removal_edit(&items, "c2", GapEditMode::PreserveGap).expect("gap plan");
    assert_eq!(gap_plan.created_gap_frames, Some((30, 90)));
    assert_eq!(gap_plan.rippled_item_count, 0);
    assert_eq!(gap_plan.items[1].start_frame, 90);

    // Explicit SameTrackRipple shifts c3 on v1 left to frame 30, leaving v2's b1 untouched.
    let ripple_plan =
        plan_clip_removal_edit(&items, "c2", GapEditMode::SameTrackRipple).expect("ripple plan");
    assert_eq!(ripple_plan.created_gap_frames, None);
    assert_eq!(ripple_plan.rippled_item_count, 1);
    assert_eq!(ripple_plan.items[1].start_frame, 30);
    assert_eq!(ripple_plan.items[2].start_frame, 90);
}

#[test]
fn two_pass_verification_gate_rejects_structural_only_proof() {
    let structural = StructuralProof {
        expected_item_count: 3,
        observed_item_count: 3,
        project_revision: 7,
        invariants_matched: true,
    };

    // Pass 1 alone MUST fail closed (never trust mutation metadata without visual proof).
    let structural_only = verify_chat_edit_two_pass(Some(&structural), None);
    assert!(!structural_only.verified);
    assert!(structural_only.structural_ok);
    assert!(!structural_only.visual_audio_ok);

    let visual = VisualAudioProof {
        inspected_frames: vec![30, 60],
        preview_mean_luma: 120.5,
        audio_peak_dbfs: -1.6,
        visual_artifacts_clear: true,
    };
    let both = verify_chat_edit_two_pass(Some(&structural), Some(&visual));
    assert!(both.verified);
    assert!(both.failure_reasons.is_empty());
}

#[test]
fn live_localhost_mcp_wires_discover_etag_subscriptions_tasks_and_timeline_ops() {
    let session_id = "m37_session_0123456789abcdef";
    let server = LocalMcpHttpServer::bind_loopback(0, session_id.to_owned()).expect("bind MCP");
    let addr = server.local_addr();
    let handle = server.spawn().expect("spawn MCP");

    // 1. server/discover
    let disc = send_mcp_post(
        addr,
        session_id,
        &json!({"jsonrpc": "2.0", "id": 1, "method": "server/discover"}),
    );
    assert_eq!(disc["result"]["stateless"], true);

    // 2. tools/list + conditional ETag hit
    let list = send_mcp_post(
        addr,
        session_id,
        &json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
    );
    let etag = list["result"]["etag"].as_str().expect("etag").to_owned();
    let cached = send_mcp_post(
        addr,
        session_id,
        &json!({"jsonrpc": "2.0", "id": 3, "method": "tools/list", "params": {"ifNoneMatch": etag}}),
    );
    assert_eq!(cached["result"]["notModified"], true);

    // 3. subscriptions/listen + tasks/create + tasks/get
    let sub = send_mcp_post(
        addr,
        session_id,
        &json!({
            "jsonrpc": "2.0",
            "id": 4,
            "method": "subscriptions/listen",
            "params": {"topic": "timeline/clips", "eventTypes": ["changed"], "includePayload": true}
        }),
    );
    assert_eq!(sub["result"]["active"], true);

    let task = send_mcp_post(
        addr,
        session_id,
        &json!({"jsonrpc": "2.0", "id": 5, "method": "tasks/create", "params": {"tool": "export.mp4"}}),
    );
    let task_id = task["result"]["taskId"].as_str().expect("taskId").to_owned();
    let fetched = send_mcp_post(
        addr,
        session_id,
        &json!({"jsonrpc": "2.0", "id": 6, "method": "tasks/get", "params": {"taskId": task_id}}),
    );
    assert_eq!(fetched["result"]["tool"], "export.mp4");

    // 4. Live state-backed timeline.add_clip + timeline.undo
    let clip = send_mcp_post(
        addr,
        session_id,
        &json!({
            "jsonrpc": "2.0",
            "id": 7,
            "method": "tools/call",
            "params": {"name": "timeline.add_clip", "arguments": {"track_id": "track_1", "asset_id": "a1", "start_frame": 15}}
        }),
    );
    assert_eq!(clip["result"]["structuredContent"]["clip_id"], "clip_1");
    let undo = send_mcp_post(
        addr,
        session_id,
        &json!({"jsonrpc": "2.0", "id": 8, "method": "tools/call", "params": {"name": "timeline.undo"}}),
    );
    assert_eq!(undo["result"]["structuredContent"]["status"], "undone");

    drop(handle);
}
