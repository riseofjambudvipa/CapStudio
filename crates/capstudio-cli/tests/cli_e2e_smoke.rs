// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use std::env;
use std::fs;
use std::process::{self, Command};

use serde_json::Value;

fn run_cli(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_capstudio-cli"))
        .args(args)
        .env_remove("CAPSTUDIO_C2PA_SEED_HEX")
        .output()
        .expect("failed to execute compiled capstudio-cli binary")
}

fn run_cli_with_env(args: &[&str], key: &str, val: &str) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_capstudio-cli"))
        .args(args)
        .env(key, val)
        .output()
        .expect("failed to execute compiled capstudio-cli binary")
}

#[test]
fn cli_info_demo_tx_and_providers_e2e_smoke_succeed() {
    // 1. info
    let info_out = run_cli(&["info"]);
    assert!(info_out.status.success(), "info exited non-zero");
    let info_json: Value =
        serde_json::from_slice(&info_out.stdout).expect("info must emit valid JSON");
    assert_eq!(info_json["name"], "CapStudio");
    assert_eq!(info_json["version"], "0.1.0");
    assert_eq!(info_json["license"], "Apache-2.0");
    assert_eq!(info_json["api_schema_version"], 1);

    // 2. demo-tx
    let tx_out = run_cli(&["demo-tx"]);
    assert!(tx_out.status.success(), "demo-tx exited non-zero");
    let tx_json: Value =
        serde_json::from_slice(&tx_out.stdout).expect("demo-tx must emit valid JSON");
    assert_eq!(tx_json["clip_count"], 1);
    assert_eq!(tx_json["committed_rev"], 2);
    assert_eq!(tx_json["undone_rev"], 3);
    assert_eq!(tx_json["redone_rev"], 4);

    // 3. providers
    let prov_out = run_cli(&["providers"]);
    assert!(prov_out.status.success(), "providers exited non-zero");
    let prov_json: Value =
        serde_json::from_slice(&prov_out.stdout).expect("providers must emit valid JSON");
    let arr = prov_json.as_array().expect("providers must be a JSON array");
    assert_eq!(arr.len(), 2);
    assert!(
        arr.iter()
            .any(|p| p["id"] == "local-openai" && p["supports_free_tier"] == true)
    );
    assert!(
        arr.iter()
            .any(|p| p["id"] == "openrouter" && p["requires_cloud_redaction"] == true)
    );
}

#[test]
fn cli_help_and_version_flags_succeed_and_stay_locked_at_0_1_0() {
    let help_out = run_cli(&["--help"]);
    assert!(help_out.status.success(), "--help exited non-zero");
    let help_text = String::from_utf8(help_out.stdout).expect("help output must be UTF-8");
    assert!(help_text.contains("capstudio-cli 0.1.0"));
    assert!(help_text.contains("demo-tx"));
    assert!(help_text.contains("providers"));
    assert!(help_text.contains("export-sample"));
    assert!(help_text.contains("probe"));
    assert!(help_text.contains("c2pa-sign"));
    assert!(help_text.contains("c2pa-verify"));

    let ver_out = run_cli(&["--version"]);
    assert!(ver_out.status.success(), "--version exited non-zero");
    let ver_text = String::from_utf8(ver_out.stdout).expect("version output must be UTF-8");
    assert_eq!(ver_text.trim(), "capstudio-cli 0.1.0");
}

#[test]
fn cli_export_sample_and_probe_roundtrip_e2e_succeeds() {
    let out_path = env::temp_dir().join(format!(
        "capstudio_cli_e2e_sample_{}.mp4",
        process::id()
    ));
    let out_str = out_path.to_str().expect("temp path must be UTF-8");

    let export_out = run_cli(&["export-sample", out_str]);
    assert!(
        export_out.status.success(),
        "export-sample failed: {}",
        String::from_utf8_lossy(&export_out.stderr)
    );
    let export_json: Value =
        serde_json::from_slice(&export_out.stdout).expect("export-sample must emit valid JSON");
    assert_eq!(export_json["video_frames"], 30);
    assert_eq!(export_json["audio_packets"], 50);
    assert_eq!(export_json["video_codec"], "av01");
    assert_eq!(export_json["audio_codec"], "Opus");
    let bytes_written = export_json["bytes_written"]
        .as_u64()
        .expect("bytes_written must be u64");
    assert!(bytes_written > 100, "exported MP4 must be non-empty");

    let probe_out = run_cli(&["probe", out_str]);
    assert!(
        probe_out.status.success(),
        "probe failed: {}",
        String::from_utf8_lossy(&probe_out.stderr)
    );
    let probe_json: Value =
        serde_json::from_slice(&probe_out.stdout).expect("probe must emit valid JSON");
    assert_eq!(probe_json["file_size_bytes"], bytes_written);
    assert_eq!(probe_json["has_ftyp"], true);
    assert_eq!(probe_json["has_moov"], true);
    assert_eq!(probe_json["has_mdat"], true);
    assert_eq!(probe_json["codec"], "av01");
    assert_eq!(probe_json["audio_codec"], "Opus");
    assert_eq!(probe_json["frame_count"], 30);
    assert_eq!(probe_json["tracks"].as_array().map(Vec::len), Some(2));

    let _ = fs::remove_file(&out_path);
}

#[test]
fn cli_c2pa_sign_and_verify_roundtrip_and_tamper_detection_succeed() {
    let pid = process::id();
    let raw_path = env::temp_dir().join(format!("capstudio_cli_c2pa_raw_{pid}.mp4"));
    let signed_path = env::temp_dir().join(format!("capstudio_cli_c2pa_signed_{pid}.mp4"));
    let tampered_path = env::temp_dir().join(format!("capstudio_cli_c2pa_tampered_{pid}.mp4"));
    let raw_str = raw_path.to_str().expect("temp path UTF-8");
    let signed_str = signed_path.to_str().expect("temp path UTF-8");
    let tampered_str = tampered_path.to_str().expect("temp path UTF-8");

    assert!(run_cli(&["export-sample", raw_str]).status.success());

    // Unsigned MP4 must fail c2pa-verify fail-closed.
    assert!(
        !run_cli(&["c2pa-verify", raw_str]).status.success(),
        "unsigned MP4 must fail c2pa-verify"
    );

    // Sign with explicit 32-byte hex seed via env var (ephemeral_dev_key = false).
    let custom_seed = "42".repeat(32);
    let sign_out = run_cli_with_env(
        &["c2pa-sign", raw_str, signed_str],
        "CAPSTUDIO_C2PA_SEED_HEX",
        &custom_seed,
    );
    assert!(
        sign_out.status.success(),
        "c2pa-sign failed: {}",
        String::from_utf8_lossy(&sign_out.stderr)
    );
    let sign_json: Value =
        serde_json::from_slice(&sign_out.stdout).expect("c2pa-sign must emit valid JSON");
    assert_eq!(sign_json["spec_version"], "2.5");
    assert_eq!(sign_json["signature_alg"], "Ed25519");
    assert_eq!(sign_json["ephemeral_dev_key"], false);
    assert_eq!(sign_json["ai_training_opt_out"], true);
    assert!(
        !String::from_utf8_lossy(&sign_out.stdout).contains(&custom_seed),
        "seed must never be echoed in stdout"
    );

    // Verify signed MP4 passes hard-binding hash and Ed25519 signature check.
    let verify_out = run_cli(&["c2pa-verify", signed_str]);
    assert!(
        verify_out.status.success(),
        "c2pa-verify failed: {}",
        String::from_utf8_lossy(&verify_out.stderr)
    );
    let verify_json: Value =
        serde_json::from_slice(&verify_out.stdout).expect("c2pa-verify must emit valid JSON");
    assert_eq!(verify_json["valid"], true);
    assert_eq!(verify_json["spec_version"], "2.5");
    assert_eq!(verify_json["is_synthetic_media"], false);
    assert_eq!(
        verify_json["signer_key_fingerprint"].as_str().map(str::len),
        Some(16)
    );
    assert!(
        verify_json["hashed_box_count"].as_u64().unwrap_or(0) >= 3,
        "must hash ftyp, moov, mdat boxes"
    );

    // Flip 1 byte in mdat payload (near end of file) -> c2pa-verify must fail closed.
    let mut tampered = fs::read(&signed_path).expect("signed MP4 must exist");
    let last_idx = tampered.len() - 1;
    tampered[last_idx] ^= 0x01;
    fs::write(&tampered_path, &tampered).expect("write tampered MP4");
    assert!(
        !run_cli(&["c2pa-verify", tampered_str]).status.success(),
        "tampered MP4 must fail c2pa-verify"
    );

    // Verify dev-key fallback emits warning to stderr while keeping stdout JSON clean.
    let dev_signed_path = env::temp_dir().join(format!("capstudio_cli_c2pa_dev_{pid}.mp4"));
    let dev_signed_str = dev_signed_path.to_str().expect("temp path UTF-8");
    let dev_sign_out = run_cli(&["c2pa-sign", raw_str, dev_signed_str]);
    assert!(dev_sign_out.status.success());
    let dev_stderr = String::from_utf8_lossy(&dev_sign_out.stderr);
    assert!(
        dev_stderr.contains("WARNING: using static development C2PA key"),
        "expected dev-key warning on stderr, got: {dev_stderr}"
    );
    let dev_sign_json: Value =
        serde_json::from_slice(&dev_sign_out.stdout).expect("dev c2pa-sign must emit valid JSON");
    assert_eq!(dev_sign_json["ephemeral_dev_key"], true);

    let _ = fs::remove_file(&raw_path);
    let _ = fs::remove_file(&signed_path);
    let _ = fs::remove_file(&tampered_path);
    let _ = fs::remove_file(&dev_signed_path);
}

#[test]
fn cli_export_sample_probe_and_c2pa_fail_closed_on_invalid_inputs() {
    assert!(!run_cli(&["export-sample"]).status.success());
    assert!(!run_cli(&["export-sample", "../escape.mp4"]).status.success());
    assert!(!run_cli(&["export-sample", "invalid.mkv"]).status.success());

    assert!(!run_cli(&["probe"]).status.success());
    assert!(!run_cli(&["probe", "../escape.mp4"]).status.success());
    assert!(
        !run_cli(&["probe", "nonexistent_capstudio_clip_99999.mp4"])
            .status
            .success()
    );

    assert!(!run_cli(&["c2pa-sign"]).status.success());
    assert!(!run_cli(&["c2pa-sign", "only_one.mp4"]).status.success());
    assert!(!run_cli(&["c2pa-sign", "same.mp4", "same.mp4"]).status.success());
    assert!(!run_cli(&["c2pa-sign", "../a.mp4", "b.mp4"]).status.success());
    assert!(!run_cli(&["c2pa-sign", "a.mp4", "b.mkv"]).status.success());
    assert!(
        !run_cli_with_env(
            &["c2pa-sign", "nonexistent.mp4", "out.mp4"],
            "CAPSTUDIO_C2PA_SEED_HEX",
            "not-valid-hex"
        )
        .status
        .success()
    );

    assert!(!run_cli(&["c2pa-verify"]).status.success());
    assert!(!run_cli(&["c2pa-verify", "../escape.mp4"]).status.success());
    assert!(
        !run_cli(&["c2pa-verify", "nonexistent_capstudio_clip_99999.mp4"])
            .status
            .success()
    );
}

#[test]
fn cli_rejects_unknown_subcommand_with_nonzero_exit() {
    let bad_out = run_cli(&["nonexistent-subcommand"]);
    assert!(!bad_out.status.success());

    let bad_flag = run_cli(&["--unknown-flag"]);
    assert!(!bad_flag.status.success());
}

#[test]
fn cli_c2pa_sign_require_prod_key_fails_closed_without_seed() {
    let pid = process::id();
    let raw_path = env::temp_dir().join(format!("capstudio_cli_c2pa_reqprod_raw_{pid}.mp4"));
    let out_path = env::temp_dir().join(format!("capstudio_cli_c2pa_reqprod_out_{pid}.mp4"));
    let raw_str = raw_path.to_str().expect("temp path UTF-8");
    let out_str = out_path.to_str().expect("temp path UTF-8");

    assert!(run_cli(&["export-sample", raw_str]).status.success());

    // 1. Flag --require-prod-key without CAPSTUDIO_C2PA_SEED_HEX must fail closed.
    let flag_out = run_cli(&["c2pa-sign", "--require-prod-key", raw_str, out_str]);
    assert!(
        !flag_out.status.success(),
        "--require-prod-key without CAPSTUDIO_C2PA_SEED_HEX must fail"
    );
    let flag_err = String::from_utf8_lossy(&flag_out.stderr);
    assert!(
        flag_err.contains("CAPSTUDIO_C2PA_SEED_HEX"),
        "expected env var hint in stderr, got: {flag_err}"
    );
    assert!(!out_path.exists(), "output file must not be created on fail-closed exit");

    // 2. Env var CAPSTUDIO_C2PA_REQUIRE_PROD_KEY=1 without seed must also fail closed.
    let env_out = Command::new(env!("CARGO_BIN_EXE_capstudio-cli"))
        .args(["c2pa-sign", raw_str, out_str])
        .env_remove("CAPSTUDIO_C2PA_SEED_HEX")
        .env("CAPSTUDIO_C2PA_REQUIRE_PROD_KEY", "1")
        .output()
        .expect("failed to execute capstudio-cli");
    assert!(
        !env_out.status.success(),
        "CAPSTUDIO_C2PA_REQUIRE_PROD_KEY=1 without seed must fail"
    );
    assert!(!out_path.exists(), "output file must not be created on fail-closed exit");

    // 3. With CAPSTUDIO_C2PA_SEED_HEX set, --require-prod-key succeeds.
    let seed = "ab".repeat(32);
    let ok_out = run_cli_with_env(
        &["c2pa-sign", "--require-prod-key", raw_str, out_str],
        "CAPSTUDIO_C2PA_SEED_HEX",
        &seed,
    );
    assert!(
        ok_out.status.success(),
        "--require-prod-key with valid seed must succeed: {}",
        String::from_utf8_lossy(&ok_out.stderr)
    );
    let ok_json: Value = serde_json::from_slice(&ok_out.stdout).expect("valid JSON output");
    assert_eq!(ok_json["ephemeral_dev_key"], false);

    let _ = fs::remove_file(&raw_path);
    let _ = fs::remove_file(&out_path);
}
