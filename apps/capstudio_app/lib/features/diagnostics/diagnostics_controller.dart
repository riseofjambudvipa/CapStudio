// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/foundation.dart';

import '../../core/ffi/capstudio_engine_service.dart';

/// Maximum safe pre-filled GitHub Issue URL length matching `capstudio-diagnostics`.
const int kMaxGitHubIssueUrlLength = 7500;

/// Result of scrubbing secrets, PII, and OS paths from diagnostic logs.
@immutable
class DiagnosticRedactionResult {
  const DiagnosticRedactionResult({
    required this.redactedText,
    required this.redactionCount,
  });

  final String redactedText;
  final int redactionCount;
}

/// Pure-Dart secret & PII redactor mirroring `crates/capstudio-diagnostics`.
class DiagnosticRedactor {
  const DiagnosticRedactor({this.sensitivePhrases = const <String>[]});

  final List<String> sensitivePhrases;

  static final List<RegExp> _patterns = <RegExp>[
    RegExp(r'-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----[\s\S]*?-----END [A-Z0-9 ]*PRIVATE KEY-----'),
    RegExp(r'-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----[\s\S]*'),
    RegExp(r'(?:Bearer|Basic|Token)\s+[A-Za-z0-9._\-+/=]+', caseSensitive: false),
    RegExp(
      r'(?:sk-or-|sk-|ghp_|github_pat_|AIza|ya29\.|AKIA|ASIA|xox[bp]-|glpat-|gsk_|hf_|eyJ)[A-Za-z0-9_\-\.]{6,}',
    ),
    RegExp(
      r'["\x27]?(?:api[_-]?key|access[_-]?token|token|secret|password)["\x27]?\s*[=:]\s*(?:"[^"\r\n]*"|\x27[^\x27\r\n]*\x27|[^\s,;}"\x27&]+)',
      caseSensitive: false,
    ),
    RegExp(r'file://[^\s"]+'),
    RegExp(r'[A-Za-z0-9._%+\-]+@[A-Za-z0-9.\-]+\.[A-Za-z]{2,}'),
    RegExp(r'/(?:home|Users)/[^\s"]+'),
    RegExp(r'[A-Za-z]:[\\/]Users[\\/][^\s"]+'),
  ];

  DiagnosticRedactionResult redact(String input) {
    String current = input;
    int count = 0;

    for (final String phrase in sensitivePhrases) {
      final String trimmed = phrase.trim();
      if (trimmed.isNotEmpty) {
        final RegExp phraseRe = RegExp(
          RegExp.escape(trimmed),
          caseSensitive: false,
        );
        final int matches = phraseRe.allMatches(current).length;
        if (matches > 0) {
          count += matches;
          current = current.replaceAll(phraseRe, '[REDACTED_PROJECT]');
        }
      }
    }

    for (final RegExp pattern in _patterns) {
      current = current.replaceAllMapped(pattern, (_) {
        count += 1;
        return '[REDACTED]';
      });
    }

    return DiagnosticRedactionResult(
      redactedText: current,
      redactionCount: count,
    );
  }
}

/// User-reviewable anonymous diagnostic report draft (ADR-004).
@immutable
class BugReportDraft {
  const BugReportDraft({
    required this.title,
    required this.appVersion,
    required this.osFamily,
    required this.gpuBackend,
    required this.viewportBucket,
    required this.redactedSummary,
    required this.redactionCount,
  });

  final String title;
  final String appVersion;
  final String osFamily;
  final String gpuBackend;
  final String viewportBucket;
  final String redactedSummary;
  final int redactionCount;
}

/// Controller for ADR-004 opt-in "Send Anonymous Bug Report to GitHub" dialog.
/// Enforces zero silent telemetry: nothing is exported until user reviews and opts in.
class DiagnosticsController extends ChangeNotifier {
  DiagnosticsController({
    this.appVersion = '0.1.0',
    this.osFamily = 'linux',
    this.gpuBackend = 'wgpu-vulkan',
    this.viewportBucket = '1920x1080',
    this.defaultRepoSlug = 'capstudio/capstudio',
    this.engineService,
  });

  final String appVersion;
  final String osFamily;
  final String gpuBackend;
  final String viewportBucket;
  final String defaultRepoSlug;
  final CapStudioEngineService? engineService;

  BugReportDraft? _draft;
  bool _hasReviewedAndConsented = false;
  bool _lastUsedNativeRedactor = false;
  String? _errorMessage;
  String? _statusMessage;
  Uri? _lastGeneratedGitHubUrl;
  String? _lastExportedMarkdown;

  BugReportDraft? get draft => _draft;
  bool get hasReviewedAndConsented => _hasReviewedAndConsented;
  bool get lastUsedNativeRedactor => _lastUsedNativeRedactor;
  String? get errorMessage => _errorMessage;
  String? get statusMessage => _statusMessage;
  Uri? get lastGeneratedGitHubUrl => _lastGeneratedGitHubUrl;
  String? get lastExportedMarkdown => _lastExportedMarkdown;
  bool get canExport => _draft != null && _hasReviewedAndConsented;

  static final RegExp _validSlugPattern = RegExp(
    r'^[A-Za-z0-9_.\-]+/[A-Za-z0-9_.\-]+$',
  );

  int _redactedMarkerCount(String text) => '[REDACTED'.allMatches(text).length;

  DiagnosticRedactionResult _redactWithEngineOrFallback(
    String input,
    DiagnosticRedactor fallback,
  ) {
    final CapStudioEngineService? engine = engineService;
    if (engine != null && engine.isNativeLoaded) {
      try {
        final String scrubbed = engine.redactText(input);
        final int delta = _redactedMarkerCount(scrubbed) - _redactedMarkerCount(input);
        final int nativeCount = delta > 0 ? delta : (scrubbed != input ? 1 : 0);
        final DiagnosticRedactionResult post = fallback.redact(scrubbed);
        _lastUsedNativeRedactor = true;
        return DiagnosticRedactionResult(
          redactedText: post.redactedText,
          redactionCount: nativeCount + post.redactionCount,
        );
      } catch (_) {
        // Fall back cleanly to pure-Dart redactor if native bridge throws.
      }
    }
    _lastUsedNativeRedactor = false;
    return fallback.redact(input);
  }

  /// Generates a redacted preview locally without any network activity.
  bool buildPreview({
    required String title,
    required String rawLogs,
    String projectTitle = '',
  }) {
    final String cleanTitle = title.trim();
    final String cleanLogs = rawLogs.trim();
    if (cleanTitle.isEmpty || cleanLogs.isEmpty) {
      _errorMessage = 'Provide both an issue title and diagnostic log snippet.';
      _statusMessage = null;
      notifyListeners();
      return false;
    }

    final DiagnosticRedactor redactor = DiagnosticRedactor(
      sensitivePhrases: projectTitle.trim().isEmpty
          ? const <String>[]
          : <String>[projectTitle.trim()],
    );
    final DiagnosticRedactionResult titleAudit =
        _redactWithEngineOrFallback(cleanTitle, redactor);
    final DiagnosticRedactionResult logAudit =
        _redactWithEngineOrFallback(cleanLogs, redactor);

    _draft = BugReportDraft(
      title: titleAudit.redactedText,
      appVersion: appVersion,
      osFamily: osFamily,
      gpuBackend: gpuBackend,
      viewportBucket: viewportBucket,
      redactedSummary: logAudit.redactedText,
      redactionCount: titleAudit.redactionCount + logAudit.redactionCount,
    );
    // Any new preview resets consent so the user must re-review before export.
    _hasReviewedAndConsented = false;
    _errorMessage = null;
    _statusMessage =
        'Redacted preview ready (${_draft!.redactionCount} sensitive items scrubbed). Review and opt in to export.';
    notifyListeners();
    return true;
  }

  /// Explicitly records whether the user reviewed the redacted log and opted in.
  void setConsent(bool consented) {
    if (_hasReviewedAndConsented == consented) {
      return;
    }
    _hasReviewedAndConsented = consented;
    _errorMessage = null;
    notifyListeners();
  }

  /// Builds a pre-filled GitHub Issue URL ONLY after explicit ADR-004 opt-in.
  Uri? buildPrefilledGitHubIssueUrl({String? repoSlug}) {
    if (_draft == null) {
      _errorMessage = 'Generate a redacted preview before exporting.';
      notifyListeners();
      return null;
    }
    if (!_hasReviewedAndConsented) {
      _errorMessage =
          'ADR-004 opt-in consent is required before opening a GitHub Issue.';
      notifyListeners();
      return null;
    }

    final String slug = (repoSlug ?? defaultRepoSlug).trim();
    if (!_validSlugPattern.hasMatch(slug)) {
      _errorMessage = 'Invalid GitHub repository slug (expected owner/repo).';
      notifyListeners();
      return null;
    }

    final String markdownBody = _formatMarkdown(_draft!);
    final List<String> parts = slug.split('/');
    Uri url = Uri.https(
      'github.com',
      '/${parts[0]}/${parts[1]}/issues/new',
      <String, String>{
        'title': _draft!.title,
        'body': markdownBody,
      },
    );

    if (url.toString().length > kMaxGitHubIssueUrlLength) {
      final String truncatedBody =
          '${markdownBody.substring(0, markdownBody.length > 2000 ? 2000 : markdownBody.length)}\n\n[Truncated to fit URL cap]';
      url = Uri.https(
        'github.com',
        '/${parts[0]}/${parts[1]}/issues/new',
        <String, String>{
          'title': _draft!.title,
          'body': truncatedBody,
        },
      );
    }

    _lastGeneratedGitHubUrl = url;
    _errorMessage = null;
    _statusMessage = 'Pre-filled GitHub Issue URL ready for user browser handoff.';
    notifyListeners();
    return url;
  }

  /// Exports the redacted bug report as local Markdown ONLY after ADR-004 opt-in.
  String? exportLocalMarkdown() {
    if (_draft == null) {
      _errorMessage = 'Generate a redacted preview before saving locally.';
      notifyListeners();
      return null;
    }
    if (!_hasReviewedAndConsented) {
      _errorMessage =
          'ADR-004 opt-in consent is required before saving the bug report.';
      notifyListeners();
      return null;
    }

    final String markdown = _formatMarkdown(_draft!);
    _lastExportedMarkdown = markdown;
    _errorMessage = null;
    _statusMessage = 'Saved redacted diagnostic report locally (Markdown).';
    notifyListeners();
    return markdown;
  }

  String _formatMarkdown(BugReportDraft draft) {
    return '''
## Anonymous CapStudio Bug Report (ADR-004)

- **Version:** ${draft.appVersion}
- **OS Family:** ${draft.osFamily}
- **GPU Backend:** ${draft.gpuBackend}
- **Viewport:** ${draft.viewportBucket}
- **Redacted Items:** ${draft.redactionCount}

### Redacted Diagnostic Log
```text
${draft.redactedSummary}
```
''';
  }
}
