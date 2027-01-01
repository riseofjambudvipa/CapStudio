// SPDX-License-Identifier: Apache-2.0

use capstudio_api::{Clip, RationalTime};
use capstudio_timeline::compound_clips::{
    ChildCompoundRef, CompoundClipDef, CompoundRegistry, MAX_FLATTENED_INSTANCES,
};

fn sec(s: i64) -> RationalTime {
    RationalTime::new(s * 60, 60).expect("valid time")
}

#[test]
fn compound_flatten_succeeds_on_small_tree_and_caps_diamond_dag() {
    // Positive: normal 1-level compound clip flattens cleanly.
    let mut ok_reg = CompoundRegistry::new();
    ok_reg
        .register(CompoundClipDef {
            id: "leaf".to_owned(),
            label: "Leaf".to_owned(),
            internal_tracks: vec![],
            internal_clips: vec![Clip {
                id: "c1".to_owned(),
                track_id: "v1".to_owned(),
                asset_ref: "media://clip1.mp4".to_owned(),
                start: sec(0),
                source_in: sec(0),
                duration: sec(5),
            }],
            child_compound_refs: vec![],
        })
        .expect("register leaf");
    let flat = ok_reg
        .flatten_compound_instance("leaf", sec(0), sec(0), sec(5))
        .expect("leaf flatten should succeed");
    assert_eq!(flat.len(), 1);

    // Negative: diamond DAG with 6 levels x 6 fanout = 46,656 > MAX_FLATTENED_INSTANCES fails closed.
    let mut dag = CompoundRegistry::new();
    dag.register(CompoundClipDef {
        id: "lvl0".to_owned(),
        label: "L0".to_owned(),
        internal_tracks: vec![],
        internal_clips: vec![Clip {
            id: "base".to_owned(),
            track_id: "v1".to_owned(),
            asset_ref: "media://base.mp4".to_owned(),
            start: sec(0),
            source_in: sec(0),
            duration: sec(2),
        }],
        child_compound_refs: vec![],
    })
    .expect("register lvl0");
    for lvl in 1..=6 {
        let child_id = format!("lvl{}", lvl - 1);
        let refs = (0..6)
            .map(|k| ChildCompoundRef {
                id: format!("r{lvl}_{k}"),
                compound_id: child_id.clone(),
                track_id: "v1".to_owned(),
                start: sec(0),
                source_in: sec(0),
                duration: sec(2),
            })
            .collect();
        dag.register(CompoundClipDef {
            id: format!("lvl{lvl}"),
            label: format!("L{lvl}"),
            internal_tracks: vec![],
            internal_clips: vec![],
            child_compound_refs: refs,
        })
        .expect("register level");
    }
    let err = dag
        .flatten_compound_instance("lvl6", sec(0), sec(0), sec(2))
        .expect_err("exponential diamond DAG must fail closed");
    assert!(err.to_string().contains(&MAX_FLATTENED_INSTANCES.to_string()));
}
