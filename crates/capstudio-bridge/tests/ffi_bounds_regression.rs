// SPDX-License-Identifier: Apache-2.0

use std::ffi::{CStr, CString};

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::ffi_media::capstudio_probe_mp4_json;
use capstudio_bridge::ffi_nextgen_diarized_index::capstudio_realtime_diarized_index_json;
use capstudio_bridge::ffi_preview::capstudio_extract_waveform_peaks_json;

#[test]
fn ffi_rejects_oversized_paths_and_overflowing_ram_fields() {
    // Negative 1: > 4096-byte path rejected before UTF-8/disk access.
    let long_path = CString::new("a".repeat(5000)).expect("valid cstr");
    // SAFETY: `long_path` is a valid NUL-terminated CString; returned pointer freed below.
    let probe_ptr = unsafe { capstudio_probe_mp4_json(long_path.as_ptr()) };
    assert!(!probe_ptr.is_null());
    // SAFETY: `probe_ptr` was allocated by `capstudio_probe_mp4_json`.
    let probe_str = unsafe { CStr::from_ptr(probe_ptr) }
        .to_str()
        .expect("utf8")
        .to_owned();
    // SAFETY: Pointer returned by FFI freed once.
    unsafe { capstudio_string_free(probe_ptr) };
    assert!(probe_str.contains("4096-byte"));

    // Negative 2: > 4096-byte audio path rejected in waveform extractor.
    // SAFETY: `long_path` is a valid NUL-terminated CString; returned pointer freed below.
    let wave_ptr = unsafe { capstudio_extract_waveform_peaks_json(long_path.as_ptr(), 32) };
    assert!(!wave_ptr.is_null());
    // SAFETY: `wave_ptr` was allocated by `capstudio_extract_waveform_peaks_json`.
    let wave_str = unsafe { CStr::from_ptr(wave_ptr) }
        .to_str()
        .expect("utf8")
        .to_owned();
    // SAFETY: Pointer returned by FFI freed once.
    unsafe { capstudio_string_free(wave_ptr) };
    assert!(wave_str.contains("4096-byte"));

    // Negative 3: overflowing estimated_ram_mib fails closed instead of falling back to 118.
    let bad_json =
        CString::new(r#"{"media_id":"clip_1","estimated_ram_mib":9999999999999}"#).expect("cstr");
    // SAFETY: `bad_json` is a valid NUL-terminated CString; returned pointer freed below.
    let diar_ptr = unsafe { capstudio_realtime_diarized_index_json(bad_json.as_ptr()) };
    assert!(!diar_ptr.is_null());
    // SAFETY: `diar_ptr` was allocated by `capstudio_realtime_diarized_index_json`.
    let diar_str = unsafe { CStr::from_ptr(diar_ptr) }
        .to_str()
        .expect("utf8")
        .to_owned();
    // SAFETY: Pointer returned by FFI freed once.
    unsafe { capstudio_string_free(diar_ptr) };
    assert!(diar_str.contains("\"ok\":false"));
}
