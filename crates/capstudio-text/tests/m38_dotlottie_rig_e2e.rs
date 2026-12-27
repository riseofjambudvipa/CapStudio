// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;

use capstudio_text::{
    DotLottieFsm, LottieFsmEvent, LottieFsmTransition, LottieLayerNode, TextError, hex_to_oklab,
    inspect_dotlottie_v2_rig, oklab_to_hex, trim_lottie_svg_path,
    validate_lottie_archive_entry_path, validate_precomp_hierarchy,
};

fn build_stored_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    for (name, data) in entries {
        let name_bytes = name.as_bytes();
        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes()); // local file header sig
        out.extend_from_slice(&20u16.to_le_bytes()); // version
        out.extend_from_slice(&0u16.to_le_bytes()); // flags
        out.extend_from_slice(&0u16.to_le_bytes()); // method = 0 (stored)
        out.extend_from_slice(&0u16.to_le_bytes()); // mod time
        out.extend_from_slice(&0u16.to_le_bytes()); // mod date
        out.extend_from_slice(&0u32.to_le_bytes()); // crc32
        out.extend_from_slice(&(data.len() as u32).to_le_bytes()); // comp size
        out.extend_from_slice(&(data.len() as u32).to_le_bytes()); // uncomp size
        out.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes()); // name len
        out.extend_from_slice(&0u16.to_le_bytes()); // extra len
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(data);
    }
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes()); // EOCD marker
    out
}

#[test]
fn dotlottie_v2_rig_parses_zip_injects_oklab_theme_runs_fsm_and_wraps_trim() {
    let manifest = br#"{"version":"2.0","animations":["intro_badge"],"themes":["brand"],"states":["main_fsm"]}"#;
    let anim = br#"{"v":"5.12.0","fr":60,"ip":0,"op":120,"layers":[]}"#;
    let zip = build_stored_zip(&[
        ("manifest.json", manifest),
        ("animations/intro_badge.json", anim),
    ]);

    let mut brand = BTreeMap::new();
    brand.insert("primary".into(), "#1E88E5".into());
    let summary = inspect_dotlottie_v2_rig(&zip, &brand, 0.08).expect("inspect rig");
    assert_eq!(summary.manifest.version, "2.0");
    assert_eq!(summary.entry_paths.len(), 2);
    let boosted = summary.theme_slots.get("primary").expect("primary slot");
    assert!(boosted.starts_with('#') && boosted.len() == 7);
    assert_ne!(boosted, "#1E88E5");

    // Oklab roundtrip fidelity
    let lab = hex_to_oklab("#FF6B00").expect("lab");
    assert_eq!(oklab_to_hex(lab), "#FF6B00");

    // FSM transition
    let mut fsm = DotLottieFsm {
        current_state: "idle".into(),
        state_animations: BTreeMap::from([
            ("idle".into(), "intro_badge".into()),
            ("pulse".into(), "beat_pulse".into()),
        ]),
        transitions: vec![LottieFsmTransition {
            from_state: "idle".into(),
            event: LottieFsmEvent::AudioBeat,
            to_state: "pulse".into(),
        }],
    };
    let next_anim = fsm.trigger(&LottieFsmEvent::AudioBeat).expect("trigger");
    assert_eq!(next_anim, "beat_pulse");

    // Wrapped trim-path (start=80%, end=100%, offset=90 deg -> wraps past 1.0)
    let segments = trim_lottie_svg_path("M 0 0 L 100 0 L 100 100", 80.0, 100.0, 45.0)
        .expect("wrapped trim");
    assert_eq!(segments.len(), 2);
}

#[test]
fn dotlottie_rig_blocks_zip_slip_and_precomp_cycles() {
    assert!(matches!(
        validate_lottie_archive_entry_path("../../etc/passwd"),
        Err(TextError::InvalidArgument(_))
    ));
    let evil_zip = build_stored_zip(&[("../escape.json", b"{}")]);
    assert!(inspect_dotlottie_v2_rig(&evil_zip, &BTreeMap::new(), 0.0).is_err());

    let cyclic = vec![
        LottieLayerNode {
            id: "a".into(),
            parent_id: Some("b".into()),
            precomp_ref: None,
        },
        LottieLayerNode {
            id: "b".into(),
            parent_id: Some("a".into()),
            precomp_ref: None,
        },
    ];
    assert!(matches!(
        validate_precomp_hierarchy(&cyclic),
        Err(TextError::InvalidArgument(_))
    ));
}
