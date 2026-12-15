// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_api::{ApiError, RationalTime};

/// Exact A/V sync tolerance threshold: ±15 ms (15 / 1000 seconds).
fn av_sync_limit() -> RationalTime {
    RationalTime::new(15, 1_000).unwrap()
}

fn abs_delta(a: RationalTime, b: RationalTime) -> RationalTime {
    if a >= b {
        a.checked_sub(b).unwrap()
    } else {
        b.checked_sub(a).unwrap()
    }
}

#[test]
fn ntsc_29_97_and_23_976_zero_drift_over_multi_hour_frame_accumulation() {
    // 29.97 fps (30000/1001) across 216,000 frames (~2 hours)
    let ntsc_2997_frame = RationalTime::from_frames(1, 30_000, 1_001).unwrap();
    let mut cursor_2997 = RationalTime::ZERO;
    for _ in 0..216_000 {
        cursor_2997 = cursor_2997.checked_add(ntsc_2997_frame).unwrap();
    }
    let expected_2997 = RationalTime::from_frames(216_000, 30_000, 1_001).unwrap();
    assert_eq!(cursor_2997, expected_2997);

    // 23.976 fps (24000/1001) across 216,000 frames (~2.5 hours)
    let ntsc_23976_frame = RationalTime::from_frames(1, 24_000, 1_001).unwrap();
    let mut cursor_23976 = RationalTime::ZERO;
    for _ in 0..216_000 {
        cursor_23976 = cursor_23976.checked_add(ntsc_23976_frame).unwrap();
    }
    let expected_23976 = RationalTime::from_frames(216_000, 24_000, 1_001).unwrap();
    assert_eq!(cursor_23976, expected_23976);
}

#[test]
fn av_sync_ntsc_video_vs_48khz_audio_stays_strictly_within_15ms_and_rejects_excess_skew() {
    let limit = av_sync_limit();
    let sample_rate = 48_000_i64;

    for (fps_num, fps_den) in [(30_000_i64, 1_001_i64), (24_000_i64, 1_001_i64)] {
        for frame in (0..=10_000_i64).step_by(137) {
            let video_pts = RationalTime::from_frames(frame, fps_num, fps_den).unwrap();
            // Nearest 48 kHz audio sample index via exact integer rounding.
            let num = i128::from(video_pts.num()) * i128::from(sample_rate);
            let den = i128::from(video_pts.den());
            let nearest_sample = ((num + den / 2) / den) as i64;
            let audio_pts = RationalTime::new(nearest_sample, sample_rate).unwrap();

            let delta = abs_delta(video_pts, audio_pts);
            assert!(
                delta < limit,
                "A/V delta {delta:?} exceeded ±15ms at frame {frame} ({fps_num}/{fps_den})"
            );
        }
    }

    // Negative invariant: a 16 ms skew MUST violate the < ±15 ms sync budget.
    let v_pts = RationalTime::from_frames(1_000, 30_000, 1_001).unwrap();
    let skewed_audio = v_pts.checked_add(RationalTime::new(16, 1_000).unwrap()).unwrap();
    assert!(abs_delta(v_pts, skewed_audio) >= limit);
}

#[test]
fn av_sync_59_94_vs_44_1khz_and_canonical_round_trip_invariants() {
    let limit = av_sync_limit();
    let sample_rate = 44_100_i64;

    for frame in (0..=12_000_i64).step_by(199) {
        let video_pts = RationalTime::from_frames(frame, 60_000, 1_001).unwrap();
        let num = i128::from(video_pts.num()) * i128::from(sample_rate);
        let den = i128::from(video_pts.den());
        let nearest_sample = ((num + den / 2) / den) as i64;
        let audio_pts = RationalTime::new(nearest_sample, sample_rate).unwrap();

        let delta = abs_delta(video_pts, audio_pts);
        assert!(
            delta < limit,
            "59.94fps/44.1kHz A/V delta {delta:?} exceeded ±15ms at frame {frame}"
        );

        // Exact add/sub inverse across coprime denominators.
        let sum = video_pts.checked_add(audio_pts).unwrap();
        assert_eq!(sum.checked_sub(audio_pts).unwrap(), video_pts);
    }

    // Canonical reduction equivalence: (1001/30000) == (3003/90000)
    let a = RationalTime::new(1_001, 30_000).unwrap();
    let b = RationalTime::new(3_003, 90_000).unwrap();
    assert_eq!(a, b);
    assert_eq!(a.num(), b.num());
    assert_eq!(a.den(), b.den());
}

#[test]
fn rejects_invalid_denominators_frame_rates_and_arithmetic_overflows() {
    assert!(matches!(
        RationalTime::new(5, 0),
        Err(ApiError::InvalidTime(_))
    ));
    assert!(matches!(
        RationalTime::new(i64::MIN, -1),
        Err(ApiError::InvalidTime(_))
    ));
    assert!(matches!(
        RationalTime::from_frames(10, 0, 1_001),
        Err(ApiError::InvalidTime(_))
    ));
    assert!(matches!(
        RationalTime::from_frames(10, 30_000, -1),
        Err(ApiError::InvalidTime(_))
    ));
    assert!(matches!(
        RationalTime::from_frames(i64::MAX, 30_000, 1_001),
        Err(ApiError::InvalidTime(_))
    ));
}
