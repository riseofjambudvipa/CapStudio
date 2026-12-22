// SPDX-License-Identifier: Apache-2.0

use capstudio_vfx::{
    estimate_planar_homography_ransac, warp_corner_pin_rgba8, Homography3x3,
    PlanarHomographyConfig, Point2D, PointCorrespondence, VfxError, MAX_RANSAC_ITERATIONS,
};

fn known_projective_homography() -> Homography3x3 {
    Homography3x3 {
        h: [1.12, 0.14, 18.0, -0.09, 0.96, 12.5, 0.0007, -0.0005, 1.0],
    }
}

fn build_correspondences(h: &Homography3x3, pts: &[(f64, f64)]) -> Vec<PointCorrespondence> {
    pts.iter()
        .map(|&(x, y)| {
            let src = Point2D { x, y };
            let dst = h.project(src).expect("valid projection");
            PointCorrespondence { src, dst }
        })
        .collect()
}

fn grid_points() -> Vec<(f64, f64)> {
    vec![
        (10.0, 10.0),
        (120.0, 15.0),
        (240.0, 12.0),
        (360.0, 20.0),
        (15.0, 110.0),
        (135.0, 105.0),
        (255.0, 115.0),
        (355.0, 125.0),
        (20.0, 210.0),
        (140.0, 220.0),
        (260.0, 205.0),
        (350.0, 230.0),
    ]
}

#[test]
fn recovers_exact_known_projective_homography() {
    let truth = known_projective_homography();
    let pts = [(0.0, 0.0), (200.0, 10.0), (220.0, 150.0), (15.0, 170.0)];
    let corrs = build_correspondences(&truth, &pts);

    let report = estimate_planar_homography_ransac(&corrs, &PlanarHomographyConfig::default())
        .expect("exact 4-point homography should succeed");

    assert_eq!(report.total_points, 4);
    assert_eq!(report.inlier_count, 4);
    assert_eq!(report.inlier_indices.len(), 4);
    assert!(report.mean_reprojection_error_px < 1e-6);

    for (est, exp) in report.matrix.h.iter().zip(truth.h.iter()) {
        assert!((est - exp).abs() < 1e-6, "est={est}, exp={exp}");
    }
}

#[test]
fn ransac_rejects_gross_outliers_and_recovers_transform() {
    let truth = known_projective_homography();
    let mut corrs = build_correspondences(&truth, &grid_points());

    // Append 4 gross outliers (indices 12..16).
    let outliers = [
        (30.0, 40.0, 420.0, 380.0),
        (190.0, 60.0, -90.0, 310.0),
        (280.0, 180.0, 60.0, -45.0),
        (90.0, 200.0, 510.0, 15.0),
    ];
    for (sx, sy, dx, dy) in outliers {
        corrs.push(PointCorrespondence {
            src: Point2D { x: sx, y: sy },
            dst: Point2D { x: dx, y: dy },
        });
    }

    let report = estimate_planar_homography_ransac(
        &corrs,
        &PlanarHomographyConfig {
            max_iterations: 256,
            inlier_threshold_px: 1.5,
            seed: 42,
            refine_inliers: true,
        },
    )
    .expect("RANSAC should reject outliers");

    assert_eq!(report.total_points, 16);
    assert_eq!(report.inlier_count, 12);
    assert!(report.mean_reprojection_error_px < 0.5);
    for outlier_idx in 12..16 {
        assert!(!report.inlier_indices.contains(&outlier_idx));
    }

    // Verify transfer accuracy against held-out point.
    let probe = Point2D { x: 185.0, y: 145.0 };
    let expected = truth.project(probe).expect("truth proj");
    let estimated = report.matrix.project(probe).expect("est proj");
    let err = (estimated.x - expected.x).hypot(estimated.y - expected.y);
    assert!(err < 0.5, "probe error too high: {err}");
}

#[test]
fn ransac_is_deterministically_repeatable_for_same_seed() {
    let truth = known_projective_homography();
    let mut corrs = build_correspondences(&truth, &grid_points());
    corrs.push(PointCorrespondence {
        src: Point2D { x: 50.0, y: 50.0 },
        dst: Point2D { x: 400.0, y: 400.0 },
    });
    let cfg = PlanarHomographyConfig {
        max_iterations: 128,
        inlier_threshold_px: 2.0,
        seed: 1337,
        refine_inliers: true,
    };
    let r1 = estimate_planar_homography_ransac(&corrs, &cfg).expect("first run");
    let r2 = estimate_planar_homography_ransac(&corrs, &cfg).expect("second run");
    assert_eq!(r1, r2);
}

#[test]
fn bilinear_corner_pin_warp_interpolates_and_clamps_oob_to_transparent() {
    // 2x2 RGBA8 gradient image.
    let src: Vec<u8> = vec![
        0, 0, 0, 255,       // (0, 0)
        100, 0, 0, 255,     // (1, 0)
        0, 200, 0, 255,     // (0, 1)
        100, 200, 0, 255,   // (1, 1)
    ];

    // Identity warp preserves buffer verbatim.
    let ident_out =
        warp_corner_pin_rgba8(&src, 2, 2, &Homography3x3::identity()).expect("identity warp");
    assert_eq!(ident_out, src);

    // Shift by (+0.5, +0.5): dst (1,1) samples src (0.5, 0.5) => (50, 100, 0, 255);
    // dst (0,0), (1,0), (0,1) map to negative coords => transparent [0,0,0,0].
    let shift = Homography3x3 {
        h: [1.0, 0.0, 0.5, 0.0, 1.0, 0.5, 0.0, 0.0, 1.0],
    };
    let shifted = warp_corner_pin_rgba8(&src, 2, 2, &shift).expect("shift warp");
    assert_eq!(&shifted[0..4], &[0, 0, 0, 0]);
    assert_eq!(&shifted[4..8], &[0, 0, 0, 0]);
    assert_eq!(&shifted[8..12], &[0, 0, 0, 0]);
    assert_eq!(&shifted[12..16], &[50, 100, 0, 255]);
}

#[test]
fn fails_closed_on_degenerate_and_invalid_inputs() {
    let cfg = PlanarHomographyConfig::default();

    // Fewer than 4 correspondences.
    let three = vec![
        PointCorrespondence { src: Point2D { x: 0.0, y: 0.0 }, dst: Point2D { x: 0.0, y: 0.0 } },
        PointCorrespondence { src: Point2D { x: 10.0, y: 0.0 }, dst: Point2D { x: 10.0, y: 0.0 } },
        PointCorrespondence { src: Point2D { x: 0.0, y: 10.0 }, dst: Point2D { x: 0.0, y: 10.0 } },
    ];
    assert!(matches!(
        estimate_planar_homography_ransac(&three, &cfg),
        Err(VfxError::InvalidMotionTrack { .. })
    ));

    // Collinear points.
    let collinear: Vec<PointCorrespondence> = (0..6)
        .map(|i| {
            let v = i as f64 * 10.0;
            PointCorrespondence {
                src: Point2D { x: v, y: v * 2.0 },
                dst: Point2D { x: v + 5.0, y: v * 2.0 + 3.0 },
            }
        })
        .collect();
    assert!(matches!(
        estimate_planar_homography_ransac(&collinear, &cfg),
        Err(VfxError::InvalidTransform { .. })
    ));

    // NaN coordinates.
    let mut with_nan = build_correspondences(
        &known_projective_homography(),
        &[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)],
    );
    with_nan[0].src.x = f64::NAN;
    assert!(matches!(
        estimate_planar_homography_ransac(&with_nan, &cfg),
        Err(VfxError::InvalidMotionTrack { .. })
    ));

    // Singular matrix.
    let singular = Homography3x3 {
        h: [1.0, 2.0, 3.0, 2.0, 4.0, 6.0, 0.0, 0.0, 1.0],
    };
    assert!(matches!(singular.inverse(), Err(VfxError::InvalidTransform { .. })));
    assert!(matches!(
        warp_corner_pin_rgba8(&[0_u8; 16], 2, 2, &singular),
        Err(VfxError::InvalidTransform { .. })
    ));

    // Excessive / zero iterations and bad threshold.
    assert!(matches!(
        PlanarHomographyConfig {
            max_iterations: MAX_RANSAC_ITERATIONS + 1,
            ..cfg
        }
        .validate(),
        Err(VfxError::InvalidConfig { .. })
    ));
    assert!(matches!(
        PlanarHomographyConfig { max_iterations: 0, ..cfg }.validate(),
        Err(VfxError::InvalidConfig { .. })
    ));
    assert!(matches!(
        PlanarHomographyConfig { inlier_threshold_px: 0.0, ..cfg }.validate(),
        Err(VfxError::InvalidConfig { .. })
    ));

    // Invalid RGBA buffer size.
    assert!(matches!(
        warp_corner_pin_rgba8(&[0_u8; 12], 2, 2, &Homography3x3::identity()),
        Err(VfxError::InvalidConfig { .. })
    ));
}
