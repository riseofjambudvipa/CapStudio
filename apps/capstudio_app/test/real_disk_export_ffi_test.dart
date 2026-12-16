// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:io';

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/ffi/capstudio_ffi_models.dart';
import 'package:capstudio_app/features/exporter/export_studio_controller.dart';
import 'package:capstudio_app/features/exporter/export_studio_screen.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('Real Disk Export FFI — MP4 Async Job & Subtitles', () {
    late Directory tempDir;

    setUp(() {
      tempDir = Directory.systemTemp.createTempSync('capstudio_m97_ffi_');
    });

    tearDown(() {
      if (tempDir.existsSync()) {
        tempDir.deleteSync(recursive: true);
      }
    });

    test('exports a real .mp4 file to disk via Rust async job FFI', () async {
      final CapStudioEngineService engine = CapStudioEngineService();
      addTearDown(engine.dispose);
      expect(engine.initialize(), isTrue, reason: engine.lastError);

      final ExportStudioController controller = ExportStudioController(
        projectName: 'M97 Native Export',
        engineService: engine,
      );
      addTearDown(controller.dispose);

      final String outPath =
          '${tempDir.path}${Platform.pathSeparator}real_export.mp4';
      final ExportJobStatus status = await controller.runRealMp4Export(
        outputPath: outPath,
        params: const <String, Object?>{
          'width': 320,
          'height': 180,
          'fps': 30,
          'frame_count': 6,
          'include_audio': true,
          'verify_parity': true,
        },
      );

      expect(status.ok, isTrue, reason: status.error);
      expect(status.state, equals(ExportJobState.completed));
      expect(controller.isRealExportRunning, isFalse);
      expect(controller.realExportProgress, equals(1.0));
      expect(controller.lastExportedMp4Path, equals(outPath));
      expect(controller.lastExportError, isNull);

      final File mp4File = File(outPath);
      expect(mp4File.existsSync(), isTrue);
      expect(mp4File.lengthSync(), greaterThan(0));
      expect(controller.lastExportedMp4Bytes, equals(mp4File.lengthSync()));

      final MediaProbeResult probe = await engine.probeMedia(outPath);
      expect(probe.ok, isTrue, reason: probe.error);
      expect(probe.hasFtyp, isTrue);
      expect(probe.hasMoov, isTrue);
      expect(probe.hasMdat, isTrue);
      expect(probe.frameCount, equals(6));
    });

    test('exports and roundtrip-imports .srt, .vtt, and .ass via Rust FFI', () {
      final SubtitleFfiBridge bridge = SubtitleFfiBridge.open();
      final ExportStudioController controller = ExportStudioController(
        projectName: 'Multilingual Reel',
        subtitleBridge: bridge,
      );
      addTearDown(controller.dispose);

      final List<Map<String, Object?>> words = <Map<String, Object?>>[
        <String, Object?>{
          'text': 'Hello',
          'start_ms': 100,
          'end_ms': 420,
          'confidence': 0.98,
        },
        <String, Object?>{
          'text': 'नमस्ते',
          'start_ms': 450,
          'end_ms': 900,
          'confidence': 0.96,
        },
        <String, Object?>{
          'text': 'CapStudio',
          'start_ms': 1600,
          'end_ms': 2200,
          'confidence': 0.99,
        },
      ];

      for (final String fmt in const <String>['srt', 'vtt', 'ass']) {
        final String outPath =
            '${tempDir.path}${Platform.pathSeparator}subs${Platform.pathSeparator}captions.$fmt';
        final SubtitleDiskExportResult exported =
            controller.exportSubtitlesToDisk(
          outputPath: outPath,
          format: fmt,
          words: words,
          maxWordsPerCue: 3,
          maxGapMs: 500,
          speaker: 'Speaker 1',
        );

        expect(exported.ok, isTrue, reason: 'export $fmt failed: ${exported.error}');
        expect(exported.format, equals(fmt));
        expect(exported.cueCount, equals(2));
        expect(exported.bytesWritten, greaterThan(0));
        expect(controller.lastExportedSubtitlePath, equals(outPath));

        final File subFile = File(outPath);
        expect(subFile.existsSync(), isTrue);
        expect(subFile.lengthSync(), greaterThan(0));
        final String diskText = subFile.readAsStringSync();
        expect(diskText, equals(exported.content));

        final SubtitleImportResult imported = bridge.importSubtitles(
          subtitleText: diskText,
          format: fmt,
        );
        expect(imported.ok, isTrue, reason: 'import $fmt failed: ${imported.error}');
        expect(imported.format, equals(fmt));
        expect(imported.cueCount, equals(2));
        expect(imported.cues.length, equals(2));
        expect(imported.cues.first['start_ms'], equals(100));
        expect(imported.cues.first['end_ms'], equals(900));
        expect(imported.cues.first['text'].toString(), contains('नमस्ते'));
      }
    });

    test('rejects path traversal and unsupported subtitle formats', () async {
      final ExportStudioController controller = ExportStudioController();
      addTearDown(controller.dispose);

      // MP4 path traversal rejection.
      final ExportJobStatus badMp4 = await controller.runRealMp4Export(
        outputPath: '../escape.mp4',
      );
      expect(badMp4.ok, isFalse);
      expect(badMp4.error ?? '', contains('traversal'));

      // Subtitle path traversal rejection.
      for (final String badPath in const <String>[
        '../escape.srt',
        'a/../../b.vtt',
        r'a\..\b.ass',
      ]) {
        final SubtitleDiskExportResult badSub = controller.exportSubtitlesToDisk(
          outputPath: badPath,
          format: 'srt',
        );
        expect(badSub.ok, isFalse, reason: 'expected rejection for $badPath');
        expect(badSub.error ?? '', contains('traversal'));
      }

      // Unsupported subtitle format rejection.
      final SubtitleDiskExportResult badFmt = controller.exportSubtitlesToDisk(
        outputPath: '${tempDir.path}${Platform.pathSeparator}bad.txt',
        format: 'txt',
      );
      expect(badFmt.ok, isFalse);
      expect(badFmt.error ?? '', contains('unsupported subtitle format'));
    });
  });

  group('ExportStudioScreen — Real Disk Export UI & Responsive Layout', () {
    for (final Size size in const <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1280, 720),
      Size(3840, 2160),
    ]) {
      testWidgets(
        'renders real disk export controls with zero overflow at '
        '${size.width.toInt()}x${size.height.toInt()}',
        (WidgetTester tester) async {
          tester.view.physicalSize = size;
          tester.view.devicePixelRatio = 1.0;
          addTearDown(tester.view.resetPhysicalSize);
          addTearDown(tester.view.resetDevicePixelRatio);

          await tester.pumpWidget(
            const MaterialApp(home: ExportStudioScreen()),
          );
          await tester.pumpAndSettle();

          expect(find.byKey(const Key('export_real_disk_card')), findsOneWidget);
          expect(find.byKey(const Key('export_real_progress')), findsOneWidget);
          expect(find.byKey(const Key('export_real_status')), findsOneWidget);
          expect(find.byKey(const Key('export_real_mp4_button')), findsOneWidget);
          expect(find.byKey(const Key('export_cancel_mp4_button')), findsOneWidget);
          expect(
            find.byKey(const Key('export_save_subtitles_button')),
            findsOneWidget,
          );
          expect(tester.takeException(), isNull);
        },
      );
    }

    testWidgets(
      'displays Export Real MP4, Cancel, Save Subtitles and writes subtitles on tap',
      (WidgetTester tester) async {
        tester.view.physicalSize = const Size(1280, 720);
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);

        final Directory tempDir =
            Directory.systemTemp.createTempSync('capstudio_m97_ui_');
        addTearDown(() {
          if (tempDir.existsSync()) {
            tempDir.deleteSync(recursive: true);
          }
        });

        final ExportStudioController controller = ExportStudioController(
          projectName: 'Widget Export Demo',
        );
        addTearDown(controller.dispose);

        await tester.pumpWidget(
          MaterialApp(
            home: ExportStudioScreen(
              controller: controller,
              exportDirectoryPath: tempDir.path,
            ),
          ),
        );
        await tester.pumpAndSettle();

        expect(find.text('Export Real MP4'), findsOneWidget);
        expect(find.text('Cancel'), findsOneWidget);
        expect(find.text('Save Subtitles'), findsOneWidget);

        await tester.ensureVisible(
          find.byKey(const Key('export_save_subtitles_button')),
        );
        await tester.tap(find.byKey(const Key('export_save_subtitles_button')));
        await tester.pumpAndSettle();

        expect(controller.lastExportedSubtitlePath, isNotNull);
        final File saved = File(controller.lastExportedSubtitlePath!);
        expect(saved.existsSync(), isTrue);
        expect(saved.lengthSync(), greaterThan(0));
        expect(find.byKey(const Key('export_real_path_status')), findsOneWidget);
        expect(tester.takeException(), isNull);
      },
    );
  });
}
