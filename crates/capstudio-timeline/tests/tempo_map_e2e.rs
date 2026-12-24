// SPDX-License-Identifier: Apache-2.0

//! End-to-end acceptance tests for M26.4 Variable-BPM Tempo Map & Musical Grid Engine.

use capstudio_api::{CommandBus, RationalTime, TimelineCommand};
use capstudio_timeline::{
    DEFAULT_BPM_MICRO, GridDivision, MAX_TEMPO_NODES, MusicalPos, PPQN, SnapMode, TempoCurve,
    TempoMap, TempoMapCommand, TempoNode, TimeSignature, TimelineEngine, execute_tempo_command,
    quantize_time_to_frame, snap_time_to_grid, validate_tempo_map,
};

#[test]
fn ten_hour_ntsc_constant_bpm_has_zero_drift() {
    let map = TempoMap::default(); // 120 BPM constant
    // 10 hours at 120 BPM = 72_000 beats = 69_120_000 ticks
    let ten_hours_ticks = 72_000_i64 * PPQN;
    let exact_time = RationalTime::new(36_000, 1).expect("36000 s");

    assert_eq!(map.time_to_ticks(exact_time).expect("t->ticks"), ten_hours_ticks);
    assert_eq!(map.ticks_to_time(ten_hours_ticks).expect("ticks->t"), exact_time);

    // NTSC 23.976 (24000/1001) and 29.97 (30000/1001) exact frame boundary roundtrips.
    for (fps_num, fps_den, frames) in [
        (24_000_i64, 1_001_i64, 863_136_i64),
        (30_000_i64, 1_001_i64, 1_078_920_i64),
    ] {
        let frame_t = RationalTime::from_frames(frames, fps_num, fps_den).expect("ntsc time");
        let q = quantize_time_to_frame(frame_t, fps_num, fps_den, SnapMode::Nearest)
            .expect("quantize");
        assert_eq!(q, frame_t, "zero drift at {fps_num}/{fps_den}");
    }
}

#[test]
fn linear_ramp_accelerando_and_ritardando_roundtrip_within_1_tick() {
    let map = TempoMap {
        nodes: vec![
            TempoNode {
                time: RationalTime::ZERO,
                bpm_micro: 80_000_000,
                curve: TempoCurve::Linear,
            },
            TempoNode {
                time: RationalTime::new(10, 1).expect("10s"),
                bpm_micro: 160_000_000,
                curve: TempoCurve::Linear,
            },
            TempoNode {
                time: RationalTime::new(20, 1).expect("20s"),
                bpm_micro: 100_000_000,
                curve: TempoCurve::Step,
            },
        ],
        time_signatures: vec![TimeSignature {
            bar: 1,
            numerator: 4,
            denominator: 4,
        }],
    };
    validate_tempo_map(&map).expect("valid ramp map");

    for sec in [0, 2, 5, 9, 10, 13, 17, 20, 25] {
        let t = RationalTime::new(sec, 1).expect("sec");
        let ticks = map.time_to_ticks(t).expect("t->ticks");
        let t_back = map.ticks_to_time(ticks).expect("ticks->t");
        let ticks_back = map.time_to_ticks(t_back).expect("t_back->ticks");
        assert!(
            (ticks_back - ticks).abs() <= 1,
            "linear ramp roundtrip error > 1 tick at {sec}s: {ticks} vs {ticks_back}"
        );
    }

    let bpm_mid = map.bpm_at_time(RationalTime::new(5, 1).expect("5s")).expect("bpm");
    assert!((bpm_mid - 120.0).abs() < 1e-6);
}

#[test]
fn exponential_ramp_and_near_constant_continuity() {
    let exp_map = TempoMap {
        nodes: vec![
            TempoNode {
                time: RationalTime::ZERO,
                bpm_micro: 60_000_000,
                curve: TempoCurve::Exponential,
            },
            TempoNode {
                time: RationalTime::new(12, 1).expect("12s"),
                bpm_micro: 240_000_000,
                curve: TempoCurve::Step,
            },
        ],
        time_signatures: vec![TimeSignature {
            bar: 1,
            numerator: 4,
            denominator: 4,
        }],
    };

    for sec in [1, 3, 6, 9, 11] {
        let t = RationalTime::new(sec, 1).expect("sec");
        let ticks = exp_map.time_to_ticks(t).expect("t->ticks");
        let t_back = exp_map.ticks_to_time(ticks).expect("ticks->t");
        let ticks_back = exp_map.time_to_ticks(t_back).expect("t_back->ticks");
        assert!(
            (ticks_back - ticks).abs() <= 1,
            "exp ramp roundtrip error > 1 tick at {sec}s: {ticks} vs {ticks_back}"
        );
    }

    // Geometric mean at midpoint t=6s: sqrt(60 * 240) = 120 BPM.
    let bpm_mid = exp_map.bpm_at_time(RationalTime::new(6, 1).expect("6s")).expect("bpm");
    assert!((bpm_mid - 120.0).abs() < 1e-6);

    // Continuity check when B1 ≈ B0 (1 micro-BPM apart).
    let flat_exp = TempoMap {
        nodes: vec![
            TempoNode {
                time: RationalTime::ZERO,
                bpm_micro: DEFAULT_BPM_MICRO,
                curve: TempoCurve::Exponential,
            },
            TempoNode {
                time: RationalTime::new(10, 1).expect("10s"),
                bpm_micro: DEFAULT_BPM_MICRO + 1,
                curve: TempoCurve::Step,
            },
        ],
        time_signatures: vec![TimeSignature {
            bar: 1,
            numerator: 4,
            denominator: 4,
        }],
    };
    let t5 = RationalTime::new(5, 1).expect("5s");
    let ticks_flat = flat_exp.time_to_ticks(t5).expect("flat exp ticks");
    assert!((ticks_flat - 10 * PPQN).abs() <= 1);
}

#[test]
fn mixed_time_signatures_and_triplet_eighth_snapping() {
    let map = TempoMap {
        nodes: vec![TempoNode {
            time: RationalTime::ZERO,
            bpm_micro: DEFAULT_BPM_MICRO,
            curve: TempoCurve::Step,
        }],
        time_signatures: vec![
            TimeSignature { bar: 1, numerator: 4, denominator: 4 },
            TimeSignature { bar: 3, numerator: 7, denominator: 8 },
            TimeSignature { bar: 5, numerator: 3, denominator: 4 },
        ],
    };
    validate_tempo_map(&map).expect("valid mixed meter map");

    // Bar 1-2 (4/4): 2 * 4 * 960 = 7680 ticks.
    assert_eq!(map.musical_pos_to_ticks(MusicalPos { bar: 3, beat: 1, tick: 0 }).expect("b3"), 7_680);
    // Bar 3-4 (7/8): 2 * 7 * 480 = 6720 ticks -> bar 5 starts at 14400.
    assert_eq!(map.musical_pos_to_ticks(MusicalPos { bar: 5, beat: 1, tick: 0 }).expect("b5"), 14_400);
    assert_eq!(
        map.ticks_to_musical_pos(14_400).expect("pos b5"),
        MusicalPos { bar: 5, beat: 1, tick: 0 }
    );

    // Triplet eighth note = 320 ticks.
    let ts_4_4 = map.time_signature_at_bar(1);
    assert_eq!(GridDivision::TripletEighth.ticks(ts_4_4), 320);

    let near_triplet = map.ticks_to_time(300).expect("300 ticks");
    let snapped = snap_time_to_grid(&map, near_triplet, GridDivision::TripletEighth, SnapMode::Nearest)
        .expect("snap");
    assert_eq!(map.time_to_ticks(snapped).expect("snapped ticks"), 320);
}

#[test]
fn atomic_undo_redo_and_fail_closed_validation() {
    let mut engine = TimelineEngine::new();
    let baseline = engine.snapshot().clone();
    let baseline_json = serde_json::to_string(&baseline).expect("serialize baseline");

    let node = TempoNode {
        time: RationalTime::new(4, 1).expect("4s"),
        bpm_micro: 140_000_000,
        curve: TempoCurve::Linear,
    };
    execute_tempo_command(&mut engine, TempoMapCommand::SetTempoNode(node)).expect("set node");
    assert_eq!(engine.snapshot().tempo_map.nodes.len(), 2);

    engine.execute(TimelineCommand::Undo).expect("undo");
    assert_eq!(
        serde_json::to_string(engine.snapshot()).expect("serialize after undo"),
        baseline_json
    );

    engine.execute(TimelineCommand::Redo).expect("redo");
    assert_eq!(engine.snapshot().tempo_map.nodes.len(), 2);

    // Fail-closed invalid BPM, denominator, non-monotonic, and node cap.
    assert!(execute_tempo_command(
        &mut engine,
        TempoMapCommand::SetTempoNode(TempoNode {
            time: RationalTime::new(2, 1).expect("2s"),
            bpm_micro: 5_000_000,
            curve: TempoCurve::Step,
        })
    )
    .is_err());

    assert!(execute_tempo_command(
        &mut engine,
        TempoMapCommand::SetTimeSignature(TimeSignature {
            bar: 2,
            numerator: 4,
            denominator: 3,
        })
    )
    .is_err());

    let mut non_mono = TempoMap::default();
    non_mono.nodes.push(TempoNode {
        time: RationalTime::ZERO,
        bpm_micro: 130_000_000,
        curve: TempoCurve::Step,
    });
    assert!(validate_tempo_map(&non_mono).is_err());

    let mut oversized = TempoMap::default();
    for i in 1..=MAX_TEMPO_NODES {
        oversized.nodes.push(TempoNode {
            time: RationalTime::new(i as i64, 1).expect("t"),
            bpm_micro: DEFAULT_BPM_MICRO,
            curve: TempoCurve::Step,
        });
    }
    assert!(validate_tempo_map(&oversized).is_err());
}
