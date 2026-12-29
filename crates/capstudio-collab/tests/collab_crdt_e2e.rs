// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Offline-First CRDT Collaborative Timeline Core
// Module:      crates/capstudio-collab/tests/collab_crdt_e2e.rs
// Purpose:     End-to-end CRDT convergence tests (500 concurrent randomized
//              offline edits), nested compound clip/keyframe merges, snapshot
//              roundtrips, and corrupt binary payload rejection.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

use capstudio_collab::{CollabError, CollabTimelineDoc};

/// Deterministic xorshift64 PRNG so randomized CRDT fuzz tests are reproducible
/// without pulling in external RNG crates.
struct DeterministicRng(u64);

impl DeterministicRng {
    const fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn gen_range(&mut self, upper: usize) -> usize {
        (self.next_u64() as usize) % upper
    }
}

fn apply_randomized_edits(
    doc: &CollabTimelineDoc,
    rng: &mut DeterministicRng,
    peer_tag: &str,
    track_ids: &[String],
    known_clips: &mut Vec<String>,
    edit_count: usize,
) {
    let properties = ["opacity", "scale_x", "pos_y", "volume"];
    let colors = ["#FF5500", "#00AAFF", "#22CC66", "#FFCC00"];

    for step in 0..edit_count {
        let action = rng.gen_range(8);
        match action {
            // Insert standard clip on a random track.
            0 | 1 => {
                let track = &track_ids[rng.gen_range(track_ids.len())];
                let start_us = (rng.gen_range(120) as i64) * 100_000;
                let source_in_us = (rng.gen_range(20) as i64) * 50_000;
                let duration_us = ((rng.gen_range(40) + 1) as i64) * 100_000;
                let clip_id = doc
                    .insert_clip(
                        track,
                        &format!("{peer_tag}_clip_{step}"),
                        &format!("asset_{}", rng.gen_range(16)),
                        start_us,
                        source_in_us,
                        duration_us,
                    )
                    .expect("insert_clip must succeed in CRDT stress test");
                known_clips.push(clip_id);
            }
            // Insert compound clip on a random track.
            2 => {
                let track = &track_ids[rng.gen_range(track_ids.len())];
                let start_us = (rng.gen_range(60) as i64) * 100_000;
                let duration_us = ((rng.gen_range(30) + 5) as i64) * 100_000;
                let compound_id = doc
                    .insert_compound_clip(
                        track,
                        &format!("{peer_tag}_compound_{step}"),
                        start_us,
                        duration_us,
                    )
                    .expect("insert_compound_clip must succeed in CRDT stress test");
                known_clips.push(compound_id);
            }
            // Trim an existing clip.
            3 => {
                if !known_clips.is_empty() {
                    let clip_id = &known_clips[rng.gen_range(known_clips.len())];
                    let start_us = (rng.gen_range(100) as i64) * 100_000;
                    let source_in_us = (rng.gen_range(10) as i64) * 25_000;
                    let duration_us = ((rng.gen_range(25) + 1) as i64) * 100_000;
                    let _ = doc.trim_clip(clip_id, start_us, source_in_us, duration_us);
                }
            }
            // Move an existing clip across tracks.
            4 => {
                if !known_clips.is_empty() {
                    let clip_id = &known_clips[rng.gen_range(known_clips.len())];
                    let target_track = &track_ids[rng.gen_range(track_ids.len())];
                    let new_start = Some((rng.gen_range(150) as i64) * 50_000);
                    let _ = doc.move_clip(clip_id, target_track, new_start);
                }
            }
            // Delete an existing clip (keep at least 2 clips so timeline stays rich).
            5 => {
                if known_clips.len() > 2 {
                    let idx = rng.gen_range(known_clips.len());
                    let clip_id = known_clips.swap_remove(idx);
                    let _ = doc.delete_clip(&clip_id);
                }
            }
            // Add a timeline marker.
            6 => {
                let time_us = (rng.gen_range(500) as i64) * 100_000;
                let color = colors[rng.gen_range(colors.len())];
                let _ = doc.add_marker(
                    time_us,
                    &format!("{peer_tag}_marker_{step}"),
                    color,
                    "review note",
                );
            }
            // Reorder a track or set a keyframe on an existing clip.
            _ => {
                if step % 2 == 0 {
                    let track_id = &track_ids[rng.gen_range(track_ids.len())];
                    let target_idx = rng.gen_range(track_ids.len());
                    let _ = doc.reorder_track(track_id, target_idx);
                } else if !known_clips.is_empty() {
                    let clip_id = &known_clips[rng.gen_range(known_clips.len())];
                    let prop = properties[rng.gen_range(properties.len())];
                    let time_us = (rng.gen_range(20) as i64) * 100_000;
                    let value = (rng.gen_range(100) as f64) / 100.0;
                    let _ = doc.set_keyframe(clip_id, prop, time_us, value, "ease_in_out");
                }
            }
        }
    }
}

#[test]
fn two_offline_peers_500_concurrent_randomized_edits_converge_byte_identically() {
    // Seed shared baseline document on Peer A (peer_id = 1).
    let peer_a = CollabTimelineDoc::with_peer_id(1).expect("create peer A");
    let t_v1 = peer_a.add_track("V1 Main", "video").expect("add V1");
    let t_v2 = peer_a.add_track("V2 Overlay", "video").expect("add V2");
    let t_a1 = peer_a.add_track("A1 Dialogue", "audio").expect("add A1");
    let t_a2 = peer_a.add_track("A2 Music", "audio").expect("add A2");
    let shared_tracks = vec![t_v1.clone(), t_v2.clone(), t_a1.clone(), t_a2.clone()];

    let mut shared_clips = Vec::new();
    for i in 0..6 {
        let track = &shared_tracks[i % shared_tracks.len()];
        let clip_id = peer_a
            .insert_clip(
                track,
                &format!("seed_clip_{i}"),
                &format!("seed_asset_{i}"),
                (i as i64) * 1_000_000,
                0,
                2_000_000,
            )
            .expect("insert seed clip");
        shared_clips.push(clip_id);
    }

    // Sync initial baseline snapshot to Peer B (peer_id = 2).
    let init_snapshot = peer_a.export_snapshot();
    let peer_b = CollabTimelineDoc::with_peer_id(2).expect("create peer B");
    peer_b
        .import_bytes(&init_snapshot)
        .expect("import baseline snapshot into peer B");

    let base_vv = peer_a.version_vector();
    assert_eq!(base_vv, peer_b.version_vector());

    // Both peers go completely offline and perform 500 concurrent randomized edits
    // (250 on Peer A + 250 on Peer B).
    let mut rng_a = DeterministicRng::new(0xC011_AB01_DEAD_BEEF);
    let mut rng_b = DeterministicRng::new(0xC011_AB02_CAFE_BABE);
    let mut clips_a = shared_clips.clone();
    let mut clips_b = shared_clips;

    apply_randomized_edits(&peer_a, &mut rng_a, "peerA", &shared_tracks, &mut clips_a, 250);
    apply_randomized_edits(&peer_b, &mut rng_b, "peerB", &shared_tracks, &mut clips_b, 250);

    // Export incremental deltas since divergence and exchange them.
    let delta_a = peer_a.export_delta_since(&base_vv);
    let delta_b = peer_b.export_delta_since(&base_vv);
    assert!(!delta_a.is_empty(), "peer A delta must be non-empty");
    assert!(!delta_b.is_empty(), "peer B delta must be non-empty");

    peer_a
        .import_bytes(&delta_b)
        .expect("peer A imports peer B delta");
    peer_b
        .import_bytes(&delta_a)
        .expect("peer B imports peer A delta");

    // Verify full version-vector and byte-identical materialized CollabSnapshot convergence.
    assert_eq!(peer_a.version_vector(), peer_b.version_vector());

    let state_a = peer_a.materialized_state();
    let state_b = peer_b.materialized_state();
    assert_eq!(state_a, state_b, "materialized snapshots must be equal");

    let json_a = serde_json::to_vec(&state_a).expect("serialize state A");
    let json_b = serde_json::to_vec(&state_b).expect("serialize state B");
    assert_eq!(
        json_a, json_b,
        "materialized CollabSnapshot JSON must be byte-identical across peers"
    );

    assert_eq!(state_a.tracks.len(), 4);
    let total_clips: usize = state_a.tracks.iter().map(|t| t.clips.len()).sum();
    assert!(total_clips > 0, "converged timeline should contain clips");
    assert!(!state_a.markers.is_empty(), "converged timeline should contain markers");
}

#[test]
fn nested_compound_clips_keyframes_and_track_reorders_merge_conflict_free() {
    let peer_a = CollabTimelineDoc::with_peer_id(10).expect("peer A");
    let t1 = peer_a.add_track("V1", "video").expect("add V1");
    let t2 = peer_a.add_track("V2", "video").expect("add V2");
    let compound = peer_a
        .insert_compound_clip(&t1, "Intro Sequence", 0, 5_000_000)
        .expect("insert compound");
    let inner_clip = peer_a
        .insert_clip(&compound, "Title Card", "title.mov", 0, 0, 2_500_000)
        .expect("insert nested clip");

    let base_snap = peer_a.export_snapshot();
    let peer_b = CollabTimelineDoc::with_peer_id(20).expect("peer B");
    peer_b.import_bytes(&base_snap).expect("sync base");
    let base_vv = peer_a.version_vector();

    // Peer A nests another clip inside compound, adds opacity keyframe, and reorders tracks.
    let _nested_sub = peer_a
        .insert_compound_clip(&compound, "Nested Lower-Third", 500_000, 1_500_000)
        .expect("insert nested compound");
    peer_a
        .set_keyframe(&inner_clip, "opacity", 0, 0.0, "linear")
        .expect("set opacity kf");
    peer_a.reorder_track(&t2, 0).expect("move V2 to index 0");

    // Peer B concurrently moves the compound clip to V2 and adds a scale keyframe to inner_clip.
    peer_b
        .move_clip(&compound, &t2, Some(1_000_000))
        .expect("move compound to V2");
    peer_b
        .set_keyframe(&inner_clip, "scale_x", 1_000_000, 1.25, "ease_out")
        .expect("set scale kf");

    let delta_a = peer_a.export_delta_since(&base_vv);
    let delta_b = peer_b.export_delta_since(&base_vv);
    peer_a.import_bytes(&delta_b).expect("A imports B");
    peer_b.import_bytes(&delta_a).expect("B imports A");

    let state_a = peer_a.materialized_state();
    let state_b = peer_b.materialized_state();
    assert_eq!(state_a, state_b);

    // Compound clip is now on V2, still contains both children, and inner_clip has both keyframes.
    let v2 = state_a
        .tracks
        .iter()
        .find(|t| t.id == t2)
        .expect("V2 track exists");
    let moved_compound = v2
        .clips
        .iter()
        .find(|c| c.id == compound)
        .expect("compound moved to V2");
    assert!(moved_compound.is_compound);
    assert_eq!(moved_compound.start_us, 1_000_000);
    assert_eq!(moved_compound.children.len(), 2);

    let title = moved_compound
        .children
        .iter()
        .find(|c| c.id == inner_clip)
        .expect("inner clip preserved");
    assert_eq!(title.keyframes.len(), 2);
}

#[test]
fn snapshot_export_import_roundtrip_is_byte_identical() {
    let original = CollabTimelineDoc::with_peer_id(42).expect("original doc");
    let track_id = original.add_track("Main Video", "video").expect("add track");
    original
        .set_track_flags(&track_id, false, true)
        .expect("lock track");
    let clip_id = original
        .insert_clip(&track_id, "Scene 01", "clip_01.mp4", 1_000_000, 250_000, 4_000_000)
        .expect("insert clip");
    original
        .set_keyframe(&clip_id, "opacity", 0, 1.0, "linear")
        .expect("set keyframe");
    original
        .add_marker(2_000_000, "Beat Drop", "#00CC88", "Cut here")
        .expect("add marker");

    let snapshot_bytes = original.export_snapshot();
    assert!(!snapshot_bytes.is_empty());

    // Roundtrip via `from_snapshot`.
    let restored_direct =
        CollabTimelineDoc::from_snapshot(&snapshot_bytes).expect("restore via from_snapshot");

    // Roundtrip via fresh doc + `import_bytes`.
    let restored_import = CollabTimelineDoc::with_peer_id(99).expect("fresh doc");
    restored_import
        .import_bytes(&snapshot_bytes)
        .expect("restore via import_bytes");

    let orig_json = serde_json::to_vec(&original.materialized_state()).expect("json orig");
    let direct_json =
        serde_json::to_vec(&restored_direct.materialized_state()).expect("json direct");
    let import_json =
        serde_json::to_vec(&restored_import.materialized_state()).expect("json import");

    assert_eq!(orig_json, direct_json);
    assert_eq!(orig_json, import_json);

    // Verify incremental delta after snapshot restore merges back cleanly.
    let vv_before = restored_import.version_vector();
    restored_import
        .trim_clip(&clip_id, 1_500_000, 500_000, 3_000_000)
        .expect("trim on restored doc");
    let delta = restored_import.export_delta_since(&vv_before);
    original.import_bytes(&delta).expect("import follow-up delta");

    assert_eq!(
        original.materialized_state(),
        restored_import.materialized_state()
    );
}

#[test]
fn rejects_invalid_empty_truncated_and_corrupt_binary_deltas() {
    let doc = CollabTimelineDoc::with_peer_id(77).expect("doc");
    let track_id = doc.add_track("V1", "video").expect("add track");
    let _clip_id = doc
        .insert_clip(&track_id, "Stable Clip", "stable.mp4", 0, 0, 1_000_000)
        .expect("insert clip");
    let valid_snapshot = doc.export_snapshot();
    let expected_state = doc.materialized_state();

    // 1. Empty payload rejected by both import_bytes and from_snapshot.
    assert!(matches!(
        doc.import_bytes(&[]),
        Err(CollabError::InvalidPayload(_))
    ));
    assert!(matches!(
        CollabTimelineDoc::from_snapshot(&[]),
        Err(CollabError::InvalidPayload(_))
    ));

    // 2. Arbitrary garbage bytes rejected.
    let garbage = b"not-a-valid-loro-crdt-binary-payload-0xDEADBEEF";
    assert!(matches!(
        doc.import_bytes(garbage),
        Err(CollabError::InvalidPayload(_))
    ));
    assert!(matches!(
        CollabTimelineDoc::from_snapshot(garbage),
        Err(CollabError::InvalidPayload(_))
    ));

    // 3. Truncated valid snapshot rejected.
    let truncated = &valid_snapshot[..valid_snapshot.len() / 2];
    assert!(matches!(
        doc.import_bytes(truncated),
        Err(CollabError::InvalidPayload(_))
    ));

    // 4. Bit-flipped / corrupted snapshot rejected.
    let mut corrupted = valid_snapshot.clone();
    for byte in &mut corrupted {
        *byte ^= 0xFF;
    }
    assert!(matches!(
        doc.import_bytes(&corrupted),
        Err(CollabError::InvalidPayload(_))
    ));

    // Document state must remain completely intact after rejected imports.
    assert_eq!(doc.materialized_state(), expected_state);
}
