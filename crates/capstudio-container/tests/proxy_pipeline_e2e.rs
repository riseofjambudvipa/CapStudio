// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! End-to-end tests for Milestone 21.5 smart proxy planner and deterministic relink scorer.

use capstudio_container::{
    ContainerError, DEFAULT_MOBILE_RAM_BUDGET_MIB, ProxyPlanRequest, ProxyTier,
    RELINK_SCORE_EXACT_SHA256, RELINK_SCORE_FILENAME_DURATION_BASE, RELINK_SCORE_FILENAME_ONLY,
    RelinkCandidate, RelinkOriginalMedia, RelinkRequest, plan_smart_proxy,
    score_deterministic_relink, validate_safe_relative_path,
};

#[test]
fn plans_landscape_4k_to_540p_even_yuv420p_within_mobile_budget() {
    let req = ProxyPlanRequest {
        source_width: 3840,
        source_height: 2160,
        fps: 30.0,
        target_tier: ProxyTier::Proxy540p,
        mobile_ram_budget_mib: DEFAULT_MOBILE_RAM_BUDGET_MIB,
        codec_label: "av1".to_string(),
    };
    let report = plan_smart_proxy(&req).expect("4K->540p proxy plan must succeed");
    assert_eq!(report.proxy_width, 960);
    assert_eq!(report.proxy_height, 540);
    assert!(!report.is_portrait);
    assert!(report.within_ram_budget);
    assert!(report.estimated_ram_mib < 128.0);
    assert!((report.scale_ratio - 0.25).abs() < 1e-6);
    assert!(report.yuv420p_even_aligned);
}

#[test]
fn plans_portrait_1080x1920_to_540x960() {
    let req = ProxyPlanRequest {
        source_width: 1080,
        source_height: 1920,
        fps: 60.0,
        target_tier: ProxyTier::Proxy540p,
        mobile_ram_budget_mib: DEFAULT_MOBILE_RAM_BUDGET_MIB,
        codec_label: "h264".to_string(),
    };
    let report = plan_smart_proxy(&req).expect("portrait 1080x1920->540x960 must succeed");
    assert_eq!(report.proxy_width, 540);
    assert_eq!(report.proxy_height, 960);
    assert!(report.is_portrait);
    assert!(report.within_ram_budget);
    assert!((report.scale_ratio - 0.5).abs() < 1e-6);
    assert!(report.yuv420p_even_aligned);
}

#[test]
fn rounds_odd_dimensions_up_to_even_yuv420p() {
    let req = ProxyPlanRequest {
        source_width: 1081,
        source_height: 1921,
        fps: 24.0,
        target_tier: ProxyTier::Proxy540p,
        mobile_ram_budget_mib: DEFAULT_MOBILE_RAM_BUDGET_MIB,
        codec_label: "hevc".to_string(),
    };
    let report = plan_smart_proxy(&req).expect("odd source dimensions should round to even");
    assert_eq!(report.proxy_width % 2, 0);
    assert_eq!(report.proxy_height % 2, 0);
    assert!(report.yuv420p_even_aligned);
    assert!(report.is_portrait);

    let small_odd = ProxyPlanRequest {
        source_width: 539,
        source_height: 301,
        fps: 30.0,
        target_tier: ProxyTier::Proxy540p,
        mobile_ram_budget_mib: DEFAULT_MOBILE_RAM_BUDGET_MIB,
        codec_label: "av1".to_string(),
    };
    let small_report = plan_smart_proxy(&small_odd).expect("small odd source must round up");
    assert_eq!(small_report.proxy_width, 540);
    assert_eq!(small_report.proxy_height, 302);
    assert!((small_report.scale_ratio - 1.0).abs() < 1e-6);
    assert!(small_report.yuv420p_even_aligned);
}

#[test]
fn rejects_zero_dims_non_finite_fps_and_ram_budget_overflow() {
    let zero_dim = ProxyPlanRequest {
        source_width: 0,
        source_height: 1080,
        fps: 30.0,
        target_tier: ProxyTier::Proxy540p,
        mobile_ram_budget_mib: DEFAULT_MOBILE_RAM_BUDGET_MIB,
        codec_label: "av1".to_string(),
    };
    assert!(matches!(
        plan_smart_proxy(&zero_dim),
        Err(ContainerError::InvalidArgument(_))
    ));

    let nan_fps = ProxyPlanRequest {
        source_width: 1920,
        source_height: 1080,
        fps: f64::NAN,
        target_tier: ProxyTier::Proxy540p,
        mobile_ram_budget_mib: DEFAULT_MOBILE_RAM_BUDGET_MIB,
        codec_label: "av1".to_string(),
    };
    assert!(matches!(
        plan_smart_proxy(&nan_fps),
        Err(ContainerError::InvalidArgument(_))
    ));

    let inf_fps = ProxyPlanRequest {
        fps: f64::INFINITY,
        ..nan_fps
    };
    assert!(matches!(
        plan_smart_proxy(&inf_fps),
        Err(ContainerError::InvalidArgument(_))
    ));

    // 8K source exceeds default 128 MiB mobile RAM budget.
    let over_budget_8k = ProxyPlanRequest {
        source_width: 7680,
        source_height: 4320,
        fps: 30.0,
        target_tier: ProxyTier::Proxy1080p,
        mobile_ram_budget_mib: DEFAULT_MOBILE_RAM_BUDGET_MIB,
        codec_label: "av1".to_string(),
    };
    assert!(matches!(
        plan_smart_proxy(&over_budget_8k),
        Err(ContainerError::InvalidArgument(_))
    ));

    // Tight custom budget also fails closed.
    let tight_budget = ProxyPlanRequest {
        source_width: 3840,
        source_height: 2160,
        fps: 30.0,
        target_tier: ProxyTier::Proxy540p,
        mobile_ram_budget_mib: 16,
        codec_label: "av1".to_string(),
    };
    assert!(matches!(
        plan_smart_proxy(&tight_budget),
        Err(ContainerError::InvalidArgument(_))
    ));
}

#[test]
fn scores_exact_sha256_filename_duration_and_filename_only_relinks() {
    let request = RelinkRequest {
        originals: vec![
            RelinkOriginalMedia {
                media_id: "clip-sha".to_string(),
                relative_path: "footage/a_roll.mp4".to_string(),
                sha256_hex: "deadbeef0123456789".to_string(),
                duration_ms: 10_000,
                file_size_bytes: 50_000,
            },
            RelinkOriginalMedia {
                media_id: "clip-meta".to_string(),
                relative_path: "footage/B_Roll.MOV".to_string(),
                sha256_hex: "orig_hash_missing".to_string(),
                duration_ms: 20_000,
                file_size_bytes: 120_000,
            },
            RelinkOriginalMedia {
                media_id: "clip-name".to_string(),
                relative_path: "footage/interview.mp4".to_string(),
                sha256_hex: "orig_hash_diff".to_string(),
                duration_ms: 30_000,
                file_size_bytes: 90_000,
            },
            RelinkOriginalMedia {
                media_id: "clip-none".to_string(),
                relative_path: "footage/unmatched.mp4".to_string(),
                sha256_hex: "no_such_hash".to_string(),
                duration_ms: 5_000,
                file_size_bytes: 1_000,
            },
        ],
        candidates: vec![
            RelinkCandidate {
                relative_path: "moved/renamed_clip.mp4".to_string(),
                sha256_hex: "DEADBEEF0123456789".to_string(),
                duration_ms: 10_000,
                file_size_bytes: 50_000,
            },
            RelinkCandidate {
                relative_path: "archive/b_roll.mov".to_string(),
                sha256_hex: "reencoded_hash".to_string(),
                duration_ms: 20_100,
                file_size_bytes: 120_000,
            },
            RelinkCandidate {
                relative_path: "backup/INTERVIEW.MP4".to_string(),
                sha256_hex: "other_hash".to_string(),
                duration_ms: 45_000,
                file_size_bytes: 99_999,
            },
        ],
        duration_tolerance_ms: 500,
    };

    let report = score_deterministic_relink(&request).expect("relink scoring must succeed");
    assert_eq!(report.matched_count, 3);
    assert_eq!(report.unmatched_count, 1);

    let sha = &report.results[0];
    assert!(sha.matched);
    assert_eq!(sha.matched_path.as_deref(), Some("moved/renamed_clip.mp4"));
    assert!((sha.confidence_score - RELINK_SCORE_EXACT_SHA256).abs() < 1e-6);
    assert_eq!(sha.match_reason, "exact_sha256");

    let meta = &report.results[1];
    assert!(meta.matched);
    assert_eq!(meta.matched_path.as_deref(), Some("archive/b_roll.mov"));
    assert!(meta.confidence_score >= RELINK_SCORE_FILENAME_DURATION_BASE);
    assert!(meta.confidence_score < 1.0);
    assert_eq!(meta.match_reason, "filename_and_duration");

    let name_only = &report.results[2];
    assert!(name_only.matched);
    assert_eq!(name_only.matched_path.as_deref(), Some("backup/INTERVIEW.MP4"));
    assert!((name_only.confidence_score - RELINK_SCORE_FILENAME_ONLY).abs() < 1e-6);
    assert_eq!(name_only.match_reason, "filename_only");

    let none = &report.results[3];
    assert!(!none.matched);
    assert_eq!(none.matched_path, None);
    assert_eq!(none.match_reason, "no_match");
}

#[test]
fn rejects_path_traversal_nul_and_absolute_paths_fail_closed() {
    for bad_path in [
        "../secret.mp4",
        "clips/../../etc/passwd",
        "a\0b.mp4",
        "/abs/path.mp4",
        "\\unc\\share\\file.mp4",
        "C:\\media\\demo\\clip.mp4",
        "D:/media/clip.mp4",
        "",
    ] {
        assert!(
            matches!(
                validate_safe_relative_path(bad_path),
                Err(ContainerError::InvalidArgument(_))
            ),
            "expected InvalidArgument for unsafe path {bad_path:?}"
        );
    }

    let req = RelinkRequest {
        originals: vec![RelinkOriginalMedia {
            media_id: "clip-1".to_string(),
            relative_path: "../secret".to_string(),
            sha256_hex: "abc".to_string(),
            duration_ms: 1000,
            file_size_bytes: 100,
        }],
        candidates: vec![],
        duration_tolerance_ms: 500,
    };
    assert!(matches!(
        score_deterministic_relink(&req),
        Err(ContainerError::InvalidArgument(_))
    ));
}

#[test]
fn proxy_tier_serializes_as_snake_case() {
    let json = serde_json::to_string(&ProxyTier::Proxy540p).expect("serialize ProxyTier");
    assert_eq!(json, "\"proxy540p\"");
}
