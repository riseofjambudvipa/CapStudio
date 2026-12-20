// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for Milestone 19.2: Exposure & Focus Assist Overlays and Smart Render Cache
//! Invalidation Planner.

use capstudio_render::{
    AssistOverlayMode, CacheSegmentSpec, FocusPeakingConfig, RenderError, ZebraConfig,
    plan_smart_render_cache, render_assist_overlay_rgba8,
};

fn solid_rgba8(width: u32, height: u32, px: [u8; 4]) -> Vec<u8> {
    let count = (width as usize) * (height as usize);
    let mut buf = Vec::with_capacity(count * 4);
    for _ in 0..count {
        buf.extend_from_slice(&px);
    }
    buf
}

fn checkerboard_rgba8(width: u32, height: u32, tile: u32) -> Vec<u8> {
    let mut buf = Vec::with_capacity((width as usize) * (height as usize) * 4);
    for y in 0..height {
        for x in 0..width {
            let is_light = ((x / tile) + (y / tile)).is_multiple_of(2);
            if is_light {
                buf.extend_from_slice(&[255, 255, 255, 255]);
            } else {
                buf.extend_from_slice(&[0, 0, 0, 255]);
            }
        }
    }
    buf
}

fn seg(id: &str, start: u64, end: u64, fp: &str, bytes: u64, priority: u32) -> CacheSegmentSpec {
    CacheSegmentSpec {
        segment_id: id.to_string(),
        start_frame: start,
        end_frame: end,
        content_fingerprint: fp.to_string(),
        estimated_bytes: bytes,
        priority,
    }
}

#[test]
fn white_frame_reports_full_highlight_clipping_and_applies_false_color_and_zebra() {
    let w = 8;
    let h = 8;
    let white = solid_rgba8(w, h, [255, 255, 255, 255]);
    let zebra = ZebraConfig::default();
    let peaking = FocusPeakingConfig::default();

    let (fc_out, fc_stats) =
        render_assist_overlay_rgba8(w, h, &white, AssistOverlayMode::FalseColor, &zebra, &peaking)
            .expect("false color white frame");
    assert!((fc_stats.clipped_high_pct - 100.0).abs() < 1e-4);
    assert!(fc_stats.crushed_low_pct.abs() < 1e-4);
    assert!(fc_stats.focus_edge_pct.abs() < 1e-4);
    assert!((fc_stats.mean_ire - 100.0).abs() < 1e-3);
    assert_eq!(&fc_out[0..4], &[240, 20, 20, 255]);

    let (z_out, z_stats) =
        render_assist_overlay_rgba8(w, h, &white, AssistOverlayMode::Zebra, &zebra, &peaking)
            .expect("zebra white frame");
    assert!((z_stats.clipped_high_pct - 100.0).abs() < 1e-4);
    assert_ne!(z_out, white, "zebra overlay must draw warning stripes over clipped white");
}

#[test]
fn black_frame_reports_full_shadow_crush_and_applies_low_zebra_and_false_color() {
    let w = 8;
    let h = 8;
    let black = solid_rgba8(w, h, [0, 0, 0, 255]);
    let zebra = ZebraConfig::default();
    let peaking = FocusPeakingConfig::default();

    let (fc_out, fc_stats) =
        render_assist_overlay_rgba8(w, h, &black, AssistOverlayMode::FalseColor, &zebra, &peaking)
            .expect("false color black frame");
    assert!(fc_stats.clipped_high_pct.abs() < 1e-4);
    assert!((fc_stats.crushed_low_pct - 100.0).abs() < 1e-4);
    assert!(fc_stats.mean_ire.abs() < 1e-4);
    assert_eq!(&fc_out[0..4], &[112, 0, 180, 255]);

    let (z_out, _) =
        render_assist_overlay_rgba8(w, h, &black, AssistOverlayMode::Zebra, &zebra, &peaking)
            .expect("zebra black frame");
    assert_ne!(z_out, black, "zebra overlay must draw low-end stripes over crushed black");
}

#[test]
fn focus_peaking_detects_checkerboard_edges_and_ignores_flat_gray() {
    let w = 16;
    let h = 16;
    let zebra = ZebraConfig::default();
    let peaking = FocusPeakingConfig {
        sobel_threshold: 0.3,
        highlight_rgba: [0, 255, 128, 255],
        blend_alpha: 1.0,
    };

    let gray = solid_rgba8(w, h, [128, 128, 128, 255]);
    let (gray_out, gray_stats) = render_assist_overlay_rgba8(
        w,
        h,
        &gray,
        AssistOverlayMode::FocusPeaking,
        &zebra,
        &peaking,
    )
    .expect("focus peaking flat gray");
    assert!(gray_stats.focus_edge_pct.abs() < 1e-4);
    assert_eq!(gray_out, gray, "flat gray has no edges to highlight");

    let checker = checkerboard_rgba8(w, h, 2);
    let (checker_out, checker_stats) = render_assist_overlay_rgba8(
        w,
        h,
        &checker,
        AssistOverlayMode::FocusPeaking,
        &zebra,
        &peaking,
    )
    .expect("focus peaking checkerboard");
    assert!(
        checker_stats.focus_edge_pct > 50.0,
        "expected high edge percentage on checkerboard, got {}",
        checker_stats.focus_edge_pct
    );
    assert_ne!(checker_out, checker);
}

#[test]
fn assist_overlay_rejects_invalid_inputs_fail_closed() {
    let valid_buf = solid_rgba8(4, 4, [100, 100, 100, 255]);
    let zebra = ZebraConfig::default();
    let peaking = FocusPeakingConfig::default();

    // Zero dimensions
    assert!(matches!(
        render_assist_overlay_rgba8(0, 4, &[], AssistOverlayMode::Zebra, &zebra, &peaking),
        Err(RenderError::InvalidDimensions { .. })
    ));

    // Buffer length mismatch
    assert!(matches!(
        render_assist_overlay_rgba8(4, 4, &valid_buf[..12], AssistOverlayMode::Zebra, &zebra, &peaking),
        Err(RenderError::InvalidArgument(_))
    ));

    // high_threshold_ire <= low_threshold_ire
    let bad_order = ZebraConfig {
        high_threshold_ire: 50.0,
        low_threshold_ire: 50.0,
        ..zebra
    };
    assert!(matches!(
        render_assist_overlay_rgba8(4, 4, &valid_buf, AssistOverlayMode::Zebra, &bad_order, &peaking),
        Err(RenderError::InvalidArgument(_))
    ));

    // stripe_period_px == 0
    let zero_period = ZebraConfig {
        stripe_period_px: 0,
        ..zebra
    };
    assert!(matches!(
        render_assist_overlay_rgba8(4, 4, &valid_buf, AssistOverlayMode::Zebra, &zero_period, &peaking),
        Err(RenderError::InvalidArgument(_))
    ));

    // Non-finite thresholds
    let nan_zebra = ZebraConfig {
        high_threshold_ire: f32::NAN,
        ..zebra
    };
    assert!(matches!(
        render_assist_overlay_rgba8(4, 4, &valid_buf, AssistOverlayMode::Zebra, &nan_zebra, &peaking),
        Err(RenderError::InvalidArgument(_))
    ));

    let inf_peaking = FocusPeakingConfig {
        sobel_threshold: f32::INFINITY,
        ..peaking
    };
    assert!(matches!(
        render_assist_overlay_rgba8(
            4,
            4,
            &valid_buf,
            AssistOverlayMode::FocusPeaking,
            &zebra,
            &inf_peaking
        ),
        Err(RenderError::InvalidArgument(_))
    ));

    let bad_alpha = FocusPeakingConfig {
        blend_alpha: 1.5,
        ..peaking
    };
    assert!(matches!(
        render_assist_overlay_rgba8(
            4,
            4,
            &valid_buf,
            AssistOverlayMode::FocusPeaking,
            &zebra,
            &bad_alpha
        ),
        Err(RenderError::InvalidArgument(_))
    ));
}

#[test]
fn smart_cache_planner_handles_full_hit_partial_dirty_and_budget_eviction() {
    let existing = vec![
        seg("s1", 0, 30, "fp-a", 100, 10),
        seg("s2", 30, 60, "fp-b", 200, 5),
        seg("s3", 60, 90, "fp-c", 300, 1),
    ];

    // 100% cache hit
    let full_hit = plan_smart_render_cache(&existing, &existing, 1_000).expect("full hit plan");
    assert_eq!(full_hit.cache_hits, vec!["s1", "s2", "s3"]);
    assert!(full_hit.dirty_segments.is_empty());
    assert!(full_hit.evicted_segments.is_empty());
    assert_eq!(full_hit.projected_bytes, 600);
    assert!((full_hit.hit_ratio - 1.0).abs() < 1e-5);

    // Partial dirty invalidation + removed segment eviction
    let desired_partial = vec![
        seg("s1", 0, 30, "fp-a", 100, 10),
        seg("s2", 30, 60, "fp-b-v2", 200, 5),
        seg("s4", 90, 120, "fp-d", 150, 8),
    ];
    let partial =
        plan_smart_render_cache(&existing, &desired_partial, 1_000).expect("partial plan");
    assert_eq!(partial.cache_hits, vec!["s1"]);
    assert_eq!(partial.dirty_segments, vec!["s2", "s4"]);
    assert_eq!(partial.evicted_segments, vec!["s3"]);
    assert_eq!(partial.projected_bytes, 450);
    assert!((partial.hit_ratio - (1.0 / 3.0)).abs() < 1e-5);

    // Budget eviction removes lowest priority segments deterministically
    let tight = plan_smart_render_cache(&existing, &existing, 350).expect("tight budget plan");
    assert_eq!(tight.evicted_segments, vec!["s3"]);
    assert_eq!(tight.cache_hits, vec!["s1", "s2"]);
    assert_eq!(tight.projected_bytes, 300);
    assert!((tight.hit_ratio - (2.0 / 3.0)).abs() < 1e-5);
}

#[test]
fn smart_cache_planner_rejects_duplicate_and_invalid_segments() {
    let dup = vec![
        seg("s1", 0, 10, "fp-1", 100, 1),
        seg("s1", 10, 20, "fp-2", 100, 2),
    ];
    assert!(matches!(
        plan_smart_render_cache(&[], &dup, 1_000),
        Err(RenderError::InvalidArgument(_))
    ));

    let bad_range = vec![seg("s1", 10, 10, "fp-1", 100, 1)];
    assert!(matches!(
        plan_smart_render_cache(&bad_range, &[], 1_000),
        Err(RenderError::InvalidArgument(_))
    ));

    let empty_fp = vec![seg("s1", 0, 10, "   ", 100, 1)];
    assert!(matches!(
        plan_smart_render_cache(&[], &empty_fp, 1_000),
        Err(RenderError::InvalidArgument(_))
    ));

    let empty_id = vec![seg("", 0, 10, "fp-1", 100, 1)];
    assert!(matches!(
        plan_smart_render_cache(&[], &empty_id, 1_000),
        Err(RenderError::InvalidArgument(_))
    ));
}
