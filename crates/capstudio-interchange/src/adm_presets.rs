// SPDX-License-Identifier: Apache-2.0

//! Built-in ITU-R BS.2076 ADM spatial audio presets (5.1, 7.1.4 + Object, HOA AmbiX).

use crate::adm_types::{
    AdmAudioId, AdmBlockFormat, AdmCartesianPosition, AdmChannelFormat, AdmChnaChunk, AdmContent,
    AdmDocument, AdmObject, AdmPackFormat, AdmPolarPosition, AdmPosition, AdmProgramme,
    AdmTrackUid, AdmTypeDefinition,
};

fn polar_channel(
    idx: u16,
    prefix: &str,
    name: &str,
    type_def: AdmTypeDefinition,
    az: f64,
    el: f64,
) -> AdmChannelFormat {
    AdmChannelFormat {
        id: format!("AC_{prefix}{idx:04}"),
        name: name.to_string(),
        type_definition: type_def,
        blocks: vec![AdmBlockFormat {
            id: format!("AB_{prefix}{idx:04}_00000001"),
            rtime: Some("00:00:00.00000".to_string()),
            duration: Some("00:01:00.00000".to_string()),
            gain: 1.0,
            position: AdmPosition::Polar(AdmPolarPosition {
                azimuth: az,
                elevation: el,
                distance: 1.0,
            }),
        }],
    }
}

fn build_bed_doc(
    prog_name: &str,
    pack_id: &str,
    pack_name: &str,
    type_def: AdmTypeDefinition,
    channels: &[(&str, f64, f64)],
) -> AdmDocument {
    let prefix = type_def.type_label();
    let mut channel_formats = Vec::with_capacity(channels.len());
    let mut channel_format_refs = Vec::with_capacity(channels.len());
    let mut track_uids = Vec::with_capacity(channels.len());
    let mut track_uid_refs = Vec::with_capacity(channels.len());
    let mut audio_ids = Vec::with_capacity(channels.len());
    for (i, &(name, az, el)) in channels.iter().enumerate() {
        let track_idx = (i + 1) as u16;
        let cf = polar_channel(track_idx, prefix, name, type_def, az, el);
        let uid = format!("ATU_{track_idx:08}");
        let tref = format!("AT_{prefix}{track_idx:04}_01");
        channel_format_refs.push(cf.id.clone());
        channel_formats.push(cf);
        track_uid_refs.push(uid.clone());
        track_uids.push(AdmTrackUid {
            id: uid.clone(),
            sample_rate: 48_000,
            bit_depth: 24,
            track_format_ref: tref.clone(),
            pack_format_ref: pack_id.to_string(),
        });
        audio_ids.push(AdmAudioId {
            track_index: track_idx,
            uid,
            track_ref: tref,
            pack_ref: pack_id.to_string(),
        });
    }
    let n = audio_ids.len() as u16;
    AdmDocument {
        programmes: vec![AdmProgramme {
            id: "APR_1001".to_string(),
            name: prog_name.to_string(),
            language: "eng".to_string(),
            start: "00:00:00.00000".to_string(),
            end: "00:01:00.00000".to_string(),
            content_refs: vec!["ACO_1001".to_string()],
        }],
        contents: vec![AdmContent {
            id: "ACO_1001".to_string(),
            name: "Main Bed".to_string(),
            object_refs: vec!["AO_1001".to_string()],
        }],
        objects: vec![AdmObject {
            id: "AO_1001".to_string(),
            name: pack_name.to_string(),
            start: "00:00:00.00000".to_string(),
            duration: "00:01:00.00000".to_string(),
            pack_format_refs: vec![pack_id.to_string()],
            track_uid_refs,
        }],
        pack_formats: vec![AdmPackFormat {
            id: pack_id.to_string(),
            name: pack_name.to_string(),
            type_definition: type_def,
            channel_format_refs,
        }],
        channel_formats,
        track_uids,
        chna: AdmChnaChunk {
            num_tracks: n,
            num_uids: n,
            audio_ids,
        },
    }
}

/// Built-in 5.1 ITU-R BS.2051 `DirectSpeakers` ADM preset (6 tracks).
#[must_use]
pub fn preset_direct_speakers_5_1() -> AdmDocument {
    let ch = [
        ("RoomCentricLeft", 30.0, 0.0),
        ("RoomCentricRight", -30.0, 0.0),
        ("RoomCentricCenter", 0.0, 0.0),
        ("RoomCentricLFE", 0.0, 0.0),
        ("RoomCentricLeftSurround", 110.0, 0.0),
        ("RoomCentricRightSurround", -110.0, 0.0),
    ];
    build_bed_doc(
        "5.1 DirectSpeakers Mix",
        "AP_00010002",
        "CommonDefinitions 5.1",
        AdmTypeDefinition::DirectSpeakers,
        &ch,
    )
}

/// Built-in 7.1.4 bed plus one dynamic object ADM preset (13 tracks).
#[must_use]
pub fn preset_atmos_7_1_4_with_object() -> AdmDocument {
    let ch = [
        ("L", 30.0, 0.0),
        ("R", -30.0, 0.0),
        ("C", 0.0, 0.0),
        ("LFE", 0.0, 0.0),
        ("Ls", 90.0, 0.0),
        ("Rs", -90.0, 0.0),
        ("Lrs", 135.0, 0.0),
        ("Rrs", -135.0, 0.0),
        ("Ltf", 45.0, 45.0),
        ("Rtf", -45.0, 45.0),
        ("Ltr", 135.0, 45.0),
        ("Rtr", -135.0, 45.0),
    ];
    let mut doc = build_bed_doc(
        "7.1.4 Atmos Mix with Object",
        "AP_00010004",
        "7.1.4 Bed",
        AdmTypeDefinition::DirectSpeakers,
        &ch,
    );
    let obj_uid = "ATU_00000013".to_string();
    let obj_pack = "AP_00030001".to_string();
    let obj_cf = "AC_00030001".to_string();
    let obj_tref = "AT_00030001_01".to_string();
    doc.contents[0].object_refs.push("AO_1002".to_string());
    doc.objects.push(AdmObject {
        id: "AO_1002".to_string(),
        name: "Dynamic Dialogue Object".to_string(),
        start: "00:00:00.00000".to_string(),
        duration: "00:01:00.00000".to_string(),
        pack_format_refs: vec![obj_pack.clone()],
        track_uid_refs: vec![obj_uid.clone()],
    });
    doc.pack_formats.push(AdmPackFormat {
        id: obj_pack.clone(),
        name: "Hero Object".to_string(),
        type_definition: AdmTypeDefinition::Objects,
        channel_format_refs: vec![obj_cf.clone()],
    });
    doc.channel_formats.push(AdmChannelFormat {
        id: obj_cf,
        name: "Hero Object".to_string(),
        type_definition: AdmTypeDefinition::Objects,
        blocks: vec![AdmBlockFormat {
            id: "AB_00030001_00000001".to_string(),
            rtime: Some("00:00:00.00000".to_string()),
            duration: Some("00:01:00.00000".to_string()),
            gain: 1.0,
            position: AdmPosition::Cartesian(AdmCartesianPosition {
                x: 0.0,
                y: 0.5,
                z: 0.1,
            }),
        }],
    });
    doc.track_uids.push(AdmTrackUid {
        id: obj_uid.clone(),
        sample_rate: 48_000,
        bit_depth: 24,
        track_format_ref: obj_tref.clone(),
        pack_format_ref: obj_pack.clone(),
    });
    doc.chna.audio_ids.push(AdmAudioId {
        track_index: 13,
        uid: obj_uid,
        track_ref: obj_tref,
        pack_ref: obj_pack,
    });
    doc.chna.num_tracks = 13;
    doc.chna.num_uids = 13;
    doc
}

/// Built-in First-Order Ambisonics (AmbiX ACN/SN3D) HOA ADM preset (4 tracks).
#[must_use]
pub fn preset_hoa_ambix() -> AdmDocument {
    let ch = [
        ("ACN0_W", 0.0, 0.0),
        ("ACN1_Y", 0.0, 0.0),
        ("ACN2_Z", 0.0, 0.0),
        ("ACN3_X", 0.0, 0.0),
    ];
    build_bed_doc(
        "HOA First-Order AmbiX",
        "AP_00040001",
        "HOA Order 1 AmbiX",
        AdmTypeDefinition::Hoa,
        &ch,
    )
}
