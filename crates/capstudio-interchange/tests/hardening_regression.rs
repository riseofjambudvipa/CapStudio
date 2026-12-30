// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_interchange::conform_effects::{
    ConformClip, export_otio_018_conform, import_otio_018_conform,
};
use capstudio_interchange::{embed_adm_in_wav_bytes, extract_adm_from_wav_bytes};

fn minimal_wav_bytes() -> Vec<u8> {
    let mut wav = Vec::new();
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&36_u32.to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16_u32.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes());
    wav.extend_from_slice(&2_u16.to_le_bytes());
    wav.extend_from_slice(&48_000_u32.to_le_bytes());
    wav.extend_from_slice(&192_000_u32.to_le_bytes());
    wav.extend_from_slice(&4_u16.to_le_bytes());
    wav.extend_from_slice(&16_u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&0_u32.to_le_bytes());
    wav
}

#[test]
fn otio_conform_rejects_deep_nesting_and_accepts_valid_clip() {
    let base = ConformClip {
        name: "clip_ok".to_owned(),
        duration_frames: 24,
        fps: 24.0,
        effects: Vec::new(),
        audio_role: None,
        nested_children: Vec::new(),
    };
    let (json, _) = export_otio_018_conform(&base).expect("valid export");
    assert!(import_otio_018_conform(&json).is_ok());

    let mut deep = base;
    for i in 0..35 {
        deep = ConformClip {
            name: format!("stack_{i}"),
            duration_frames: 24,
            fps: 24.0,
            effects: Vec::new(),
            audio_role: None,
            nested_children: vec![deep],
        };
    }
    assert!(deep.validate().is_err(), "nesting beyond depth 32 must be rejected");
}

#[test]
fn adm_wav_rejects_duplicate_axml_chunk() {
    let mut wav = minimal_wav_bytes();
    let payload = b"<ebuCoreMain/>";
    for _ in 0..2 {
        wav.extend_from_slice(b"axml");
        wav.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        wav.extend_from_slice(payload);
    }
    let riff_size = (wav.len() - 8) as u32;
    wav[4..8].copy_from_slice(&riff_size.to_le_bytes());

    let err = extract_adm_from_wav_bytes(&wav);
    assert!(err.is_err(), "duplicate axml chunk must fail closed");
    assert!(embed_adm_in_wav_bytes(&[0_u8; 4], &Default::default()).is_err());
}
