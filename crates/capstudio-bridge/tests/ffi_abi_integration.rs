// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Integration tests verifying the live C-ABI FFI surface of `capstudio-bridge`.

use capstudio_api::{Clip, RationalTime, TimelineCommand, Track, TrackKind};
use capstudio_bridge::ffi_abi::{
    capstudio_bytes_alloc, capstudio_bytes_free, capstudio_engine_execute_json,
    capstudio_engine_free, capstudio_engine_new, capstudio_engine_snapshot_json,
    capstudio_providers_json, capstudio_redact_text, capstudio_string_free,
};
use serde_json::Value;
use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::ptr;

unsafe fn take_c_string(raw: *mut c_char) -> String {
    assert!(!raw.is_null(), "expected non-null C string from FFI");
    let text = unsafe { CStr::from_ptr(raw) }
        .to_str()
        .expect("FFI string must be valid UTF-8")
        .to_owned();
    unsafe { capstudio_string_free(raw) };
    text
}

#[test]
fn c_abi_null_pointers_and_invalid_json_fail_safely() {
    unsafe {
        capstudio_engine_free(ptr::null_mut());
        capstudio_string_free(ptr::null_mut());
        capstudio_bytes_free(ptr::null_mut(), 0);
        assert!(capstudio_bytes_alloc(0).is_null());
        assert!(capstudio_redact_text(ptr::null()).is_null());

        let buf = capstudio_bytes_alloc(16);
        assert!(!buf.is_null());
        capstudio_bytes_free(buf, 16);

        let dummy_cmd = CString::new("{}").unwrap();
        let exec_null_handle: Value = serde_json::from_str(&take_c_string(
            capstudio_engine_execute_json(ptr::null_mut(), dummy_cmd.as_ptr()),
        ))
        .unwrap();
        assert_eq!(exec_null_handle["ok"], false);
        assert!(
            exec_null_handle["error"]
                .as_str()
                .unwrap()
                .contains("null engine handle")
        );

        let snap_null_handle: Value =
            serde_json::from_str(&take_c_string(capstudio_engine_snapshot_json(ptr::null())))
                .unwrap();
        assert_eq!(snap_null_handle["ok"], false);

        let handle = capstudio_engine_new();
        assert!(!handle.is_null());

        let exec_null_cmd: Value = serde_json::from_str(&take_c_string(
            capstudio_engine_execute_json(handle, ptr::null()),
        ))
        .unwrap();
        assert_eq!(exec_null_cmd["ok"], false);
        assert!(
            exec_null_cmd["error"]
                .as_str()
                .unwrap()
                .contains("null command json")
        );

        let malformed = CString::new("{not valid json").unwrap();
        let bad_json_resp: Value = serde_json::from_str(&take_c_string(
            capstudio_engine_execute_json(handle, malformed.as_ptr()),
        ))
        .unwrap();
        assert_eq!(bad_json_resp["ok"], false);
        assert!(
            bad_json_resp["error"]
                .as_str()
                .unwrap()
                .contains("invalid timeline command json")
        );

        let undo_json =
            CString::new(serde_json::to_string(&TimelineCommand::Undo).unwrap()).unwrap();
        let undo_err: Value = serde_json::from_str(&take_c_string(capstudio_engine_execute_json(
            handle,
            undo_json.as_ptr(),
        )))
        .unwrap();
        assert_eq!(undo_err["ok"], false);
        assert!(
            undo_err["error"]
                .as_str()
                .unwrap()
                .contains("nothing to undo")
        );

        capstudio_engine_free(handle);
    }
}

#[test]
fn c_abi_live_timeline_add_track_add_clip_undo_redo_roundtrip() {
    unsafe {
        let handle = capstudio_engine_new();
        assert!(!handle.is_null());

        let initial: Value =
            serde_json::from_str(&take_c_string(capstudio_engine_snapshot_json(handle))).unwrap();
        assert_eq!(initial["ok"], true);
        assert_eq!(initial["rev"], 0);
        assert_eq!(initial["track_count"], 0);
        assert_eq!(initial["clip_count"], 0);

        let add_track = TimelineCommand::AddTrack(Track {
            id: "v1".into(),
            name: "Primary Video".into(),
            kind: TrackKind::Video,
        });
        let add_track_c = CString::new(serde_json::to_string(&add_track).unwrap()).unwrap();
        let track_resp: Value = serde_json::from_str(&take_c_string(
            capstudio_engine_execute_json(handle, add_track_c.as_ptr()),
        ))
        .unwrap();
        assert_eq!(track_resp["ok"], true);
        assert_eq!(track_resp["rev"], 1);
        assert_eq!(track_resp["track_count"], 1);

        let add_clip = TimelineCommand::AddClip(Clip {
            id: "c1".into(),
            track_id: "v1".into(),
            asset_ref: "media://intro.mp4".into(),
            start: RationalTime::ZERO,
            duration: RationalTime::new(150, 30).unwrap(),
            source_in: RationalTime::ZERO,
        });
        let add_clip_c = CString::new(serde_json::to_string(&add_clip).unwrap()).unwrap();
        let clip_resp: Value = serde_json::from_str(&take_c_string(capstudio_engine_execute_json(
            handle,
            add_clip_c.as_ptr(),
        )))
        .unwrap();
        assert_eq!(clip_resp["ok"], true);
        assert_eq!(clip_resp["rev"], 2);
        assert_eq!(clip_resp["clip_count"], 1);
        assert_eq!(
            clip_resp["snapshot"]["clips"]["c1"]["asset_ref"],
            "media://intro.mp4"
        );

        let undo_c = CString::new(serde_json::to_string(&TimelineCommand::Undo).unwrap()).unwrap();
        let undo_resp: Value = serde_json::from_str(&take_c_string(capstudio_engine_execute_json(
            handle,
            undo_c.as_ptr(),
        )))
        .unwrap();
        assert_eq!(undo_resp["ok"], true);
        assert_eq!(undo_resp["rev"], 3);
        assert_eq!(undo_resp["clip_count"], 0);

        let redo_c = CString::new(serde_json::to_string(&TimelineCommand::Redo).unwrap()).unwrap();
        let redo_resp: Value = serde_json::from_str(&take_c_string(capstudio_engine_execute_json(
            handle,
            redo_c.as_ptr(),
        )))
        .unwrap();
        assert_eq!(redo_resp["ok"], true);
        assert_eq!(redo_resp["rev"], 4);
        assert_eq!(redo_resp["clip_count"], 1);

        let stored = (*handle).store().load_project("active-session").unwrap();
        assert_eq!(stored.updated_at_epoch_ms, 4);
        assert_eq!(stored.timeline_payload["clips"]["c1"]["track_id"], "v1");

        capstudio_engine_free(handle);
    }
}

#[test]
fn c_abi_providers_json_and_secret_redaction_work_end_to_end() {
    unsafe {
        let providers_val: Value =
            serde_json::from_str(&take_c_string(capstudio_providers_json())).unwrap();
        assert_eq!(providers_val["ok"], true);
        let providers = providers_val["providers"]
            .as_array()
            .expect("providers array");
        assert!(providers.len() >= 2);
        let ids: Vec<&str> = providers
            .iter()
            .filter_map(|p| p["id"].as_str())
            .collect();
        assert!(ids.contains(&"openrouter"));
        assert!(ids.contains(&"local-openai"));

        let unix_sample = [ "/", "home", "/alice/project.capstudio" ].concat();
        let win_sample = [ "C:\\", "Users", "\\bob\\clip.mp4" ].concat();
        let sensitive = CString::new(format!(
            "Error at {unix_sample} and {win_sample} Authorization: Bearer tok_secret_99              API_KEY=sk-or-v1-livekey123 contact alice@example.com"
        ))
        .unwrap();
        let redacted = take_c_string(capstudio_redact_text(sensitive.as_ptr()));
        assert!(!redacted.contains(&unix_sample));
        assert!(!redacted.contains(&win_sample));
        assert!(!redacted.contains("tok_secret_99"));
        assert!(!redacted.contains("sk-or-v1-livekey123"));
        assert!(!redacted.contains("alice@example.com"));
        assert!(redacted.contains("[REDACTED]"));
        assert!(redacted.contains("[REDACTED_EMAIL]"));
    }
}
