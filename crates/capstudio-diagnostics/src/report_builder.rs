// SPDX-License-Identifier: Apache-2.0

//! Opt-in anonymous bug report builder and local `.json`/`.txt` bundle exporter (`ADR-004`).

use serde::{Deserialize, Serialize};

use crate::error::{DiagnosticsError, DiagnosticsResult};
use crate::redactor::DiagnosticRedactor;

/// Non-identifying runtime environment snapshot included in an anonymous bug report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnonymousEnvironmentInfo {
    pub app_version: String,
    pub os_family: String,
    pub cpu_arch: String,
    pub gpu_backend: String,
    pub viewport_bucket: String,
}

/// Sanitized, user-reviewable anonymous bug report bundle (zero silent telemetry).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnonymousBugReport {
    pub title: String,
    pub subsystem: String,
    pub environment: AnonymousEnvironmentInfo,
    pub redacted_summary: String,
    pub redacted_logs: Vec<String>,
    pub total_redactions: usize,
    pub user_reviewed_and_consented: bool,
}

impl AnonymousBugReport {
    /// Marks that the user has inspected the redacted payload and explicitly opted in to export.
    pub fn mark_user_consented(&mut self) {
        self.user_reviewed_and_consented = true;
    }

    /// Exports the report as pretty-printed JSON for local saving; requires explicit opt-in consent.
    pub fn export_redacted_json(&self) -> DiagnosticsResult<String> {
        if !self.user_reviewed_and_consented {
            return Err(DiagnosticsError::ConsentRequired);
        }
        serde_json::to_string_pretty(self)
            .map_err(|err| DiagnosticsError::SerializationError(err.to_string()))
    }

    /// Renders a human-readable Markdown/plain-text body suitable for local `.txt` export
    /// or pre-filled GitHub Issue submission; requires explicit opt-in consent.
    pub fn render_markdown_body(&self) -> DiagnosticsResult<String> {
        if !self.user_reviewed_and_consented {
            return Err(DiagnosticsError::ConsentRequired);
        }
        let mut out = String::new();
        out.push_str("### CapStudio Anonymous Diagnostic Report (ADR-004)\n\n");
        out.push_str(&format!("- **Version:** `{}`\n", self.environment.app_version));
        out.push_str(&format!(
            "- **Platform:** `{}` (`{}`)\n",
            self.environment.os_family, self.environment.cpu_arch
        ));
        out.push_str(&format!("- **GPU Backend:** `{}`\n", self.environment.gpu_backend));
        out.push_str(&format!(
            "- **Viewport Bucket:** `{}`\n",
            self.environment.viewport_bucket
        ));
        out.push_str(&format!("- **Subsystem:** `{}`\n", self.subsystem));
        out.push_str(&format!(
            "- **Secrets/PII Redacted Locally:** `{}`\n\n",
            self.total_redactions
        ));
        out.push_str("### Summary\n");
        out.push_str(&self.redacted_summary);
        out.push_str("\n\n### Redacted Logs\n```text\n");
        for line in &self.redacted_logs {
            out.push_str(line);
            out.push('\n');
        }
        out.push_str("```\n");
        Ok(out)
    }
}

/// Builder that runs every user-supplied string and log line through `DiagnosticRedactor`.
#[derive(Debug, Clone)]
pub struct BugReportBuilder {
    redactor: DiagnosticRedactor,
    environment: AnonymousEnvironmentInfo,
    subsystem: String,
    raw_title: String,
    raw_summary: String,
    raw_logs: Vec<String>,
}

impl BugReportBuilder {
    /// Starts a new opt-in bug report builder (consent defaults to `false`).
    #[must_use]
    pub fn new(environment: AnonymousEnvironmentInfo, redactor: DiagnosticRedactor) -> Self {
        Self {
            redactor,
            environment,
            subsystem: "core".to_owned(),
            raw_title: String::new(),
            raw_summary: String::new(),
            raw_logs: Vec::new(),
        }
    }

    /// Sets the target CapStudio subsystem name (e.g., `"render"`, `"timeline"`, `"export"`).
    #[must_use]
    pub fn with_subsystem(mut self, subsystem: impl Into<String>) -> Self {
        self.subsystem = subsystem.into();
        self
    }

    /// Sets the bug report title (will be redacted automatically).
    #[must_use]
    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.raw_title = title.into();
        self
    }

    /// Sets the problem description (will be redacted automatically).
    #[must_use]
    pub fn with_summary(mut self, summary: impl Into<String>) -> Self {
        self.raw_summary = summary.into();
        self
    }

    /// Appends a diagnostic log line to be redacted.
    #[must_use]
    pub fn push_log_line(mut self, line: impl Into<String>) -> Self {
        self.raw_logs.push(line.into());
        self
    }

    /// Builds the redacted preview report (`user_reviewed_and_consented` starts `false`).
    pub fn build_preview(self) -> DiagnosticsResult<AnonymousBugReport> {
        if self.raw_title.trim().is_empty() {
            return Err(DiagnosticsError::EmptyTitle);
        }

        let title_audit = self.redactor.redact(&self.raw_title);
        let summary_audit = self.redactor.redact(&self.raw_summary);
        let subsystem_audit = self.redactor.redact(&self.subsystem);
        let ver_audit = self.redactor.redact(&self.environment.app_version);
        let os_audit = self.redactor.redact(&self.environment.os_family);
        let arch_audit = self.redactor.redact(&self.environment.cpu_arch);
        let gpu_audit = self.redactor.redact(&self.environment.gpu_backend);
        let vp_audit = self.redactor.redact(&self.environment.viewport_bucket);
        let mut total_redactions = title_audit.redaction_count
            + summary_audit.redaction_count
            + subsystem_audit.redaction_count
            + ver_audit.redaction_count
            + os_audit.redaction_count
            + arch_audit.redaction_count
            + gpu_audit.redaction_count
            + vp_audit.redaction_count;

        let mut redacted_logs = Vec::with_capacity(self.raw_logs.len());
        for line in &self.raw_logs {
            let audit = self.redactor.redact(line);
            total_redactions += audit.redaction_count;
            redacted_logs.push(audit.redacted_text);
        }

        Ok(AnonymousBugReport {
            title: title_audit.redacted_text,
            subsystem: subsystem_audit.redacted_text,
            environment: AnonymousEnvironmentInfo {
                app_version: ver_audit.redacted_text,
                os_family: os_audit.redacted_text,
                cpu_arch: arch_audit.redacted_text,
                gpu_backend: gpu_audit.redacted_text,
                viewport_bucket: vp_audit.redacted_text,
            },
            redacted_summary: summary_audit.redacted_text,
            redacted_logs,
            total_redactions,
            user_reviewed_and_consented: false,
        })
    }
}
