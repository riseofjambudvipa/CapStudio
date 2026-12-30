// SPDX-License-Identifier: Apache-2.0

use capstudio_diagnostics::redactor::DiagnosticRedactor;
use capstudio_diagnostics::report_builder::{AnonymousEnvironmentInfo, BugReportBuilder};

#[test]
fn diagnostic_redactor_handles_first_query_param_and_file_localhost_urls() {
    let redactor = DiagnosticRedactor::default();
    let q = redactor.redact("https://api.example.com/run?api_key=sk-first99999&page=2");
    assert!(!q.redacted_text.contains("sk-first99999"));
    assert!(q.redacted_text.contains("api_key=[REDACTED]&page=2"));

    let unix_uri = redactor.redact("opened file://localhost/home/alice/project.cap");
    assert!(!unix_uri.redacted_text.contains("/home/alice"));

    let win_uri = redactor.redact("opened file:///C:/Users/alice/video.mp4");
    assert!(!win_uri.redacted_text.contains("Users/alice"));
}

#[test]
fn bug_report_builder_redacts_subsystem_and_environment_fields() {
    let env = AnonymousEnvironmentInfo {
        app_version: "0.1.0".into(),
        os_family: "linux".into(),
        cpu_arch: "x86_64".into(),
        gpu_backend: "vulkan token=sk-envsecret12345".into(),
        viewport_bucket: "desktop".into(),
    };
    let report = BugReportBuilder::new(env, DiagnosticRedactor::default())
        .with_subsystem("export /home/alice/secret")
        .with_title("Crash in render")
        .with_summary("Clean summary")
        .build_preview()
        .expect("report");
    assert!(!report.subsystem.contains("/home/alice"));
    assert!(!report.environment.gpu_backend.contains("sk-envsecret12345"));
    assert!(report.total_redactions >= 2);
}
