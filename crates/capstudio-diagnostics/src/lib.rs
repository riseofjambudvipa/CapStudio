// SPDX-License-Identifier: Apache-2.0

//! ADR-004 opt-in anonymous diagnostics, secret/PII redaction, and pre-filled GitHub Issue
//! URL export (strictly zero silent telemetry).

pub mod error;
pub mod github_issue;
pub mod redactor;
pub mod report_builder;

pub use error::{DiagnosticsError, DiagnosticsResult};
pub use github_issue::{
    MAX_GITHUB_ISSUE_URL_LEN, build_prefilled_github_issue_url, percent_encode_query,
};
pub use redactor::{DiagnosticRedactor, RedactionAudit};
pub use report_builder::{AnonymousBugReport, AnonymousEnvironmentInfo, BugReportBuilder};

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_env() -> AnonymousEnvironmentInfo {
        AnonymousEnvironmentInfo {
            app_version: "0.1.0".to_owned(),
            os_family: "linux".to_owned(),
            cpu_arch: "x86_64".to_owned(),
            gpu_backend: "vulkan".to_owned(),
            viewport_bucket: "1920x1080".to_owned(),
        }
    }

    #[test]
    fn redactor_scrubs_api_keys_bearer_emails_paths_and_project_titles() {
        let redactor = DiagnosticRedactor::new().with_sensitive_phrase("Secret Launch Video");
        let raw = "Project Secret Launch Video failed at /home/alice/clips/a.mp4 and C:\\Users\\alice\\b.mp4 \
                   Authorization: Bearer tok_999 API_KEY=sk-or-v1-abc123 email alice@example.com";

        let audit = redactor.redact(raw);
        assert!(audit.redaction_count >= 6);
        assert!(!audit.redacted_text.contains("Secret Launch Video"));
        assert!(!audit.redacted_text.contains("/home/alice/clips/a.mp4"));
        assert!(!audit.redacted_text.contains("C:\\Users\\alice\\b.mp4"));
        assert!(!audit.redacted_text.contains("tok_999"));
        assert!(!audit.redacted_text.contains("sk-or-v1-abc123"));
        assert!(!audit.redacted_text.contains("alice@example.com"));
        assert!(audit.redacted_text.contains("[REDACTED_PROJECT]"));
        assert!(audit.redacted_text.contains("[REDACTED_EMAIL]"));
        assert!(audit.redacted_text.contains("API_KEY=[REDACTED]"));
    }

    #[test]
    fn bug_report_enforces_adr004_opt_in_consent_before_json_or_markdown_export() {
        let redactor = DiagnosticRedactor::new();
        let mut preview = BugReportBuilder::new(sample_env(), redactor)
            .with_subsystem("render")
            .with_title("Export stalled on frame 420")
            .with_summary("Failed reading /Users/bob/project.capstudio with key ghp_secret123")
            .push_log_line("WARN token=github_pat_xyz987")
            .build_preview()
            .expect("preview builds");

        // Negative: zero silent telemetry — unconsented report MUST NOT export.
        assert!(!preview.user_reviewed_and_consented);
        assert!(matches!(
            preview.export_redacted_json(),
            Err(DiagnosticsError::ConsentRequired)
        ));
        assert!(matches!(
            preview.render_markdown_body(),
            Err(DiagnosticsError::ConsentRequired)
        ));

        // Positive: after explicit user opt-in, exports succeed with zero leaked secrets.
        preview.mark_user_consented();
        let json = preview.export_redacted_json().expect("json export");
        assert!(!json.contains("ghp_secret123"));
        assert!(!json.contains("github_pat_xyz987"));
        assert!(!json.contains("/Users/bob/project.capstudio"));
        assert!(json.contains("[REDACTED]"));
    }

    #[test]
    fn github_issue_url_respects_length_cap_and_rejects_invalid_slugs() {
        let mut report = BugReportBuilder::new(sample_env(), DiagnosticRedactor::new())
            .with_title("Audio sync drift test")
            .with_summary("Synthetic summary")
            .push_log_line("A".repeat(10_000))
            .build_preview()
            .expect("preview builds");

        // Negative: unconsented report rejected even with valid slug.
        assert!(matches!(
            build_prefilled_github_issue_url("capstudio-org/capstudio", &report, &["bug"]),
            Err(DiagnosticsError::ConsentRequired)
        ));

        report.mark_user_consented();

        // Negative: invalid repository slugs rejected (path traversal / injection).
        assert!(matches!(
            build_prefilled_github_issue_url("capstudio-org/../evil", &report, &["bug"]),
            Err(DiagnosticsError::InvalidRepositorySlug { .. })
        ));
        assert!(matches!(
            build_prefilled_github_issue_url("only-one-segment", &report, &["bug"]),
            Err(DiagnosticsError::InvalidRepositorySlug { .. })
        ));

        // Positive: oversized log body is cleanly truncated within MAX_GITHUB_ISSUE_URL_LEN.
        let url = build_prefilled_github_issue_url(
            "capstudio-org/capstudio",
            &report,
            &["bug", "diagnostics"],
        )
        .expect("url builds");
        assert!(url.starts_with("https://github.com/capstudio-org/capstudio/issues/new?title="));
        assert!(url.len() <= MAX_GITHUB_ISSUE_URL_LEN);
        assert!(url.contains("Truncated"));
    }
}
