// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/features/ai_studio/ai_studio_screen.dart';
import 'package:capstudio_app/features/autopilot/autopilot_screen.dart';
import 'package:capstudio_app/features/code_studio/code_studio_screen.dart';
import 'package:capstudio_app/features/diagnostics/bug_report_dialog.dart';
import 'package:capstudio_app/features/timeline/timeline_screen.dart';
import 'package:capstudio_app/main.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  const List<Size> qaViewports = <Size>[
    Size(120, 240),
    Size(360, 640),
    Size(1280, 720),
    Size(3840, 2160),
  ];

  final Map<String, Widget Function()> screenBuilders =
      <String, Widget Function()>{
        'CapStudioApp': () => const CapStudioApp(),
        'TimelineStudioScreen': () =>
            const MaterialApp(home: TimelineStudioScreen()),
        'CodeStudioScreen': () => const MaterialApp(home: CodeStudioScreen()),
        'AutopilotDashboardScreen': () =>
            const MaterialApp(home: AutopilotDashboardScreen()),
        'AiStudioScreen': () => const MaterialApp(home: AiStudioScreen()),
        'BugReportPreviewDialog': () =>
            const MaterialApp(home: BugReportPreviewDialog()),
      };

  group('Micro-Screen (120px) to 4K Zero-Overflow Matrix QA', () {
    for (final MapEntry<String, Widget Function()> entry
        in screenBuilders.entries) {
      for (final Size viewport in qaViewports) {
        testWidgets(
          '${entry.key} has zero RenderFlex overflow at ${viewport.width.toInt()}x${viewport.height.toInt()}',
          (WidgetTester tester) async {
            final List<FlutterErrorDetails> capturedErrors =
                <FlutterErrorDetails>[];
            final FlutterExceptionHandler? originalOnError =
                FlutterError.onError;
            FlutterError.onError = (FlutterErrorDetails details) {
              capturedErrors.add(details);
            };
            addTearDown(() {
              FlutterError.onError = originalOnError;
            });

            tester.view.physicalSize = viewport;
            tester.view.devicePixelRatio = 1.0;
            addTearDown(tester.view.resetPhysicalSize);
            addTearDown(tester.view.resetDevicePixelRatio);

            await tester.pumpWidget(entry.value());
            await tester.pumpAndSettle();

            final List<FlutterErrorDetails> overflowErrors = capturedErrors
                .where(
                  (FlutterErrorDetails d) => d
                      .exceptionAsString()
                      .contains('RenderFlex overflowed'),
                )
                .toList();

            expect(overflowErrors, isEmpty);
            expect(capturedErrors, isEmpty);
            expect(tester.takeException(), isNull);
          },
        );
      }
    }
  });

  group('Budget RAM (50 MiB ImageCache) & Clamped Text Scaling QA', () {
    test('configureBudgetImageCache clamps oversized cache to 50 MiB / 200 entries', () {
      final ImageCache testCache = ImageCache()
        ..maximumSizeBytes = 256 << 20
        ..maximumSize = 1000;

      expect(testCache.maximumSizeBytes, greaterThan(kMaxImageCacheBytes));
      configureBudgetImageCache(testCache);

      expect(testCache.maximumSizeBytes, equals(50 * 1024 * 1024));
      expect(testCache.maximumSizeBytes, lessThanOrEqualTo(kMaxImageCacheBytes));
      expect(testCache.maximumSize, equals(200));
    });

    testWidgets(
      'CapStudioApp clamps 2.0x OS text scaling on 120x240 without overflow',
      (WidgetTester tester) async {
        tester.view.physicalSize = const Size(120, 240);
        tester.view.devicePixelRatio = 1.0;
        tester.platformDispatcher.textScaleFactorTestValue = 2.0;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);
        addTearDown(tester.platformDispatcher.clearTextScaleFactorTestValue);

        await tester.pumpWidget(const CapStudioApp());
        await tester.pumpAndSettle();

        final BuildContext shellContext = tester.element(
          find.byType(CapStudioHomeShell),
        );
        final double scaledFont = MediaQuery.textScalerOf(
          shellContext,
        ).scale(10.0);

        expect(scaledFont, lessThanOrEqualTo(13.5));
        expect(tester.takeException(), isNull);
      },
    );
  });
}
