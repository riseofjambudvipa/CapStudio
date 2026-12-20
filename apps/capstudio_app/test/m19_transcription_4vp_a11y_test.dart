// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/features/diagnostics/diagnostics_controller.dart';
import 'package:capstudio_app/features/editor/editor_studio_controller.dart';
import 'package:capstudio_app/features/editor/transcription_panel.dart';
import 'package:capstudio_app/features/studio/caption_style_cards.dart';
import 'package:capstudio_app/features/studio/pro_studio_shell.dart';
import 'package:capstudio_app/features/studio/pro_studio_stage.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void _setViewport(WidgetTester tester, Size size) {
  tester.view.physicalSize = size;
  tester.view.devicePixelRatio = 1.0;
  addTearDown(tester.view.resetPhysicalSize);
  addTearDown(tester.view.resetDevicePixelRatio);
}

void main() {
  const List<Size> fourViewports = <Size>[
    Size(120, 240),
    Size(360, 640),
    Size(1920, 1080),
    Size(3840, 2160),
  ];

  group('TranscriptionPanel 4-viewport & RTL overflow matrix', () {
    for (final Size size in fourViewports) {
      testWidgets(
        'renders zero RenderFlex overflow at ${size.width.toInt()}x${size.height.toInt()}',
        (WidgetTester tester) async {
          final List<FlutterErrorDetails> captured = <FlutterErrorDetails>[];
          final FlutterExceptionHandler? originalOnError = FlutterError.onError;
          FlutterError.onError = captured.add;
          addTearDown(() => FlutterError.onError = originalOnError);

          _setViewport(tester, size);
          try {
            await tester.pumpWidget(
              const MaterialApp(
                home: Scaffold(
                  body: SingleChildScrollView(child: TranscriptionPanel()),
                ),
              ),
            );
            await tester.pumpAndSettle();
          } finally {
            FlutterError.onError = originalOnError;
          }

          expect(find.byType(TranscriptionPanel), findsOneWidget);
          expect(captured, isEmpty, reason: captured.map((e) => e.exceptionAsString()).join('\n'));
          expect(tester.takeException(), isNull);
        },
      );
    }

    for (final Size size in const <Size>[Size(360, 640), Size(1920, 1080)]) {
      testWidgets(
        'renders RTL layout with zero overflow at ${size.width.toInt()}x${size.height.toInt()}',
        (WidgetTester tester) async {
          final List<FlutterErrorDetails> captured = <FlutterErrorDetails>[];
          final FlutterExceptionHandler? originalOnError = FlutterError.onError;
          FlutterError.onError = captured.add;

          _setViewport(tester, size);
          try {
            await tester.pumpWidget(
              const MaterialApp(
                home: Directionality(
                  textDirection: TextDirection.rtl,
                  child: Scaffold(
                    body: SingleChildScrollView(child: TranscriptionPanel()),
                  ),
                ),
              ),
            );
            await tester.pumpAndSettle();
          } finally {
            FlutterError.onError = originalOnError;
          }

          expect(find.byType(TranscriptionPanel), findsOneWidget);
          expect(captured, isEmpty, reason: captured.map((e) => e.exceptionAsString()).join('\n'));
          expect(tester.takeException(), isNull);
        },
      );
    }
  });

  group('Studio Accessibility, FocusTraversalGroup & Semantics', () {
    testWidgets(
      'ProStudioWorkspace provides OrderedTraversalPolicy FocusTraversalGroup and landmark Semantics',
      (WidgetTester tester) async {
        final SemanticsHandle semanticsHandle = tester.ensureSemantics();
        try {
          _setViewport(tester, const Size(1280, 720));
          await tester.pumpWidget(
            MaterialApp(
              home: Scaffold(
                body: ProStudioWorkspace(
                  initialTab: ProInspectorTab.styles,
                  onTabChanged: (ProInspectorTab _) {},
                ),
              ),
            ),
          );
          await tester.pumpAndSettle();

          final Iterable<FocusTraversalGroup> groups =
              tester.widgetList<FocusTraversalGroup>(find.byType(FocusTraversalGroup));
          expect(
            groups.any((FocusTraversalGroup g) => g.policy is OrderedTraversalPolicy),
            isTrue,
          );

          expect(find.bySemanticsLabel('Studio toolbar'), findsOneWidget);
          expect(find.bySemanticsLabel('Studio inspector navigation'), findsOneWidget);
          expect(find.bySemanticsLabel('Studio inspector panel'), findsOneWidget);
          expect(find.bySemanticsLabel('Studio preview stage'), findsOneWidget);
          expect(find.bySemanticsLabel('Studio timeline dock'), findsOneWidget);
          expect(tester.takeException(), isNull);
        } finally {
          semanticsHandle.dispose();
        }
      },
    );

    testWidgets(
      'ProStudioPreviewStage exposes labeled Semantics for renderer badge and transport controls',
      (WidgetTester tester) async {
        final SemanticsHandle semanticsHandle = tester.ensureSemantics();
        try {
          _setViewport(tester, const Size(1280, 720));
          final EditorStudioController controller = EditorStudioController();
          addTearDown(controller.dispose);

          await tester.pumpWidget(
            MaterialApp(
              home: Scaffold(
                body: ProStudioPreviewStage(
                  controller: controller,
                  selectedPreset: kProCaptionParityPresets.first,
                  aspectRatio: StudioAspectRatio.ratio9x16,
                  isPlaying: false,
                  onSelectAspectRatio: (StudioAspectRatio _) {},
                  onTogglePlay: () {},
                ),
              ),
            ),
          );
          await tester.pumpAndSettle();

          expect(find.bySemanticsLabel(RegExp(r'^Renderer mode: (Rust GPU|Fallback)$')), findsOneWidget);
          expect(find.bySemanticsLabel('Playback transport controls (Paused)'), findsOneWidget);
          expect(find.bySemanticsLabel('Playback progress'), findsOneWidget);
          expect(tester.takeException(), isNull);
        } finally {
          semanticsHandle.dispose();
        }
      },
    );
  });

  group('DiagnosticsController redaction fallback', () {
    test('scrubs secrets cleanly via pure-Dart fallback when engineService is absent', () {
      final DiagnosticsController controller = DiagnosticsController();
      addTearDown(controller.dispose);

      final bool ok = controller.buildPreview(
        title: 'Crash for alice@example.com',
        rawLogs: 'Bearer tok_live_abc123 at /home/alice/project.mp4 SecretProj',
        projectTitle: 'SecretProj',
      );
      expect(ok, isTrue);
      expect(controller.lastUsedNativeRedactor, isFalse);
      expect(controller.draft!.redactedSummary, isNot(contains('tok_live_abc123')));
      expect(controller.draft!.redactedSummary, isNot(contains('/home/alice/project.mp4')));
      expect(controller.draft!.redactedSummary, contains('[REDACTED_PROJECT]'));
      expect(controller.draft!.redactionCount, greaterThanOrEqualTo(4));
    });
  });
}
