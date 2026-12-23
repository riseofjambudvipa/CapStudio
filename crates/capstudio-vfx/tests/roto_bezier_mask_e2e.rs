// SPDX-License-Identifier: Apache-2.0

//! End-to-end verification tests for M25.2 Roto Cubic Bézier Spline & Feathered Mask Rasterizer.

use std::f64::consts::{FRAC_PI_2, PI};

use capstudio_vfx::{
    apply_roto_mask_to_rgba8, rasterize_roto_mask, Affine2D, Homography3x3, Point2D,
    RotoCombineMode, RotoFeatherFalloff, RotoFillRule, RotoKeyframe, RotoMaskConfig, RotoSubpath,
    RotoTransform, RotoVertex, TrackPoint2D, TrackedFrameTransform, VfxError, MAX_ROTO_DIM,
};

fn rect_vertices(x0: f64, y0: f64, x1: f64, y1: f64, ccw: bool) -> Vec<RotoVertex> {
    if ccw {
        vec![
            RotoVertex::corner(x0, y0),
            RotoVertex::corner(x0, y1),
            RotoVertex::corner(x1, y1),
            RotoVertex::corner(x1, y0),
        ]
    } else {
        vec![
            RotoVertex::corner(x0, y0),
            RotoVertex::corner(x1, y0),
            RotoVertex::corner(x1, y1),
            RotoVertex::corner(x0, y1),
        ]
    }
}

fn bezier_circle(cx: f64, cy: f64, r: f64) -> Vec<RotoVertex> {
    let k = 0.552_284_749_830_793_6 * r;
    vec![
        RotoVertex::symmetric(Point2D { x: cx, y: cy - r }, Point2D { x: k, y: 0.0 }),
        RotoVertex::symmetric(Point2D { x: cx + r, y: cy }, Point2D { x: 0.0, y: k }),
        RotoVertex::symmetric(Point2D { x: cx, y: cy + r }, Point2D { x: -k, y: 0.0 }),
        RotoVertex::symmetric(Point2D { x: cx - r, y: cy }, Point2D { x: 0.0, y: -k }),
    ]
}

fn base_subpath(id: &str, vertices: Vec<RotoVertex>) -> RotoSubpath {
    RotoSubpath {
        id: id.to_owned(),
        vertices,
        holes: Vec::new(),
        keyframes: Vec::new(),
        transform: RotoTransform::Identity,
        fill_rule: RotoFillRule::NonZero,
        combine_mode: RotoCombineMode::Add,
        inner_feather_px: 0.0,
        outer_feather_px: 0.0,
        feather_falloff: RotoFeatherFalloff::Smoothstep,
        opacity: 1.0,
        inverted: false,
    }
}

fn base_config(width: u32, height: u32, subpaths: Vec<RotoSubpath>) -> RotoMaskConfig {
    RotoMaskConfig {
        width,
        height,
        time_sec: 0.0,
        flatness_tol_px: 0.25,
        max_subdivision_depth: 8,
        invert_output: false,
        subpaths,
    }
}

fn px_at(alpha: &[f32], width: u32, x: u32, y: u32) -> f32 {
    alpha[(y * width + x) as usize]
}

#[test]
fn winding_parity_for_convex_concave_self_intersecting_and_hole_cutouts() {
    // 1. Convex rectangle: exact 100% interior/exterior parity.
    let rect_cfg = base_config(
        64,
        64,
        vec![base_subpath("rect", rect_vertices(10.0, 12.0, 40.0, 52.0, false))],
    );
    let rect_res = rasterize_roto_mask(&rect_cfg).expect("rect rasterize");
    assert_eq!(rect_res.metrics.opaque_pixel_count, 30 * 40);
    assert_eq!(rect_res.metrics.feathered_pixel_count, 0);
    assert_eq!(px_at(&rect_res.alpha, 64, 25, 30), 1.0);
    assert_eq!(px_at(&rect_res.alpha, 64, 9, 30), 0.0);

    // 2. Concave L-shape: notch area must be strictly 0.0, arms strictly 1.0.
    let l_verts = vec![
        RotoVertex::corner(10.0, 10.0),
        RotoVertex::corner(50.0, 10.0),
        RotoVertex::corner(50.0, 25.0),
        RotoVertex::corner(25.0, 25.0),
        RotoVertex::corner(25.0, 50.0),
        RotoVertex::corner(10.0, 50.0),
    ];
    let l_res = rasterize_roto_mask(&base_config(64, 64, vec![base_subpath("l_shape", l_verts)]))
        .expect("concave L rasterize");
    assert_eq!(px_at(&l_res.alpha, 64, 15, 15), 1.0);
    assert_eq!(px_at(&l_res.alpha, 64, 15, 40), 1.0);
    assert_eq!(px_at(&l_res.alpha, 64, 40, 15), 1.0);
    assert_eq!(px_at(&l_res.alpha, 64, 40, 40), 0.0);
    assert_eq!(l_res.metrics.opaque_pixel_count, 40 * 15 + 15 * 25);

    // 3. Self-intersecting 5-point pentagram: NonZero fills center, EvenOdd leaves center empty.
    let (cx, cy, r) = (64.0, 64.0, 48.0);
    let star_order = [0_usize, 2, 4, 1, 3];
    let star_verts: Vec<RotoVertex> = star_order
        .iter()
        .map(|&idx| {
            let theta = -FRAC_PI_2 + (idx as f64) * 2.0 * PI / 5.0;
            RotoVertex::corner(cx + r * theta.cos(), cy + r * theta.sin())
        })
        .collect();

    let mut sp_nz = base_subpath("star_nz", star_verts.clone());
    sp_nz.fill_rule = RotoFillRule::NonZero;
    let star_nz = rasterize_roto_mask(&base_config(128, 128, vec![sp_nz])).expect("star NonZero");

    let mut sp_eo = base_subpath("star_eo", star_verts);
    sp_eo.fill_rule = RotoFillRule::EvenOdd;
    let star_eo = rasterize_roto_mask(&base_config(128, 128, vec![sp_eo])).expect("star EvenOdd");

    assert_eq!(px_at(&star_nz.alpha, 128, 64, 64), 1.0, "NonZero fills pentagram center");
    assert_eq!(px_at(&star_eo.alpha, 128, 64, 64), 0.0, "EvenOdd leaves pentagram center empty");
    assert!(star_nz.metrics.opaque_pixel_count > star_eo.metrics.opaque_pixel_count);

    // 4. Compound hole-cutout shape: opposite winding under NonZero punches exact inner hole.
    let mut donut = base_subpath("donut", rect_vertices(10.0, 10.0, 54.0, 54.0, false));
    donut.holes.push(rect_vertices(22.0, 22.0, 42.0, 42.0, true));
    let donut_res = rasterize_roto_mask(&base_config(64, 64, vec![donut])).expect("donut rasterize");
    assert_eq!(px_at(&donut_res.alpha, 64, 32, 32), 0.0);
    assert_eq!(px_at(&donut_res.alpha, 64, 15, 15), 1.0);
    assert_eq!(donut_res.metrics.opaque_pixel_count, 44 * 44 - 20 * 20);
}

#[test]
fn bezier_circle_accuracy_and_monotonic_inner_outer_feather_ramps() {
    let mut sp = base_subpath("circle", bezier_circle(64.0, 64.0, 30.0));
    let crisp = rasterize_roto_mask(&base_config(128, 128, vec![sp.clone()])).expect("crisp circle");
    let expected_area = PI * 30.0 * 30.0;
    let actual_area = crisp.metrics.opaque_pixel_count as f64;
    let rel_err = (actual_area - expected_area).abs() / expected_area;
    assert!(rel_err < 0.005, "bezier circle area err {rel_err:.5} exceeded 0.5%");

    // Asymmetric inner + outer smoothstep feather ramp: verify strict monotonicity from center outward.
    sp.inner_feather_px = 6.0;
    sp.outer_feather_px = 10.0;
    sp.feather_falloff = RotoFeatherFalloff::Smoothstep;
    let feathered = rasterize_roto_mask(&base_config(128, 128, vec![sp])).expect("feathered circle");
    assert!(feathered.metrics.feathered_pixel_count > 100);
    assert!(feathered.alpha.iter().all(|&a| a.is_finite() && (0.0..=1.0).contains(&a)));

    let mut prev = 1.0_f32;
    for x in 64..128_u32 {
        let a = px_at(&feathered.alpha, 128, x, 64);
        assert!(a <= prev + 1e-6, "feather ramp non-monotonic at x={x}: {a} > {prev}");
        prev = a;
    }
    assert_eq!(px_at(&feathered.alpha, 128, 64, 64), 1.0);
    assert_eq!(px_at(&feathered.alpha, 128, 120, 64), 0.0);
}

#[test]
fn rigid_affine_transform_preserves_mask_area_and_keyframes_interpolate() {
    let base_circle = base_subpath("disk", bezier_circle(100.0, 100.0, 40.0));
    let ref_res = rasterize_roto_mask(&base_config(220, 220, vec![base_circle.clone()]))
        .expect("reference disk");

    // Rotate 37 deg + translate (+14.3, -9.7) via TrackedFrameTransform interop.
    let track = TrackedFrameTransform {
        frame_index: 5,
        position: TrackPoint2D { x: 114.3, y: 90.3 },
        delta_x: 14.3,
        delta_y: -9.7,
        scale: 1.0,
        rotation_rad: 37.0_f32.to_radians(),
        confidence: 0.99,
        occluded: false,
    };
    let aff = Affine2D::from_tracked_transform(&track, Point2D { x: 100.0, y: 100.0 });
    let mut rotated = base_circle;
    rotated.transform = RotoTransform::Affine(aff);
    let rot_res = rasterize_roto_mask(&base_config(220, 220, vec![rotated])).expect("rotated disk");

    let area_a = ref_res.metrics.opaque_pixel_count as f64;
    let area_b = rot_res.metrics.opaque_pixel_count as f64;
    let rel_diff = (area_a - area_b).abs() / area_a;
    assert!(
        rel_diff <= 0.005,
        "rigid transform area drift {:.4}% exceeded 0.5%",
        rel_diff * 100.0
    );

    // Keyframe interpolation: rectangle slides from x=[10,30] at t=0 to x=[50,70] at t=1.
    let mut anim = base_subpath("slide", rect_vertices(10.0, 10.0, 30.0, 30.0, false));
    anim.keyframes = vec![
        RotoKeyframe {
            time_sec: 0.0,
            vertices: rect_vertices(10.0, 10.0, 30.0, 30.0, false),
            transform: RotoTransform::Identity,
        },
        RotoKeyframe {
            time_sec: 1.0,
            vertices: rect_vertices(50.0, 10.0, 70.0, 30.0, false),
            transform: RotoTransform::Identity,
        },
    ];
    let mut cfg = base_config(80, 40, vec![anim]);
    cfg.time_sec = 0.5;
    let mid = rasterize_roto_mask(&cfg).expect("keyframe midpoint");
    assert_eq!(px_at(&mid.alpha, 80, 40, 20), 1.0);
    assert_eq!(px_at(&mid.alpha, 80, 15, 20), 0.0);
    assert_eq!(px_at(&mid.alpha, 80, 60, 20), 0.0);
}

#[test]
fn boolean_combine_modes_inversion_and_rgba8_application() {
    let a = base_subpath("a", rect_vertices(10.0, 10.0, 40.0, 40.0, false));
    let mut b = base_subpath("b", rect_vertices(25.0, 10.0, 55.0, 40.0, false));

    b.combine_mode = RotoCombineMode::Add;
    let union_res = rasterize_roto_mask(&base_config(64, 64, vec![a.clone(), b.clone()])).expect("add");
    assert_eq!(union_res.metrics.opaque_pixel_count, 45 * 30);

    b.combine_mode = RotoCombineMode::Subtract;
    let sub_res = rasterize_roto_mask(&base_config(64, 64, vec![a.clone(), b.clone()])).expect("sub");
    assert_eq!(sub_res.metrics.opaque_pixel_count, 15 * 30);

    b.combine_mode = RotoCombineMode::Intersect;
    let int_res = rasterize_roto_mask(&base_config(64, 64, vec![a, b])).expect("intersect");
    assert_eq!(int_res.metrics.opaque_pixel_count, 15 * 30);

    let mut inv_cfg = base_config(
        64,
        64,
        vec![base_subpath("r", rect_vertices(0.0, 0.0, 16.0, 16.0, false))],
    );
    inv_cfg.invert_output = true;
    let inv_res = rasterize_roto_mask(&inv_cfg).expect("invert");
    assert_eq!(inv_res.metrics.transparent_pixel_count, 256);
    assert_eq!(inv_res.metrics.opaque_pixel_count, 64 * 64 - 256);

    let mut rgba = vec![200_u8; 64 * 64 * 4];
    for px in rgba.as_chunks_mut::<4>().0 {
        px[3] = 255;
    }
    apply_roto_mask_to_rgba8(&mut rgba, &inv_res).expect("apply rgba8");
    assert_eq!(rgba[0], 200);
    assert_eq!(rgba[3], 0);
    assert_eq!(rgba[(32 * 64 + 32) * 4 + 3], 255);
}

#[test]
fn fail_closed_on_invalid_vertices_nan_singular_homography_and_8k_bounds() {
    let one_vert = base_config(32, 32, vec![base_subpath("bad", vec![RotoVertex::corner(1.0, 1.0)])]);
    assert!(matches!(rasterize_roto_mask(&one_vert), Err(VfxError::InvalidConfig { .. })));

    let nan_cfg = base_config(
        32,
        32,
        vec![base_subpath("nan", vec![RotoVertex::corner(f64::NAN, 1.0), RotoVertex::corner(5.0, 5.0)])],
    );
    assert!(matches!(rasterize_roto_mask(&nan_cfg), Err(VfxError::InvalidConfig { .. })));

    let mut sing = base_subpath("sing", rect_vertices(1.0, 1.0, 10.0, 10.0, false));
    sing.transform = RotoTransform::Homography(Homography3x3 {
        h: [1.0, 2.0, 3.0, 2.0, 4.0, 6.0, 0.0, 0.0, 1.0],
    });
    assert!(matches!(
        rasterize_roto_mask(&base_config(32, 32, vec![sing])),
        Err(VfxError::InvalidTransform { .. })
    ));

    let over_dim = base_config(
        MAX_ROTO_DIM + 1,
        16,
        vec![base_subpath("ok", rect_vertices(1.0, 1.0, 10.0, 10.0, false))],
    );
    assert!(matches!(rasterize_roto_mask(&over_dim), Err(VfxError::InvalidConfig { .. })));

    let over_px = base_config(
        MAX_ROTO_DIM,
        MAX_ROTO_DIM,
        vec![base_subpath("ok", rect_vertices(1.0, 1.0, 10.0, 10.0, false))],
    );
    assert!(matches!(rasterize_roto_mask(&over_px), Err(VfxError::InvalidConfig { .. })));
}
