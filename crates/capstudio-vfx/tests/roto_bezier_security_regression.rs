// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_vfx::planar_homography::Point2D;
use capstudio_vfx::roto_bezier_mask::{
    RotoCombineMode, RotoFeatherFalloff, RotoFillRule, RotoMaskConfig, RotoSubpath, RotoTransform,
    RotoVertex, rasterize_roto_mask,
};

fn make_subpath(id: &str, vertices: Vec<RotoVertex>) -> RotoSubpath {
    RotoSubpath {
        id: id.to_owned(),
        vertices,
        holes: Vec::new(),
        keyframes: Vec::new(),
        transform: RotoTransform::default(),
        fill_rule: RotoFillRule::NonZero,
        combine_mode: RotoCombineMode::Add,
        inner_feather_px: 0.0,
        outer_feather_px: 0.0,
        feather_falloff: RotoFeatherFalloff::Smoothstep,
        opacity: 1.0,
        inverted: false,
    }
}

fn make_cfg(width: u32, height: u32, subpaths: Vec<RotoSubpath>) -> RotoMaskConfig {
    RotoMaskConfig {
        width,
        height,
        time_sec: 0.0,
        flatness_tol_px: 0.5,
        max_subdivision_depth: 8,
        invert_output: false,
        subpaths,
    }
}

fn rect_vertices(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<RotoVertex> {
    vec![
        RotoVertex::corner(x0, y0),
        RotoVertex::corner(x1, y0),
        RotoVertex::corner(x1, y1),
        RotoVertex::corner(x0, y1),
    ]
}

#[test]
fn valid_bezier_roto_mask_rasterizes_cleanly() {
    let cfg = make_cfg(32, 32, vec![make_subpath("main", rect_vertices(8.0, 8.0, 24.0, 24.0))]);
    let res = rasterize_roto_mask(&cfg).expect("valid roto mask must succeed");
    assert_eq!(res.alpha.len(), 32 * 32);
    assert!(res.metrics.max_alpha > 0.5);
}

#[test]
fn excessive_coordinate_magnitude_is_rejected_before_subdivision() {
    let huge = 1.0e160;
    let subpath = make_subpath(
        "huge",
        vec![
            RotoVertex::corner(0.0, 0.0),
            RotoVertex::smooth(
                Point2D { x: huge, y: 0.0 },
                Point2D { x: -1.0, y: 0.0 },
                Point2D { x: 1.0, y: 0.0 },
            ),
            RotoVertex::corner(10.0, 10.0),
        ],
    );
    let cfg = make_cfg(32, 32, vec![subpath]);
    let err = rasterize_roto_mask(&cfg).expect_err("huge coordinates must be rejected");
    assert!(err.to_string().contains("coordinate bound"));
}

#[test]
fn segment_budget_dos_is_rejected_cleanly() {
    let mut verts = Vec::with_capacity(128);
    for i in 0..128 {
        let angle = (i as f64) * std::f64::consts::TAU / 128.0;
        let x = 8.0 + 6.0 * angle.cos();
        let y = 8.0 + 6.0 * angle.sin();
        verts.push(RotoVertex::smooth(
            Point2D { x, y },
            Point2D { x: -400.0, y: 400.0 },
            Point2D { x: 400.0, y: -400.0 },
        ));
    }
    let mut cfg = make_cfg(16, 16, vec![make_subpath("dense", verts)]);
    cfg.flatness_tol_px = 0.05;
    cfg.max_subdivision_depth = 10;
    let err = rasterize_roto_mask(&cfg).expect_err("excessive flattened segments must be rejected");
    assert!(err.to_string().contains("segment budget"));
}
