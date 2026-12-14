// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/features/diagnostics/bug_report_dialog.dart';
import 'package:capstudio_app/features/diagnostics/diagnostics_controller.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  const List<Size> viewports = <Size>[
    Size(120, 240),
    Size(360, 640),
    Size(1280, 720),
    Size(3840, 2160),
  ];

  for (final Size size in viewports) {
    testWidgets(
      'BugReportPreviewDialog renders with zero RenderFlex overflow at ${size.width.toInt()}x${size.height.toInt()}',
      (WidgetTester tester) async {
        final List<FlutterErrorDetails> captured = <FlutterErrorDetails>[];
        final FlutterExceptionHandler? originalOnError = FlutterError.onError;
        FlutterError.onError = captured.add;
        addTearDown(() {
          FlutterError.onError = originalOnError;
        });

        tester.view.physicalSize = size;
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);

        await tester.pumpWidget(
          const MaterialApp(home: BugReportPreviewDialog()),
        );
        await tester.pumpAndSettle();

        expect(
          find.text('Send Anonymous Bug Report to GitHub'),
          findsOneWidget,
        );
        expect(captured, isEmpty);
        expect(tester.takeException(), isNull);
      },
    );
  }

  testWidgets(
    'BugReportPreviewDialog scrubs secrets, enforces ADR-004 opt-in consent, and exports GitHub URL or local Markdown',
    (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 900);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      final DiagnosticsController controller = DiagnosticsController();
      addTearDown(controller.dispose);
      Uri? openedUrl;
      String? savedMarkdown;

      await tester.pumpWidget(
        MaterialApp(
          home: BugReportPreviewDialog(
            controller: controller,
            onOpenGitHubUrl: (Uri uri) => openedUrl = uri,
            onSaveLocalMarkdown: (String md) => savedMarkdown = md,
          ),
        ),
      );
      await tester.pumpAndSettle();

      await tester.enterText(
        find.byKey(const Key('diag_title_field')),
        'Export crash in Top Secret Launch',
      );
      await tester.enterText(
        find.byKey(const Key('diag_project_title_field')),
        'Top Secret Launch',
      );
      await tester.enterText(
        find.byKey(const Key('diag_raw_logs_field')),
        'Failed Top Secret Launch at /home/alice/clips/a.mp4 '
        'Bearer tok_999 key sk-or-v1-secret999 user alice@example.com',
      );
      await tester.tap(find.byKey(const Key('diag_preview_btn')));
      await tester.pumpAndSettle();

      expect(find.byKey(const Key('diag_redacted_preview')), findsOneWidget);
      expect(controller.draft, isNotNull);
      expect(controller.draft!.redactionCount, greaterThanOrEqualTo(5));
      expect(
        controller.draft!.redactedSummary,
        isNot(contains('sk-or-v1-secret999')),
      );
      expect(
        controller.draft!.redactedSummary,
        isNot(contains('alice@example.com')),
      );
      expect(
        controller.draft!.redactedSummary,
        isNot(contains('/home/alice/')),
      );
      expect(
        controller.draft!.redactedSummary,
        isNot(contains('Top Secret Launch')),
      );

      // Negative 1: Zero silent telemetry — export MUST fail closed before opt-in consent.
      expect(controller.buildPrefilledGitHubIssueUrl(), isNull);
      expect(controller.exportLocalMarkdown(), isNull);
      expect(openedUrl, isNull);
      expect(savedMarkdown, isNull);

      // Opt in explicitly via checkbox.
      await tester.tap(find.byKey(const Key('diag_consent_checkbox')));
      await tester.pumpAndSettle();

      // Negative 2: Invalid repository slug must be rejected even after consent.
      expect(
        controller.buildPrefilledGitHubIssueUrl(
          repoSlug: 'https://evil.example.com/phish',
        ),
        isNull,
      );

      // Positive 1: Open pre-filled GitHub Issue URL with scrubbed payload.
      await tester.tap(find.byKey(const Key('diag_open_github_btn')));
      await tester.pumpAndSettle();
      expect(openedUrl, isNotNull);
      expect(openedUrl!.host, equals('github.com'));
      expect(openedUrl!.path, equals('/capstudio/capstudio/issues/new'));
      expect(openedUrl.toString(), isNot(contains('sk-or-v1-secret999')));

      // Positive 2: Save redacted Markdown report locally.
      await tester.tap(find.byKey(const Key('diag_save_local_btn')));
      await tester.pumpAndSettle();
      expect(savedMarkdown, isNotNull);
      expect(savedMarkdown, contains('Anonymous CapStudio Bug Report'));
      expect(savedMarkdown, isNot(contains('alice@example.com')));
      expect(tester.takeException(), isNull);
    },
  );
}
