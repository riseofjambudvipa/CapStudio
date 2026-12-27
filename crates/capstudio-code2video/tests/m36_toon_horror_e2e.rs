// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for Milestone 36.2: stepped on-2s quantization, deterministic entity seed
//! hashing, triple-order determinism verification gate, and 4 clean-room 9:16 archetypes.

use capstudio_code2video::{
    ALLOWED_WGSL_EFFECTS, Code2VideoError, ToonHorrorArchetypeKind, ToonHorrorArchetypeRequest,
    compile_toon_horror_archetype, derive_entity_frame_seed, quantize_stepped_time,
    sample_contact_sheet, verify_render_determinism,
};

fn base_request(kind: ToonHorrorArchetypeKind) -> ToonHorrorArchetypeRequest {
    ToonHorrorArchetypeRequest {
        kind,
        title: "Shadow In The Courtyard".to_owned(),
        primary_hex: "#1C1F2A".to_owned(),
        accent_hex: "#E63946".to_owned(),
        caption_hex: "#F1FAEE".to_owned(),
        duration_sec: 12.0,
        fps: 30,
        character_step_fps: 12,
        tension_0_to_1: 0.65,
    }
}

#[test]
fn stepped_quantization_snaps_on_2s_and_clamps_bounds() {
    let q_a = quantize_stepped_time(1.01, 12, 10.0).expect("valid q_a");
    let q_b = quantize_stepped_time(1.07, 12, 10.0).expect("valid q_b");
    let q_next = quantize_stepped_time(1.10, 12, 10.0).expect("valid q_next");
    assert_eq!(q_a.to_bits(), q_b.to_bits());
    assert!(q_next > q_b);

    let smooth_a = quantize_stepped_time(1.01, 30, 10.0).expect("smooth a");
    let smooth_b = quantize_stepped_time(1.05, 30, 10.0).expect("smooth b");
    assert!(smooth_b > smooth_a);

    assert_eq!(quantize_stepped_time(-5.0, 12, 10.0).expect("clamp low"), 0.0);
    let end_clamped = quantize_stepped_time(99.0, 12, 10.0).expect("clamp high");
    assert!(end_clamped < 10.0);
    assert!(end_clamped >= 10.0 - 1.0 / 12.0);

    assert!(matches!(
        quantize_stepped_time(1.0, 0, 10.0),
        Err(Code2VideoError::InvalidTiming { .. })
    ));
    assert!(matches!(
        quantize_stepped_time(1.0, 12, 0.0),
        Err(Code2VideoError::InvalidTiming { .. })
    ));
    assert!(matches!(
        quantize_stepped_time(f64::NAN, 12, 10.0),
        Err(Code2VideoError::InvalidTiming { .. })
    ));
}

#[test]
fn entity_frame_seed_is_stable_and_isolated() {
    let s1 = derive_entity_frame_seed("scene_alpha", "hero", 24);
    let s2 = derive_entity_frame_seed("scene_alpha", "hero", 24);
    assert_eq!(s1, s2);

    let other_entity = derive_entity_frame_seed("scene_alpha", "villain", 24);
    let other_scene = derive_entity_frame_seed("scene_beta", "hero", 24);
    let other_frame = derive_entity_frame_seed("scene_alpha", "hero", 25);
    assert_ne!(s1, other_entity);
    assert_ne!(s1, other_scene);
    assert_ne!(s1, other_frame);
}

#[test]
fn all_four_archetypes_compile_pass_safe_zone_and_triple_order_determinism() {
    let kinds = [
        ToonHorrorArchetypeKind::ToonDialogueTwoShot,
        ToonHorrorArchetypeKind::ClueDetailInsert,
        ToonHorrorArchetypeKind::TechHorrorShadowReveal,
        ToonHorrorArchetypeKind::FolkArtParallaxScroll,
    ];

    for kind in kinds {
        let spec = compile_toon_horror_archetype(&base_request(kind)).expect("compile archetype");
        assert_eq!(spec.kind, kind);
        assert_eq!(spec.program.width, 1080);
        assert_eq!(spec.program.height, 1920);
        assert_eq!(spec.contact_sheet_times_sec.len(), 4);
        assert!(spec.determinism_passed);

        for shader in &spec.active_shaders {
            assert!(
                ALLOWED_WGSL_EFFECTS.contains(&shader.as_str()),
                "unexpected shader: {shader}"
            );
        }

        let frames = sample_contact_sheet(&spec.track, &spec.contact_sheet_times_sec)
            .expect("sample contact sheet");
        assert!(frames.iter().all(|f| f.all_within_safe_zone));

        let gate = verify_render_determinism(&spec.track, &spec.contact_sheet_times_sec)
            .expect("verify determinism");
        assert_eq!(gate.checked_timestamps, 4);
        assert!(gate.sequential_vs_jumped_identical);
        assert!(gate.sequential_vs_fresh_identical);
        assert!(gate.passed);
    }
}

#[test]
fn compiler_rejects_invalid_hex_tension_and_em_dash() {
    let mut bad_em_dash = base_request(ToonHorrorArchetypeKind::ToonDialogueTwoShot);
    bad_em_dash.title = "Night — Revealed".to_owned();
    assert!(matches!(
        compile_toon_horror_archetype(&bad_em_dash),
        Err(Code2VideoError::InvalidElement { .. })
    ));

    let mut bad_hex = base_request(ToonHorrorArchetypeKind::ClueDetailInsert);
    bad_hex.primary_hex = "123456".to_owned();
    assert!(matches!(
        compile_toon_horror_archetype(&bad_hex),
        Err(Code2VideoError::InvalidElement { .. })
    ));

    let mut bad_tension = base_request(ToonHorrorArchetypeKind::TechHorrorShadowReveal);
    bad_tension.tension_0_to_1 = 1.25;
    assert!(matches!(
        compile_toon_horror_archetype(&bad_tension),
        Err(Code2VideoError::InvalidElement { .. })
    ));

    let mut bad_step = base_request(ToonHorrorArchetypeKind::FolkArtParallaxScroll);
    bad_step.character_step_fps = 4;
    assert!(matches!(
        compile_toon_horror_archetype(&bad_step),
        Err(Code2VideoError::InvalidTiming { .. })
    ));
}
