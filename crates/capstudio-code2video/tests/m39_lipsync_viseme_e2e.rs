// SPDX-License-Identifier: Apache-2.0

use capstudio_code2video::{
    BlairMouthShape, PhonemeCue, VisemeId, VisemeSourceKind, build_lipsync_timeline,
    map_arpabet_to_viseme, sample_lipsync_at, text_to_grapheme_cues, viseme_to_blair,
};

#[test]
fn arpabet_stress_digits_and_blair_projection() {
    assert_eq!(map_arpabet_to_viseme("AA1"), Some(VisemeId::Aa));
    assert_eq!(map_arpabet_to_viseme("EH0"), Some(VisemeId::E));
    assert_eq!(map_arpabet_to_viseme("UW2"), Some(VisemeId::Ou));
    assert_eq!(map_arpabet_to_viseme("P"), Some(VisemeId::Pp));
    assert_eq!(map_arpabet_to_viseme("b"), Some(VisemeId::Pp));
    assert_eq!(map_arpabet_to_viseme("SH"), Some(VisemeId::Ch));
    assert_eq!(map_arpabet_to_viseme("UNKNOWN"), None);

    assert_eq!(viseme_to_blair(VisemeId::Sil), BlairMouthShape::X);
    assert_eq!(viseme_to_blair(VisemeId::Pp), BlairMouthShape::A);
    assert_eq!(viseme_to_blair(VisemeId::Ff), BlairMouthShape::G);
    assert_eq!(viseme_to_blair(VisemeId::Ss), BlairMouthShape::B);
    assert_eq!(viseme_to_blair(VisemeId::Rr), BlairMouthShape::H);
    assert_eq!(viseme_to_blair(VisemeId::Aa), BlairMouthShape::D);
    assert_eq!(viseme_to_blair(VisemeId::E), BlairMouthShape::C);
    assert_eq!(viseme_to_blair(VisemeId::Oh), BlairMouthShape::E);
    assert_eq!(viseme_to_blair(VisemeId::Ou), BlairMouthShape::F);
}

#[test]
fn cohen_massaro_weights_are_convex_and_pp_forces_jaw_closure() {
    let cues = vec![
        PhonemeCue {
            start_ms: 0,
            end_ms: 200,
            token: "AA1".to_owned(),
            rms_0_to_1: 0.95,
        },
        PhonemeCue {
            start_ms: 200,
            end_ms: 400,
            token: "P".to_owned(),
            rms_0_to_1: 0.90,
        },
        PhonemeCue {
            start_ms: 400,
            end_ms: 600,
            token: "OW1".to_owned(),
            rms_0_to_1: 0.85,
        },
    ];
    let timeline = build_lipsync_timeline(&cues, 0).expect("valid arpabet timeline");
    assert_eq!(timeline.source_kind, VisemeSourceKind::Arpabet);

    for t in (0..=700).step_by(25) {
        let sample = sample_lipsync_at(&timeline, t);
        let sum: f32 = sample.weights.iter().sum();
        assert!(
            sum <= 1.0001,
            "weight sum exceeded 1.0 at t={t}: {sum}"
        );
        assert!(sample.weights.iter().all(|&w| w >= 0.0 && w.is_finite()));
        assert!((0.0..=1.0).contains(&sample.jaw_open_0_to_1));
    }

    let peak_pp = sample_lipsync_at(&timeline, 300);
    assert_eq!(peak_pp.dominant_viseme, VisemeId::Pp);
    assert_eq!(peak_pp.blair_shape, BlairMouthShape::A);
    assert_eq!(peak_pp.jaw_open_0_to_1, 0.0);
}

#[test]
fn grapheme_fallback_recognizes_digraphs_and_builds_timeline() {
    let cues = text_to_grapheme_cues("shoot", 500);
    let tokens: Vec<&str> = cues.iter().map(|c| c.token.as_str()).collect();
    assert_eq!(tokens, vec!["sh", "oo", "t"]);

    let timeline = build_lipsync_timeline(&cues, 20).expect("grapheme timeline");
    assert_eq!(timeline.source_kind, VisemeSourceKind::GraphemeFallback);
    assert_eq!(timeline.cues.len(), 3);
}

#[test]
fn random_seek_sampling_is_bit_identical() {
    let cues = vec![
        PhonemeCue {
            start_ms: 0,
            end_ms: 200,
            token: "SH".to_owned(),
            rms_0_to_1: 0.7,
        },
        PhonemeCue {
            start_ms: 200,
            end_ms: 400,
            token: "AA1".to_owned(),
            rms_0_to_1: 0.9,
        },
        PhonemeCue {
            start_ms: 400,
            end_ms: 600,
            token: "M".to_owned(),
            rms_0_to_1: 0.6,
        },
    ];
    let timeline = build_lipsync_timeline(&cues, 15).expect("timeline");

    let s_a = [
        sample_lipsync_at(&timeline, 500),
        sample_lipsync_at(&timeline, 100),
        sample_lipsync_at(&timeline, 300),
    ];
    let s_b = [
        sample_lipsync_at(&timeline, 100),
        sample_lipsync_at(&timeline, 300),
        sample_lipsync_at(&timeline, 500),
    ];

    assert_eq!(s_a[0].weights, s_b[2].weights);
    assert_eq!(s_a[1].weights, s_b[0].weights);
    assert_eq!(s_a[2].weights, s_b[1].weights);
    assert_eq!(s_a[0].jaw_open_0_to_1.to_bits(), s_b[2].jaw_open_0_to_1.to_bits());
    assert_eq!(s_a[1].jaw_open_0_to_1.to_bits(), s_b[0].jaw_open_0_to_1.to_bits());
    assert_eq!(s_a[2].jaw_open_0_to_1.to_bits(), s_b[1].jaw_open_0_to_1.to_bits());
}
