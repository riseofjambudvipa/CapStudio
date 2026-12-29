// SPDX-License-Identifier: Apache-2.0

use capstudio_api::RationalTime;
use capstudio_timeline::compound_clips::{
    ChildCompoundRef, CompoundClipDef, CompoundRegistry,
};
use capstudio_timeline::tempo_map::{TempoCurve, TempoMap, TempoNode, TimeSignature};

fn empty_compound(id: &str) -> CompoundClipDef {
    CompoundClipDef {
        id: id.into(),
        label: id.into(),
        internal_tracks: vec![],
        internal_clips: vec![],
        child_compound_refs: vec![],
    }
}

fn child_ref(ref_id: &str, compound_id: &str) -> ChildCompoundRef {
    ChildCompoundRef {
        id: ref_id.into(),
        compound_id: compound_id.into(),
        track_id: "v1".into(),
        start: RationalTime::ZERO,
        source_in: RationalTime::ZERO,
        duration: RationalTime::new(1, 1).expect("1s"),
    }
}

#[test]
fn tempo_map_rejects_zero_time_signature_without_panic() {
    let valid = TempoMap {
        nodes: vec![TempoNode { time: RationalTime::ZERO, bpm_micro: 120_000_000, curve: TempoCurve::Step }],
        time_signatures: vec![TimeSignature { bar: 1, numerator: 4, denominator: 4 }],
    };
    assert!(valid.ticks_to_musical_pos(960).is_ok());

    let bad = TempoMap {
        nodes: vec![TempoNode { time: RationalTime::ZERO, bpm_micro: 120_000_000, curve: TempoCurve::Step }],
        time_signatures: vec![TimeSignature { bar: 1, numerator: 4, denominator: 0 }],
    };
    assert!(bad.ticks_to_musical_pos(960).is_err());
}

#[test]
fn compound_registry_blocks_memoized_dag_depth_bypass() {
    let mut reg = CompoundRegistry::new();
    reg.register(empty_compound("leaf")).expect("leaf");

    let mut shared = empty_compound("shared");
    shared.child_compound_refs.push(child_ref("r_leaf", "leaf"));
    reg.register(shared).expect("shared");

    let mut prev = "shared".to_string();
    for i in (2..=7).rev() {
        let id = format!("n{i}");
        let mut def = empty_compound(&id);
        def.child_compound_refs.push(child_ref(&format!("r_{prev}"), &prev));
        reg.register(def).expect("def");
        prev = id;
    }

    let mut long_branch = empty_compound("long_top");
    long_branch.child_compound_refs.push(child_ref("r_prev", &prev));
    reg.register(long_branch).expect("long_branch");

    let mut root = empty_compound("root");
    root.child_compound_refs.push(child_ref("r_short", "shared"));
    root.child_compound_refs.push(child_ref("r_long", "long_top"));
    reg.register(root).expect("root");

    assert!(reg.validate_acyclic("root").is_err());
}
