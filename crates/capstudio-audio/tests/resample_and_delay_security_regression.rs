// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_audio::fdn_filters::DelayLine;
use capstudio_audio::{DecodedPcm, resample_pcm};

#[test]
fn delay_line_clamps_extreme_capacity_and_works_for_valid_delays() {
    let mut dl = DelayLine::new(usize::MAX);
    dl.push(0.5);
    assert!((dl.read_int(1) - 0.5).abs() < 1e-9);
}

#[test]
fn resample_pcm_accepts_valid_and_rejects_oversized_expansion() {
    let small = DecodedPcm {
        sample_rate: 8_000,
        channels: 1,
        samples: vec![0.25; 160],
    };
    let ok = resample_pcm(&small, 16_000, 1).expect("valid resample");
    assert_eq!(ok.sample_rate, 16_000);
    assert!(!ok.samples.is_empty());

    let huge = DecodedPcm {
        sample_rate: 1,
        channels: 2,
        samples: vec![0.0; 2_000],
    };
    assert!(resample_pcm(&huge, 96_000, 2).is_err());
}
