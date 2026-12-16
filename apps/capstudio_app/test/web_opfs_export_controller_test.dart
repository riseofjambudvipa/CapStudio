// SPDX-License-Identifier: Apache-2.0

import 'package:capstudio_app/features/exporter/web_opfs_export_controller.dart';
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

  group('WebOpfsExportController capability matrix & lifecycle', () {
    test('negotiates Chromium, Safari 26+, Firefox Android, and zero-COOP fallback', () {
      final WebOpfsExportController controller = WebOpfsExportController();

      final BrowserProbeResult chromium = controller.probeCapabilities(
        WebExportCapabilities.chromiumFull(),
      );
      expect(chromium.mode, WebExecutionMode.webGpuWorkerOpfs);
      expect(chromium.usesOpfsSyncHandle, isTrue);
      expect(chromium.requiresSingleThreadFallback, isFalse);
      expect(chromium.preferredVideoCodec, 'av01.0.08M.08');
      expect(chromium.preferredAudioCodec, 'opus');

      final BrowserProbeResult safari = controller.probeCapabilities(
        WebExportCapabilities.safari26Plus(),
      );
      expect(safari.mode, WebExecutionMode.webGpuWorkerOpfs);
      expect(safari.preferredVideoCodec, 'avc1.640028');
      expect(safari.preferredAudioCodec, 'mp4a.40.2');

      final BrowserProbeResult ffAndroid = controller.probeCapabilities(
        WebExportCapabilities.firefoxAndroid(hasWebCodecs: true, crossOriginIsolated: true),
      );
      expect(ffAndroid.mode, WebExecutionMode.webGl2WorkerOpfs);
      expect(ffAndroid.requiresSingleThreadFallback, isFalse);

      final BrowserProbeResult noCoop = controller.probeCapabilities(
        WebExportCapabilities.noCoopCoepFallback(),
      );
      expect(noCoop.mode, WebExecutionMode.singleThreadWasmSimdFallback);
      expect(noCoop.usesOpfsSyncHandle, isFalse);
      expect(noCoop.requiresSingleThreadFallback, isTrue);
      expect(noCoop.fallbackReason, contains('COOP/COEP'));

      controller.dispose();
    });

    test('tracks segment progress, completion, and mid-export cancel', () {
      final WebOpfsExportController controller = WebOpfsExportController(
        initialCapabilities: WebExportCapabilities.chromiumFull(),
      );
      controller.startExport(
        outputFilename: 'reel_export.mp4',
        width: 1920,
        height: 1080,
        totalSegments: 4,
      );
      expect(controller.phase, WebOpfsExportPhase.encoding);
      expect(controller.isActive, isTrue);

      controller.recordSegmentCommitted(segmentIndex: 1, byteLength: 4096);
      controller.recordSegmentCommitted(segmentIndex: 2, byteLength: 4096);
      expect(controller.segmentsWritten, 2);
      expect(controller.bytesWritten, 8192);
      expect(controller.progress, closeTo(0.5, 1e-6));

      controller.cancelExport();
      expect(controller.phase, WebOpfsExportPhase.cancelled);
      expect(controller.isActive, isFalse);

      // Stale worker callback after cancel is ignored.
      controller.recordSegmentCommitted(segmentIndex: 3, byteLength: 2048);
      expect(controller.segmentsWritten, 2);

      // Fresh run reaches completion cleanly.
      controller.startExport(
        outputFilename: 'reel_final.mp4',
        width: 1280,
        height: 720,
        totalSegments: 2,
      );
      controller.recordSegmentCommitted(segmentIndex: 1, byteLength: 2048);
      controller.recordSegmentCommitted(segmentIndex: 2, byteLength: 3072);
      expect(controller.phase, WebOpfsExportPhase.completed);
      expect(controller.progress, 1.0);
      expect(controller.bytesWritten, 5120);

      controller.dispose();
    });

    test('fail-closed rejects invalid dimensions, traversal filenames, and empty segments', () {
      final WebOpfsExportController controller = WebOpfsExportController();

      for (final String bad in <String>['', '.', '..', '../escape.mp4', 'a/b.mp4', r'a\b.mp4']) {
        expect(isValidOpfsFilename(bad), isFalse);
        expect(
          () => controller.startExport(
            outputFilename: bad,
            width: 1280,
            height: 720,
            totalSegments: 2,
          ),
          throwsArgumentError,
        );
      }

      for (final (int w, int h) in <(int, int)>[(0, 720), (1279, 720), (1280, 721), (8192, 4320)]) {
        expect(
          () => controller.startExport(
            outputFilename: 'ok.mp4',
            width: w,
            height: h,
            totalSegments: 2,
          ),
          throwsArgumentError,
        );
      }

      expect(
        () => controller.startExport(
          outputFilename: 'ok.mp4',
          width: 1280,
          height: 720,
          totalSegments: 0,
        ),
        throwsArgumentError,
      );

      controller.startExport(
        outputFilename: 'ok.mp4',
        width: 1280,
        height: 720,
        totalSegments: 2,
      );
      expect(
        () => controller.recordSegmentCommitted(segmentIndex: 1, byteLength: 0),
        throwsArgumentError,
      );
      expect(
        () => controller.recordSegmentCommitted(segmentIndex: 3, byteLength: 1024),
        throwsRangeError,
      );

      controller.dispose();
    });
  });

  group('WebOpfsExportStatusCard 4-viewport zero-overflow QA', () {
    for (final Size viewport in qaViewports) {
      testWidgets(
        'renders with zero RenderFlex overflow and working cancel at ${viewport.width.toInt()}x${viewport.height.toInt()}',
        (WidgetTester tester) async {
          final List<FlutterErrorDetails> capturedErrors = <FlutterErrorDetails>[];
          final FlutterExceptionHandler? originalOnError = FlutterError.onError;
          FlutterError.onError = (FlutterErrorDetails details) {
            capturedErrors.add(details);
          };
          addTearDown(() => FlutterError.onError = originalOnError);

          tester.view.physicalSize = viewport;
          tester.view.devicePixelRatio = 1.0;
          addTearDown(tester.view.resetPhysicalSize);
          addTearDown(tester.view.resetDevicePixelRatio);

          final WebOpfsExportController controller = WebOpfsExportController(
            initialCapabilities: WebExportCapabilities.noCoopCoepFallback(),
          );
          addTearDown(controller.dispose);
          controller.startExport(
            outputFilename: 'studio_web.mp4',
            width: 1920,
            height: 1080,
            totalSegments: 5,
          );
          controller.recordSegmentCommitted(segmentIndex: 2, byteLength: 16384);

          await tester.pumpWidget(
            MaterialApp(
              home: Scaffold(
                body: SingleChildScrollView(
                  child: WebOpfsExportStatusCard(controller: controller),
                ),
              ),
            ),
          );
          await tester.pumpAndSettle();

          expect(find.byKey(const Key('web_opfs_export_card')), findsOneWidget);
          expect(find.byKey(const Key('web_opfs_fallback_badge')), findsOneWidget);
          expect(find.byKey(const Key('web_opfs_cancel_button')), findsOneWidget);

          await tester.tap(find.byKey(const Key('web_opfs_cancel_button')));
          await tester.pumpAndSettle();
          expect(controller.phase, WebOpfsExportPhase.cancelled);

          expect(capturedErrors, isEmpty);
          expect(tester.takeException(), isNull);
        },
      );
    }
  });
}
