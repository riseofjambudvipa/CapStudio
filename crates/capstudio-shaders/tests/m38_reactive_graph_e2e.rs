// SPDX-License-Identifier: Apache-2.0

use capstudio_shaders::{
    ReactiveGraphUniforms, ShaderError, apply_reactive_graph_rgba8, validate_reactive_graph_wgsl,
};

#[test]
fn reactive_graph_wgsl_validates_in_naga_and_enforces_0lsb_bypass() {
    validate_reactive_graph_wgsl().expect("naga validate reactive_graph.wgsl");

    let original = vec![40u8, 90, 180, 255, 200, 120, 60, 255, 10, 20, 30, 255, 90, 90, 90, 255];
    let mut bypass_buf = original.clone();
    let bypass_rep = apply_reactive_graph_rgba8(
        &mut bypass_buf,
        2,
        2,
        &ReactiveGraphUniforms::default(),
    )
    .expect("bypass");
    assert!(bypass_rep.wgsl_valid);
    assert!(bypass_rep.bypassed);
    assert_eq!(bypass_rep.modified_pixels, 0);
    assert_eq!(bypass_buf, original);

    let mut active_buf = original.clone();
    let active_rep = apply_reactive_graph_rgba8(
        &mut active_buf,
        2,
        2,
        &ReactiveGraphUniforms {
            pulse_scale: 1.15,
            glow_intensity: 0.75,
            chroma_shift: 0.05,
            hue_rotate_rad: 0.4,
            bypass: false,
        },
    )
    .expect("active");
    assert!(!active_rep.bypassed);
    assert!(active_rep.modified_pixels > 0);
    assert_ne!(active_buf, original);

    // Invalid uniform fails closed.
    let bad = ReactiveGraphUniforms {
        chroma_shift: 0.5,
        ..ReactiveGraphUniforms::default()
    };
    assert!(matches!(
        apply_reactive_graph_rgba8(&mut active_buf, 2, 2, &bad),
        Err(ShaderError::InvalidUniform {
            field: "chroma_shift",
            ..
        })
    ));
}
