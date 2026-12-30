// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'diagnostics_controller.dart';

/// Responsive ADR-004 opt-in "Send Anonymous Bug Report to GitHub" preview dialog.
/// Zero silent telemetry: users inspect scrubbed logs and explicitly choose
/// whether to open a pre-filled GitHub Issue or save locally as Markdown.
class BugReportPreviewDialog extends StatefulWidget {
  const BugReportPreviewDialog({
    super.key,
    this.controller,
    this.onOpenGitHubUrl,
    this.onSaveLocalMarkdown,
  });

  final DiagnosticsController? controller;
  final ValueChanged<Uri>? onOpenGitHubUrl;
  final ValueChanged<String>? onSaveLocalMarkdown;

  @override
  State<BugReportPreviewDialog> createState() => _BugReportPreviewDialogState();
}

class _BugReportPreviewDialogState extends State<BugReportPreviewDialog> {
  late final DiagnosticsController _controller;
  late final bool _ownsController;
  late final TextEditingController _titleController;
  late final TextEditingController _rawLogsController;
  late final TextEditingController _projectTitleController;

  @override
  void initState() {
    super.initState();
    _ownsController = widget.controller == null;
    _controller = widget.controller ?? DiagnosticsController();
    _titleController = TextEditingController();
    _rawLogsController = TextEditingController();
    _projectTitleController = TextEditingController();
  }

  @override
  void dispose() {
    _titleController.dispose();
    _rawLogsController.dispose();
    _projectTitleController.dispose();
    if (_ownsController) {
      _controller.dispose();
    }
    super.dispose();
  }

  void _handleOpenGitHub() {
    final Uri? url = _controller.buildPrefilledGitHubIssueUrl();
    if (url != null) {
      widget.onOpenGitHubUrl?.call(url);
    }
  }

  void _handleSaveLocal() {
    final String? markdown = _controller.exportLocalMarkdown();
    if (markdown != null) {
      widget.onSaveLocalMarkdown?.call(markdown);
    }
  }

  @override
  Widget build(BuildContext context) {
    final ThemeData theme = Theme.of(context);
    return Scaffold(
      body: SafeArea(
        child: ListenableBuilder(
          listenable: _controller,
          builder: (BuildContext context, _) {
            return SingleChildScrollView(
              padding: const EdgeInsets.all(12),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: <Widget>[
                  Text(
                    'Send Anonymous Bug Report to GitHub',
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                    style: theme.textTheme.titleLarge,
                  ),
                  const SizedBox(height: 4),
                  Text(
                    'Zero silent telemetry (ADR-004): review redacted logs before exporting.',
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                    style: theme.textTheme.bodySmall,
                  ),
                  const SizedBox(height: 12),
                  _buildInputCard(theme),
                  if (_controller.errorMessage != null) ...<Widget>[
                    const SizedBox(height: 10),
                    _buildErrorBanner(theme, _controller.errorMessage!),
                  ],
                  if (_controller.statusMessage != null) ...<Widget>[
                    const SizedBox(height: 10),
                    Text(
                      _controller.statusMessage!,
                      key: const Key('diag_status_text'),
                      maxLines: 2,
                      overflow: TextOverflow.ellipsis,
                      style: theme.textTheme.bodySmall,
                    ),
                  ],
                  if (_controller.draft != null) ...<Widget>[
                    const SizedBox(height: 12),
                    _buildPreviewAndConsentCard(theme, _controller.draft!),
                  ],
                ],
              ),
            );
          },
        ),
      ),
    );
  }

  Widget _buildInputCard(ThemeData theme) {
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            TextField(
              key: const Key('diag_title_field'),
              controller: _titleController,
              decoration: const InputDecoration(
                labelText: 'Bug Summary Title',
                border: OutlineInputBorder(),
                isDense: true,
              ),
            ),
            const SizedBox(height: 8),
            TextField(
              key: const Key('diag_project_title_field'),
              controller: _projectTitleController,
              decoration: const InputDecoration(
                labelText: 'Project Name to Scrub (optional)',
                border: OutlineInputBorder(),
                isDense: true,
              ),
            ),
            const SizedBox(height: 8),
            TextField(
              key: const Key('diag_raw_logs_field'),
              controller: _rawLogsController,
              maxLines: 3,
              decoration: const InputDecoration(
                labelText: 'Diagnostic Log Snippet',
                border: OutlineInputBorder(),
                isDense: true,
              ),
            ),
            const SizedBox(height: 8),
            Align(
              alignment: AlignmentDirectional.centerEnd,
              child: FilledButton(
                key: const Key('diag_preview_btn'),
                onPressed: () {
                  _controller.buildPreview(
                    title: _titleController.text,
                    rawLogs: _rawLogsController.text,
                    projectTitle: _projectTitleController.text,
                  );
                },
                child: const Text(
                  'Generate Redacted Preview',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildErrorBanner(ThemeData theme, String message) {
    return Container(
      key: const Key('diag_error_banner'),
      padding: const EdgeInsets.all(10),
      decoration: BoxDecoration(
        color: theme.colorScheme.error.withValues(alpha: 0.12),
        borderRadius: BorderRadius.circular(8),
      ),
      child: Text(
        message,
        maxLines: 3,
        overflow: TextOverflow.ellipsis,
        style: theme.textTheme.bodySmall?.copyWith(
          color: theme.colorScheme.error,
        ),
      ),
    );
  }

  Widget _buildPreviewAndConsentCard(ThemeData theme, BugReportDraft draft) {
    return Card(
      key: const Key('diag_redacted_preview'),
      child: Padding(
        padding: const EdgeInsets.all(12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            Wrap(
              spacing: 8,
              runSpacing: 6,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: <Widget>[
                Text(
                  'Redacted Preview',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: theme.textTheme.titleMedium,
                ),
                Chip(
                  label: Text(
                    '${draft.redactionCount} scrubbed',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
              ],
            ),
            const SizedBox(height: 6),
            Text(
              'v${draft.appVersion} • ${draft.osFamily} • ${draft.gpuBackend}',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: theme.textTheme.bodySmall,
            ),
            const SizedBox(height: 8),
            Container(
              width: double.infinity,
              padding: const EdgeInsets.all(8),
              decoration: BoxDecoration(
                color: theme.colorScheme.primary.withValues(alpha: 0.08),
                borderRadius: BorderRadius.circular(6),
              ),
              child: Text(
                draft.redactedSummary,
                key: const Key('diag_redacted_body_text'),
                maxLines: 6,
                overflow: TextOverflow.ellipsis,
                style: theme.textTheme.bodySmall,
              ),
            ),
            const SizedBox(height: 8),
            CheckboxListTile(
              key: const Key('diag_consent_checkbox'),
              contentPadding: EdgeInsets.zero,
              controlAffinity: ListTileControlAffinity.leading,
              value: _controller.hasReviewedAndConsented,
              onChanged: (bool? checked) {
                _controller.setConsent(checked ?? false);
              },
              title: const Text(
                'I reviewed the redacted log and consent to export.',
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
              ),
            ),
            const SizedBox(height: 8),
            Wrap(
              spacing: 8,
              runSpacing: 6,
              children: <Widget>[
                FilledButton(
                  key: const Key('diag_open_github_btn'),
                  onPressed: _controller.canExport ? _handleOpenGitHub : null,
                  child: const Text(
                    'Open GitHub Issue',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
                OutlinedButton(
                  key: const Key('diag_save_local_btn'),
                  onPressed: _controller.canExport ? _handleSaveLocal : null,
                  child: const Text(
                    'Save Locally (.md)',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}
