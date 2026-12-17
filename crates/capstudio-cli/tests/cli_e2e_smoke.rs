// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use std::process::Command;

use serde_json::Value;

fn run_cli(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_capstudio-cli"))
        .args(args)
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
    assert!(arr.iter().any(|p| p["id"] == "local-openai" && p["supports_free_tier"] == true));
    assert!(arr.iter().any(|p| p["id"] == "openrouter" && p["requires_cloud_redaction"] == true));
}

#[test]
fn cli_help_and_version_flags_succeed_and_stay_locked_at_0_1_0() {
    let help_out = run_cli(&["--help"]);
    assert!(help_out.status.success(), "--help exited non-zero");
    let help_text = String::from_utf8(help_out.stdout).expect("help output must be UTF-8");
    assert!(help_text.contains("capstudio-cli 0.1.0"));
    assert!(help_text.contains("demo-tx"));
    assert!(help_text.contains("providers"));

    let ver_out = run_cli(&["--version"]);
    assert!(ver_out.status.success(), "--version exited non-zero");
    let ver_text = String::from_utf8(ver_out.stdout).expect("version output must be UTF-8");
    assert_eq!(ver_text.trim(), "capstudio-cli 0.1.0");
}

#[test]
fn cli_rejects_unknown_subcommand_with_nonzero_exit() {
    let bad_out = run_cli(&["nonexistent-subcommand"]);
    assert!(!bad_out.status.success());

    let bad_flag = run_cli(&["--unknown-flag"]);
    assert!(!bad_flag.status.success());
}
