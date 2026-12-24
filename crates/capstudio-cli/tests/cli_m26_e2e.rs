// SPDX-License-Identifier: Apache-2.0

//! E2E CLI integration tests for M26.7 (`color-wheels`, `telea-inpaint`,
//! `audio-restore`, `tempo-map`, `imf-validate`).

use std::fs;
use std::process::Command;

use serde_json::Value;

fn cli_bin() -> &'static str {
    env!("CARGO_BIN_EXE_capstudio-cli")
}

#[test]
fn cli_m26_all_five_subcommands_succeed_with_json() {
    // 1. color-wheels
    let cw = Command::new(cli_bin())
        .args(["color-wheels", "--json", "--kelvin", "5600", "--method", "cat16", "--contrast", "1.1"])
        .output()
        .expect("run color-wheels");
    assert!(cw.status.success(), "stderr: {}", String::from_utf8_lossy(&cw.stderr));
    let cwv: Value = serde_json::from_slice(&cw.stdout).expect("cw json");
    assert_eq!(cwv["ok"], true);
    assert_eq!(cwv["wgsl_validated"], true);
    assert_eq!(cwv["method"], "cat16");
    assert_eq!(cwv["is_identity"], false);

    // 2. telea-inpaint
    let ti = Command::new(cli_bin())
        .args(["telea-inpaint", "--json", "--radius", "5", "--dilate", "0"])
        .output()
        .expect("run telea-inpaint");
    assert!(ti.status.success(), "stderr: {}", String::from_utf8_lossy(&ti.stderr));
    let tiv: Value = serde_json::from_slice(&ti.stdout).expect("ti json");
    assert_eq!(tiv["ok"], true);
    assert_eq!(tiv["unmasked_bit_exact"], true);
    assert!(tiv["inpainted_pixels"].as_u64().unwrap_or(0) > 0);

    // 3. audio-restore
    let ar = Command::new(cli_bin())
        .args(["audio-restore", "--json", "--hum-hz", "50", "--harmonics", "4", "--sr", "48000"])
        .output()
        .expect("run audio-restore");
    assert!(ar.status.success(), "stderr: {}", String::from_utf8_lossy(&ar.stderr));
    let arv: Value = serde_json::from_slice(&ar.stdout).expect("ar json");
    assert_eq!(arv["ok"], true);
    assert_eq!(arv["all_finite"], true);
    assert_eq!(arv["notches_applied"], 4);

    // 4. tempo-map
    let tm = Command::new(cli_bin())
        .args(["tempo-map", "--json", "--bpm", "120", "--curve", "linear", "--division", "beat"])
        .output()
        .expect("run tempo-map");
    assert!(tm.status.success(), "stderr: {}", String::from_utf8_lossy(&tm.stderr));
    let tmv: Value = serde_json::from_slice(&tm.stdout).expect("tm json");
    assert_eq!(tmv["ok"], true);
    assert!(tmv["ticks"].as_i64().unwrap_or(0) > 0);

    // 5. imf-validate (built-in demo 3-doc package with SHA-256 verification)
    let imf = Command::new(cli_bin())
        .args(["imf-validate", "--json"])
        .output()
        .expect("run imf-validate");
    assert!(imf.status.success(), "stderr: {}", String::from_utf8_lossy(&imf.stderr));
    let imfv: Value = serde_json::from_slice(&imf.stdout).expect("imf json");
    assert_eq!(imfv["ok"], true);
    assert_eq!(imfv["valid"], true);
    assert_eq!(imfv["issue_count"], 0);
}

#[test]
fn cli_m26_negative_guards_fail_closed() {
    let bad_cw = Command::new(cli_bin())
        .args(["color-wheels", "--kelvin", "100"])
        .output()
        .expect("run color-wheels invalid kelvin");
    assert!(!bad_cw.status.success());

    let bad_ti = Command::new(cli_bin())
        .args(["telea-inpaint", "--radius", "0"])
        .output()
        .expect("run telea-inpaint invalid radius");
    assert!(!bad_ti.status.success());

    let bad_ar = Command::new(cli_bin())
        .args(["audio-restore", "--sr", "1000"])
        .output()
        .expect("run audio-restore invalid sr");
    assert!(!bad_ar.status.success());

    let bad_tm = Command::new(cli_bin())
        .args(["tempo-map", "--bpm", "5"])
        .output()
        .expect("run tempo-map invalid bpm");
    assert!(!bad_tm.status.success());

    let bad_imf_traversal = Command::new(cli_bin())
        .args(["imf-validate", "--assetmap", "../escape.xml", "--pkl", "p.xml", "--cpl", "c.xml"])
        .output()
        .expect("run imf-validate traversal");
    assert!(!bad_imf_traversal.status.success());

    // XXE injection rejected fail-closed
    let dir = std::env::temp_dir();
    let ap = dir.join("capstudio_m26_xxe_am.xml");
    let pp = dir.join("capstudio_m26_xxe_pkl.xml");
    let cp = dir.join("capstudio_m26_xxe_cpl.xml");
    let xxe = "<!DOCTYPE AssetMap [<!ENTITY xxe SYSTEM \"file:///etc/passwd\">]><AssetMap/>";
    fs::write(&ap, xxe).expect("write am");
    fs::write(&pp, "<PackingList/>").expect("write pkl");
    fs::write(&cp, "<CompositionPlaylist/>").expect("write cpl");
    let xxe_out = Command::new(cli_bin())
        .args([
            "imf-validate",
            "--assetmap", ap.to_str().expect("utf8"),
            "--pkl", pp.to_str().expect("utf8"),
            "--cpl", cp.to_str().expect("utf8"),
        ])
        .output()
        .expect("run imf-validate xxe");
    let _ = fs::remove_file(&ap);
    let _ = fs::remove_file(&pp);
    let _ = fs::remove_file(&cp);
    assert!(!xxe_out.status.success());
}
