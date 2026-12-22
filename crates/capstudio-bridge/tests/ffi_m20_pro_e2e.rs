// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! End-to-end positive and fail-closed negative tests for the 5 Milestone 20.6
//! C-ABI FFI exports in `capstudio_bridge::ffi_m20_pro`.

use std::f32::consts::TAU;
use std::ffi::{CStr, CString, c_char};
use std::ptr;

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::ffi_contract::MAX_FFI_PAYLOAD_BYTES;
use capstudio_bridge::ffi_m20_pro::{
    capstudio_audio_spatial_binaural_json, capstudio_camera_idt_lut_preview_json,
    capstudio_compound_clip_eval_json, capstudio_render_parallax_25d_json,
    capstudio_vfx_scene_cut_detect_json,
};
use serde_json::{Value, json};

fn cstr(s: &str) -> CString {
    CString::new(s).expect("test JSON must not contain NUL")
}

fn take_json(ptr_out: *mut c_char) -> Value {
    assert!(!ptr_out.is_null(), "FFI returned null pointer");
    let raw = unsafe { CStr::from_ptr(ptr_out) }.to_str().expect("valid UTF-8").to_owned();
    unsafe { capstudio_string_free(ptr_out) };
    serde_json::from_str(&raw).expect("valid JSON")
}

fn assert_err(val: &Value, ctx: &str) {
    assert_eq!(val["ok"], false, "{ctx}: expected ok=false, got {val}");
    assert!(!val["error"].as_str().unwrap_or_default().is_empty(), "{ctx}: empty error: {val}");
}

#[test]
fn m20_all_five_symbols_fail_closed_on_null_utf8_malformed_empty_and_oversized() {
    let bad_utf8: [u8; 3] = [0xFF, 0xFE, 0x00];
    let bad_utf8_ptr = bad_utf8.as_ptr().cast::<c_char>();
    let bad_json = cstr("{not_valid_json");
    let empty_json = cstr("   ");
    let oversized = cstr(&"a".repeat(MAX_FFI_PAYLOAD_BYTES + 1));

    let exports: [(&str, unsafe extern "C" fn(*const c_char) -> *mut c_char); 5] = [
        ("capstudio_camera_idt_lut_preview_json", capstudio_camera_idt_lut_preview_json),
        ("capstudio_compound_clip_eval_json", capstudio_compound_clip_eval_json),
        ("capstudio_audio_spatial_binaural_json", capstudio_audio_spatial_binaural_json),
        ("capstudio_vfx_scene_cut_detect_json", capstudio_vfx_scene_cut_detect_json),
        ("capstudio_render_parallax_25d_json", capstudio_render_parallax_25d_json),
    ];

    for (name, func) in exports {
        assert_err(&take_json(unsafe { func(ptr::null()) }), &format!("{name}:null"));
        assert_err(&take_json(unsafe { func(bad_utf8_ptr) }), &format!("{name}:utf8"));
        assert_err(&take_json(unsafe { func(bad_json.as_ptr()) }), &format!("{name}:bad_json"));
        assert_err(&take_json(unsafe { func(empty_json.as_ptr()) }), &format!("{name}:empty"));
        assert_err(&take_json(unsafe { func(oversized.as_ptr()) }), &format!("{name}:oversized"));
    }
}

#[test]
fn camera_idt_lut_preview_positive_and_bounds() {
    let cube_1d = "LUT_1D_SIZE 2\n0 0 0\n1 1 1\n";
    let cube_3d = "LUT_3D_SIZE 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n";
    let ok_req = cstr(
        &json!({
            "width": 8, "height": 8, "use_test_pattern": true,
            "log_profile": "sony_s_log3", "exposure_ev": 0.5, "intensity": 0.8,
            "cube_lut_1d_text": cube_1d, "cube_lut_3d_text": cube_3d
        })
        .to_string(),
    );
    let ok = take_json(unsafe { capstudio_camera_idt_lut_preview_json(ok_req.as_ptr()) });
    assert_eq!(ok["ok"], true, "{ok}");
    assert_eq!(ok["data"]["wgsl_validated"], true);
    assert_eq!(ok["data"]["has_1d_shaper"], true);
    assert_eq!(ok["data"]["has_3d_lut"], true);
    assert_eq!(ok["data"]["output_rgba_len"], 8 * 8 * 4);

    let bad_ev = cstr(
        &json!({"width": 4, "height": 4, "use_test_pattern": true, "exposure_ev": 99.0}).to_string(),
    );
    assert_err(
        &take_json(unsafe { capstudio_camera_idt_lut_preview_json(bad_ev.as_ptr()) }),
        "camera_idt:bad_ev",
    );

    let too_big = cstr(&json!({"width": 512, "height": 512, "use_test_pattern": true}).to_string());
    assert_err(
        &take_json(unsafe { capstudio_camera_idt_lut_preview_json(too_big.as_ptr()) }),
        "camera_idt:too_big",
    );
}

#[test]
fn compound_clip_eval_positive_and_cycle_rejection() {
    let ok_req = cstr(
        &json!({
            "root_id": "outer",
            "defs": [
                {
                    "id": "inner",
                    "label": "Inner Seq",
                    "internal_tracks": [{"id": "v1", "name": "V1", "kind": "Video"}],
                    "internal_clips": [{
                        "id": "c1", "track_id": "v1", "asset_ref": "a1",
                        "start": {"num": 0, "den": 1}, "source_in": {"num": 0, "den": 1},
                        "duration": {"num": 2, "den": 1}, "effects": []
                    }],
                    "child_compound_refs": []
                },
                {
                    "id": "outer",
                    "label": "Outer Seq",
                    "internal_tracks": [{"id": "v1", "name": "V1", "kind": "Video"}],
                    "internal_clips": [],
                    "child_compound_refs": [{
                        "id": "r1", "compound_id": "inner", "track_id": "v1",
                        "start": {"num": 1, "den": 1}, "source_in": {"num": 0, "den": 1},
                        "duration": {"num": 2, "den": 1}
                    }]
                }
            ]
        })
        .to_string(),
    );
    let ok = take_json(unsafe { capstudio_compound_clip_eval_json(ok_req.as_ptr()) });
    assert_eq!(ok["ok"], true, "{ok}");
    assert_eq!(ok["data"]["flattened_count"], 1);
    assert_eq!(ok["data"]["flattened"][0]["source_clip_id"], "c1");
    assert_eq!(ok["data"]["flattened"][0]["timeline_start"], json!({"num": 1, "den": 1}));

    let cycle_req = cstr(
        &json!({
            "root_id": "a",
            "defs": [{
                "id": "a", "label": "Self Cycle", "internal_tracks": [], "internal_clips": [],
                "child_compound_refs": [{
                    "id": "self", "compound_id": "a", "track_id": "v1",
                    "start": {"num": 0, "den": 1}, "source_in": {"num": 0, "den": 1},
                    "duration": {"num": 1, "den": 1}
                }]
            }]
        })
        .to_string(),
    );
    assert_err(
        &take_json(unsafe { capstudio_compound_clip_eval_json(cycle_req.as_ptr()) }),
        "compound_clip:cycle",
    );
}

#[test]
fn audio_spatial_binaural_positive_and_bounds() {
    let pcm: Vec<f32> = (0..512).map(|i| 0.35 * (TAU * 440.0 * i as f32 / 48_000.0).sin()).collect();
    let ok_req = cstr(
        &json!({
            "samples": pcm,
            "config": {
                "azimuth_deg": 45.0, "elevation_deg": 10.0, "distance_m": 1.5,
                "sample_rate": 48000, "head_radius_m": 0.0875, "enable_pinna_shelf": true
            }
        })
        .to_string(),
    );
    let ok = take_json(unsafe { capstudio_audio_spatial_binaural_json(ok_req.as_ptr()) });
    assert_eq!(ok["ok"], true, "{ok}");
    assert_eq!(ok["data"]["input_frames"], 512);
    assert_eq!(ok["data"]["stereo_sample_count"], 1024);

    let bad_az = cstr(
        &json!({
            "samples": [0.1, -0.1, 0.2],
            "config": {
                "azimuth_deg": 240.0, "elevation_deg": 0.0, "distance_m": 1.0,
                "sample_rate": 48000, "head_radius_m": 0.0875, "enable_pinna_shelf": false
            }
        })
        .to_string(),
    );
    assert_err(
        &take_json(unsafe { capstudio_audio_spatial_binaural_json(bad_az.as_ptr()) }),
        "binaural:bad_azimuth",
    );
}

#[test]
fn vfx_scene_cut_detect_positive_and_bounds() {
    let black = vec![0_u8; 8 * 8 * 4];
    let white = vec![255_u8; 8 * 8 * 4];
    let ok_req = cstr(
        &json!({
            "width": 8, "height": 8,
            "frames_rgba": [black, black, white, white, white]
        })
        .to_string(),
    );
    let ok = take_json(unsafe { capstudio_vfx_scene_cut_detect_json(ok_req.as_ptr()) });
    assert_eq!(ok["ok"], true, "{ok}");
    assert_eq!(ok["data"]["frame_count"], 5);
    assert!(ok["data"]["hard_cut_count"].as_u64().unwrap_or(0) >= 1);

    let too_few = cstr(&json!({"width": 8, "height": 8, "frames_rgba": [black]}).to_string());
    assert_err(
        &take_json(unsafe { capstudio_vfx_scene_cut_detect_json(too_few.as_ptr()) }),
        "scene_cut:too_few",
    );
}

#[test]
fn render_parallax_25d_positive_and_bounds() {
    let ok_req = cstr(
        &json!({
            "out_width": 8, "out_height": 8,
            "camera": {
                "offset_x": 0.1, "offset_y": 0.0, "dolly_z": 0.0,
                "focal_length_mm": 50.0, "focus_distance": 2.0, "aperture_strength": 1.0
            },
            "layers": [
                {"spec": {"layer_id": "bg", "z_depth": 4.0, "opacity": 1.0, "width": 8, "height": 8}, "use_test_pattern": true},
                {"spec": {"layer_id": "culled", "z_depth": 0.01, "opacity": 1.0, "width": 8, "height": 8}, "use_test_pattern": true}
            ]
        })
        .to_string(),
    );
    let ok = take_json(unsafe { capstudio_render_parallax_25d_json(ok_req.as_ptr()) });
    assert_eq!(ok["ok"], true, "{ok}");
    assert_eq!(ok["data"]["wgsl_validated"], true);
    assert_eq!(ok["data"]["layers_composited"], 1);
    assert_eq!(ok["data"]["output_rgba_len"], 8 * 8 * 4);

    let bad_cam = cstr(
        &json!({
            "out_width": 8, "out_height": 8,
            "camera": {
                "offset_x": 0.0, "offset_y": 0.0, "dolly_z": 0.0,
                "focal_length_mm": -10.0, "focus_distance": 2.0, "aperture_strength": 0.0
            },
            "layers": []
        })
        .to_string(),
    );
    assert_err(
        &take_json(unsafe { capstudio_render_parallax_25d_json(bad_cam.as_ptr()) }),
        "parallax:bad_focal",
    );
}
