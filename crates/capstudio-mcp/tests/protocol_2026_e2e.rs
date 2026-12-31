// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for stateless MCP `2026-07-28` capability discovery, ETag caching,
//! `subscriptions/listen` filter validation, `io.modelcontextprotocol/tasks` lifecycle,
//! and atomic multi-tool RFC 6902 rollback.

use capstudio_mcp::{
    AsyncTaskState, AtomicToolBatchStep, DEFAULT_TOOLS_CACHE_SCOPE, DEFAULT_TOOLS_CACHE_TTL_MS,
    MCP_PROTOCOL_VERSION, MCP_TASKS_EXTENSION_ID, McpError, McpTaskOrchestrator, McpToolDescriptor,
    SubscriptionFilter, SubscriptionRegistry, build_server_discover, capstudio_mcp_tools,
    capstudio_server_discover, compute_tools_etag, execute_atomic_tool_batch,
    handle_cacheable_tools_list,
};
use json_patch::Patch;
use serde_json::json;

fn parse_patch(raw: &str) -> Patch {
    serde_json::from_str(raw).expect("valid RFC 6902 JSON patch")
}

#[test]
fn server_discover_and_tools_list_etag_cache_hit_miss() {
    let discover = capstudio_server_discover();
    assert_eq!(discover.protocol_version, MCP_PROTOCOL_VERSION);
    assert_eq!(discover.server_name, "capstudio-mcp");
    assert!(discover.stateless);
    assert!(discover.subscriptions_supported);
    assert_eq!(discover.tools_cache.ttl_ms, DEFAULT_TOOLS_CACHE_TTL_MS);
    assert_eq!(discover.tools_cache.cache_scope, DEFAULT_TOOLS_CACHE_SCOPE);
    assert!(
        discover
            .extensions
            .iter()
            .any(|ext| ext == MCP_TASKS_EXTENSION_ID)
    );

    // Deterministic ETag regardless of input slice order.
    let tools = capstudio_mcp_tools();
    let mut reversed = tools.clone();
    reversed.reverse();
    let etag_a = compute_tools_etag(&tools);
    let etag_b = compute_tools_etag(&reversed);
    assert_eq!(etag_a, etag_b);
    assert_eq!(discover.tools_cache.etag, etag_a);

    // Cache miss when If-None-Match is omitted or stale.
    let miss_none = handle_cacheable_tools_list(&tools, None);
    assert!(!miss_none.not_modified);
    assert_eq!(miss_none.etag, etag_a);
    assert_eq!(miss_none.tools.as_ref().map(Vec::len), Some(tools.len()));

    let miss_stale = handle_cacheable_tools_list(&tools, Some("\"mcp-tools-0000\""));
    assert!(!miss_stale.not_modified);
    assert!(miss_stale.tools.is_some());

    // Cache hit when If-None-Match matches current deterministic ETag.
    let hit = handle_cacheable_tools_list(&tools, Some(&etag_a));
    assert!(hit.not_modified);
    assert_eq!(hit.etag, etag_a);
    assert!(hit.tools.is_none());

    // Adding a tool must deterministically change the ETag.
    let mut extended = tools;
    extended.push(McpToolDescriptor {
        name: "review.add_comment".to_string(),
        description: "Attach a frame-accurate review comment.".to_string(),
        input_schema: json!({"type": "object"}),
    });
    let discover_extended = build_server_discover(&extended);
    assert_ne!(discover_extended.tools_cache.etag, etag_a);
}

#[test]
fn subscriptions_listen_validates_filters_and_enforces_bounds() {
    assert!(matches!(
        SubscriptionRegistry::new(0),
        Err(McpError::InvalidArgument(_))
    ));

    let mut registry = SubscriptionRegistry::new(2).expect("bounded registry");

    let sub1 = registry
        .register(&SubscriptionFilter {
            topic: "timeline/project-42".to_string(),
            event_types: vec![
                "clip.updated".to_string(),
                "clip.updated".to_string(),
                "marker.added".to_string(),
            ],
            include_payload: true,
        })
        .expect("valid timeline subscription");
    assert!(sub1.active);
    assert_eq!(sub1.topic, "timeline/project-42");
    assert_eq!(
        sub1.event_types,
        vec!["clip.updated".to_string(), "marker.added".to_string()]
    );

    // Reject empty topic, wildcards, traversal, unknown namespace, and empty/bad event types.
    for bad_filter in [
        SubscriptionFilter {
            topic: "   ".to_string(),
            event_types: vec!["changed".to_string()],
            include_payload: false,
        },
        SubscriptionFilter {
            topic: "timeline/*".to_string(),
            event_types: vec!["changed".to_string()],
            include_payload: false,
        },
        SubscriptionFilter {
            topic: "timeline/../secret".to_string(),
            event_types: vec!["changed".to_string()],
            include_payload: false,
        },
        SubscriptionFilter {
            topic: "system/internal".to_string(),
            event_types: vec!["changed".to_string()],
            include_payload: false,
        },
        SubscriptionFilter {
            topic: "tasks/".to_string(),
            event_types: vec!["progress".to_string()],
            include_payload: false,
        },
        SubscriptionFilter {
            topic: "tasks/export".to_string(),
            event_types: vec![],
            include_payload: false,
        },
        SubscriptionFilter {
            topic: "tasks/export".to_string(),
            event_types: vec!["bad event!".to_string()],
            include_payload: false,
        },
    ] {
        assert!(matches!(
            registry.register(&bad_filter),
            Err(McpError::InvalidArgument(_))
        ));
    }

    let sub2 = registry
        .register(&SubscriptionFilter {
            topic: "tasks/export-jobs".to_string(),
            event_types: vec!["progress".to_string(), "completed".to_string()],
            include_payload: false,
        })
        .expect("second valid subscription");
    assert_eq!(registry.list().len(), 2);

    // Capacity exceeded must fail closed.
    let overflow = registry.register(&SubscriptionFilter {
        topic: "review/main".to_string(),
        event_types: vec!["comment.added".to_string()],
        include_payload: true,
    });
    assert!(matches!(overflow, Err(McpError::InvalidPayload(_))));

    // Unsubscribing frees capacity cleanly.
    assert!(registry.unsubscribe(&sub2.subscription_id));
    assert!(!registry.unsubscribe(&sub2.subscription_id));
    assert_eq!(registry.list().len(), 1);
}

#[test]
fn tasks_extension_lifecycle_cancellation_and_bounded_queue() {
    assert!(matches!(
        McpTaskOrchestrator::new(0),
        Err(McpError::InvalidArgument(_))
    ));

    let mut orch = McpTaskOrchestrator::new(2).expect("orchestrator");

    // Empty tool name fails closed.
    assert!(matches!(
        orch.enqueue_task("   ", json!({})),
        Err(McpError::InvalidArgument(_))
    ));

    let t1 = orch
        .enqueue_task("captions.generate", json!({"language": "hi-en"}))
        .expect("enqueue t1");
    assert_eq!(t1.state, AsyncTaskState::Queued);
    assert_eq!(t1.progress_pct, 0);

    let t2 = orch
        .enqueue_task("export.mp4", json!({"preset": "hdr10"}))
        .expect("enqueue t2");
    assert_eq!(orch.active_count(), 2);

    // Third active task exceeds bounded capacity.
    assert!(matches!(
        orch.enqueue_task("audio.normalize_lufs", json!({"target_lufs": -14.0})),
        Err(McpError::InvalidPayload(_))
    ));

    // Cannot update progress before task enters Running.
    assert!(matches!(
        orch.update_progress(&t1.task_id, 26),
        Err(McpError::InvalidArgument(_))
    ));

    // Lifecycle: Queued -> Running -> progress -> Completed.
    let running = orch.start_task(&t1.task_id).expect("start t1");
    assert_eq!(running.state, AsyncTaskState::Running);

    let mid = orch.update_progress(&t1.task_id, 65).expect("progress 65%");
    assert_eq!(mid.progress_pct, 65);
    assert!(matches!(
        orch.update_progress(&t1.task_id, 101),
        Err(McpError::InvalidArgument(_))
    ));

    let done = orch
        .complete_task(&t1.task_id, json!({"segments": 42}))
        .expect("complete t1");
    assert_eq!(done.state, AsyncTaskState::Completed);
    assert_eq!(done.progress_pct, 100);
    assert_eq!(done.result, Some(json!({"segments": 42})));
    assert_eq!(orch.active_count(), 1);

    // Terminal task cannot be cancelled or restarted.
    assert!(matches!(
        orch.cancel_task(&t1.task_id),
        Err(McpError::InvalidArgument(_))
    ));
    assert!(matches!(
        orch.start_task(&t1.task_id),
        Err(McpError::InvalidArgument(_))
    ));

    // Cancel a queued task (t2).
    let cancelled = orch.cancel_task(&t2.task_id).expect("cancel t2");
    assert_eq!(cancelled.state, AsyncTaskState::Cancelled);
    assert_eq!(orch.active_count(), 0);

    // Freed capacity allows new tasks; verify Running -> Failed transition.
    let t3 = orch
        .enqueue_task("audio.normalize_lufs", json!({"target_lufs": -14.0}))
        .expect("enqueue t3 after capacity freed");
    orch.start_task(&t3.task_id).expect("start t3");
    let failed = orch
        .fail_task(&t3.task_id, "clip audio stream missing")
        .expect("fail t3");
    assert_eq!(failed.state, AsyncTaskState::Failed);
    assert_eq!(failed.error.as_deref(), Some("clip audio stream missing"));
    assert_eq!(orch.get_task(&t3.task_id).map(|t| t.state), Some(AsyncTaskState::Failed));
    assert_eq!(orch.list_tasks().len(), 3);
}

#[test]
fn atomic_multi_tool_batch_commits_all_or_rolls_back_completely_on_mid_batch_error() {
    let initial_state = json!({
        "project": "episode_16",
        "fps": 30,
        "tracks": [
            { "id": "v1", "muted": false, "clips": ["intro"] },
            { "id": "a1", "muted": false, "clips": ["vo_01"] }
        ],
        "captions": { "preset": "default" }
    });

    // 1. Mid-batch failure: step 0 mutates fps & v1, step 1 fails precondition `test`, step 2 never runs.
    let mut rollback_state = initial_state.clone();
    let failing_batch = vec![
        AtomicToolBatchStep {
            tool_name: "timeline.set_fps".to_string(),
            patch: parse_patch(r#"[{ "op": "replace", "path": "/fps", "value": 60 }]"#),
        },
        AtomicToolBatchStep {
            tool_name: "timeline.guard_and_mute".to_string(),
            patch: parse_patch(
                r#"[
                    { "op": "test", "path": "/tracks/0/muted", "value": true },
                    { "op": "replace", "path": "/tracks/1/muted", "value": true }
                ]"#,
            ),
        },
        AtomicToolBatchStep {
            tool_name: "captions.style_apply".to_string(),
            patch: parse_patch(
                r#"[{ "op": "replace", "path": "/captions/preset", "value": "kinetic_pop" }]"#,
            ),
        },
    ];

    let err = execute_atomic_tool_batch(&mut rollback_state, &failing_batch)
        .expect_err("mid-batch error must fail closed");
    assert!(matches!(err, McpError::DryRunPatchFailed(_)));
    // Critical invariant: zero half-mutated state; state is byte-for-byte identical to initial_state.
    assert_eq!(rollback_state, initial_state);
    assert_eq!(rollback_state["fps"], 30);
    assert_eq!(rollback_state["captions"]["preset"], "default");

    // 2. Empty batch or empty patch step fails closed without mutating state.
    assert!(matches!(
        execute_atomic_tool_batch(&mut rollback_state, &[]),
        Err(McpError::InvalidArgument(_))
    ));
    assert_eq!(rollback_state, initial_state);

    // 3. Valid 3-step batch commits atomically.
    let mut committed_state = initial_state.clone();
    let valid_batch = vec![
        AtomicToolBatchStep {
            tool_name: "timeline.set_fps".to_string(),
            patch: parse_patch(r#"[{ "op": "replace", "path": "/fps", "value": 60 }]"#),
        },
        AtomicToolBatchStep {
            tool_name: "timeline.add_clip".to_string(),
            patch: parse_patch(
                r#"[{ "op": "add", "path": "/tracks/0/clips/-", "value": "broll_hdr" }]"#,
            ),
        },
        AtomicToolBatchStep {
            tool_name: "captions.style_apply".to_string(),
            patch: parse_patch(
                r#"[{ "op": "replace", "path": "/captions/preset", "value": "kinetic_pop" }]"#,
            ),
        },
    ];

    let report = execute_atomic_tool_batch(&mut committed_state, &valid_batch)
        .expect("all 3 steps should commit atomically");
    assert_eq!(report.applied_steps, 3);
    assert_eq!(
        report.touched_paths,
        vec![
            "/captions/preset".to_string(),
            "/fps".to_string(),
            "/tracks/0/clips/-".to_string(),
        ]
    );
    assert!(report.state_etag.starts_with("\"state-"));
    assert_eq!(committed_state["fps"], 60);
    assert_eq!(committed_state["tracks"][0]["clips"], json!(["intro", "broll_hdr"]));
    assert_eq!(committed_state["captions"]["preset"], "kinetic_pop");
}
