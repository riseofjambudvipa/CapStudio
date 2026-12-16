// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for M11.3 stock B-Roll query sanitization, Zero-GPL checks,
//! and 1-tap magnetic timeline placement.

use capstudio_ingest::{
    IngestError, MagneticBrollPlanner, SnapBoundary, SnapBoundaryKind, StockClipMetadata,
    StockProvider, StockQueryRequest, TimelineInterval, is_zero_gpl_license,
};

fn sample_cc0_clip(id: &str, duration_ms: u64) -> StockClipMetadata {
    StockClipMetadata {
        clip_id: id.to_string(),
        provider: StockProvider::OfflineCc0,
        title: format!("Offline CC0 Clip {id}"),
        license: "CC0-1.0".to_string(),
        duration_ms,
        width: 1920,
        height: 1080,
        source_url: None,
        tags: vec!["city".to_string(), "timelapse".to_string()],
    }
}

#[test]
fn sanitizes_queries_and_generates_provider_https_urls() {
    let pexels = StockQueryRequest::new(StockProvider::Pexels, "  neon   city   lights ", 12, 1000, 8000)
        .validate_and_sanitize()
        .expect("pexels query");
    assert_eq!(pexels.sanitized_query, "neon city lights");
    assert_eq!(
        pexels.resolved_https_url.as_deref(),
        Some("https://api.pexels.com/videos/search?query=neon%20city%20lights&per_page=12")
    );

    let pixabay = StockQueryRequest::new(StockProvider::Pixabay, "coffee pour", 5, 500, 5000)
        .validate_and_sanitize()
        .expect("pixabay query");
    assert_eq!(
        pixabay.resolved_https_url.as_deref(),
        Some("https://pixabay.com/api/videos/?q=coffee%20pour&per_page=5")
    );

    let offline = StockQueryRequest::new(StockProvider::OfflineCc0, "studio desk", 10, 1000, 6000)
        .validate_and_sanitize()
        .expect("offline query");
    assert!(offline.resolved_https_url.is_none());
}

#[test]
fn rejects_ssrf_http_non_allowlisted_hosts_and_bad_queries() {
    for bad_url in [
        "http://api.pexels.com/videos/search?query=cat",
        "https://127.0.0.1/videos",
        "https://localhost/videos",
        "https://169.254.169.254/latest/meta-data",
        "https://evil.example.org/videos",
        "file:///etc/passwd",
    ] {
        let req = StockQueryRequest::new(StockProvider::Pexels, "city", 5, 500, 4000)
            .with_endpoint_url(bad_url);
        assert!(
            matches!(req.validate_and_sanitize(), Err(IngestError::UnsafeUrl { .. })),
            "expected UnsafeUrl for {bad_url}"
        );
    }

    let offline_with_url = StockQueryRequest::new(StockProvider::OfflineCc0, "city", 5, 500, 4000)
        .with_endpoint_url("https://api.pexels.com/videos/search?query=city");
    assert!(matches!(
        offline_with_url.validate_and_sanitize(),
        Err(IngestError::UnsafeUrl { .. })
    ));

    for bad_query in ["   ", "cat\nDROP", "../etc/passwd", "<script>alert(1)</script>", "http://x"] {
        let req = StockQueryRequest::new(StockProvider::Pexels, bad_query, 5, 500, 4000);
        assert!(
            matches!(req.validate_and_sanitize(), Err(IngestError::InvalidArgument(_))),
            "expected InvalidArgument for {bad_query:?}"
        );
    }
}

#[test]
fn enforces_zero_gpl_license_policy_on_stock_clips() {
    for allowed in [
        "CC0-1.0",
        "CC0",
        "Pexels-License",
        "Pixabay-Content-License",
        "Apache-2.0",
        "MIT",
    ] {
        assert!(is_zero_gpl_license(allowed), "expected {allowed} to pass");
    }

    for blocked in ["GPL-3.0", "AGPL-3.0", "LGPL-2.1", "CC-BY-SA-4.0", "SSPL-1.0", ""] {
        assert!(!is_zero_gpl_license(blocked), "expected {blocked} to fail");
        let mut clip = sample_cc0_clip("bad_lic", 2000);
        clip.license = blocked.to_string();
        assert!(matches!(clip.validate(), Err(IngestError::InvalidArgument(_))));
    }
}

#[test]
fn magnetic_planner_snaps_to_word_and_beat_boundaries_without_overlap() {
    let boundaries = vec![
        SnapBoundary { timestamp_ms: 1000, kind: SnapBoundaryKind::Word },
        SnapBoundary { timestamp_ms: 1020, kind: SnapBoundaryKind::Beat },
        SnapBoundary { timestamp_ms: 4000, kind: SnapBoundaryKind::Word },
        SnapBoundary { timestamp_ms: 7000, kind: SnapBoundaryKind::Beat },
    ];
    let existing = vec![TimelineInterval::new(3500, 5000).expect("interval")];

    let mut planner = MagneticBrollPlanner::new(15_000, 200, 100)
        .expect("planner")
        .with_boundaries(boundaries)
        .with_occupied(existing);

    // Playhead near 1010 ms snaps to Beat at 1020 ms (tie-break favors Beat over Word at equal distance).
    let clip1 = sample_cc0_clip("c1", 2000);
    let p1 = planner
        .plan_one_tap(&clip1, 1010, None, 1)
        .expect("first placement");
    assert_eq!(p1.start_ms, 1020);
    assert_eq!(p1.end_ms, 3020);
    assert_eq!(p1.snapped_to, Some(SnapBoundaryKind::Beat));

    // Playhead at 3900 ms collides with [3500, 5000); planner shifts past 5000 + 100ms gap.
    let clip2 = sample_cc0_clip("c2", 1800);
    let p2 = planner
        .plan_one_tap(&clip2, 3900, None, 1)
        .expect("second placement");
    assert!(p2.start_ms >= 5100);
    assert_eq!(p2.end_ms - p2.start_ms, 1800);

    // Playhead at 7050 ms snaps to Beat at 7000 ms (after p2 ends at 6900 + 100 gap = 7000).
    let clip3 = sample_cc0_clip("c3", 2000);
    let p3 = planner
        .plan_one_tap(&clip3, 7050, None, 1)
        .expect("third placement");
    assert_eq!(p3.start_ms, 7000);
    assert_eq!(p3.snapped_to, Some(SnapBoundaryKind::Beat));

    // Verify zero overlaps across all committed intervals.
    let occupied = planner.occupied();
    for pair in occupied.windows(2) {
        assert!(pair[0].end_ms + 100 <= pair[1].start_ms);
    }
}

#[test]
fn magnetic_planner_rejects_full_timeline_and_gpl_clips() {
    let mut planner = MagneticBrollPlanner::new(3000, 100, 0)
        .expect("planner")
        .with_occupied(vec![TimelineInterval::new(0, 2500).expect("interval")]);

    let clip = sample_cc0_clip("too_long", 1000);
    assert!(matches!(
        planner.plan_one_tap(&clip, 2500, None, 1),
        Err(IngestError::InvalidArgument(_))
    ));

    let mut gpl_clip = sample_cc0_clip("gpl_clip", 400);
    gpl_clip.license = "GPL-3.0-only".to_string();
    assert!(matches!(
        planner.plan_one_tap(&gpl_clip, 2500, None, 1),
        Err(IngestError::InvalidArgument(_))
    ));
}
