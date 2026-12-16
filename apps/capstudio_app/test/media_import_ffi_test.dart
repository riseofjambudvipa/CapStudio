// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Real Media Disk Import & Rust FFI Probe Test Suite (M9.6)
// Module:      apps/capstudio_app/test/media_import_ffi_test.dart
// Purpose:     Verifies real sample MP4 generation -> MediaImportService
//              importAndProbe -> Mp4ProbeResult (codec, width/height, boxes),
//              WAV waveform extraction, negative path-traversal/missing-file
//              rejection, and ProStudioWorkspace Import Media widget flow.
// Platforms:   Windows, macOS, Linux
// Invariants:  package:material_ui/material_ui.dart only; strictly <500 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'dart:io';
import 'dart:math' as math;

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/ffi/capstudio_native_bridge.dart';
import 'package:capstudio_app/features/studio/media_import_service.dart';
import 'package:capstudio_app/features/studio/pro_studio_shell.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

String _resolveCompiledBridgePath() {
  final String? envOverride = Platform.environment['CAPSTUDIO_BRIDGE_LIB'];
  if (envOverride != null && File(envOverride).existsSync()) {
    return envOverride;
  }
  final String cargoTarget =
      Platform.environment['CARGO_TARGET_DIR'] ?? '/tmp/cargo_target';
  final List<String> candidates = <String>[
    '$cargoTarget/release/libcapstudio_bridge.so',
    '$cargoTarget/debug/libcapstudio_bridge.so',
  ];
  for (final String candidate in candidates) {
    if (File(candidate).existsSync()) {
      return candidate;
    }
  }
  throw StateError(
    'Compiled libcapstudio_bridge.so not found in $candidates; run cargo build -p capstudio-bridge first.',
  );
}

File _writeTestSineWav(Directory dir, String name) {
  const int sampleRate = 16000;
  const int numSamples = 4000;
  const int channels = 1;
  const int bitsPerSample = 16;
  const int byteRate = sampleRate * channels * (bitsPerSample ~/ 8);
  const int blockAlign = channels * (bitsPerSample ~/ 8);
  const int dataSize = numSamples * blockAlign;
  final ByteData header = ByteData(44 + dataSize);

  void writeAscii(int offset, String text) {
    for (int i = 0; i < text.length; i++) {
      header.setUint8(offset + i, text.codeUnitAt(i));
    }
  }

  writeAscii(0, 'RIFF');
  header.setUint32(4, 36 + dataSize, Endian.little);
  writeAscii(8, 'WAVE');
  writeAscii(12, 'fmt ');
  header.setUint32(16, 16, Endian.little);
  header.setUint16(20, 1, Endian.little);
  header.setUint16(22, channels, Endian.little);
  header.setUint32(24, sampleRate, Endian.little);
  header.setUint32(28, byteRate, Endian.little);
  header.setUint16(32, blockAlign, Endian.little);
  header.setUint16(34, bitsPerSample, Endian.little);
  writeAscii(36, 'data');
  header.setUint32(40, dataSize, Endian.little);

  for (int i = 0; i < numSamples; i++) {
    final double t = i / sampleRate;
    final int sample = (math.sin(2.0 * math.pi * 440.0 * t) * 24000.0).round();
    header.setInt16(44 + i * 2, sample.clamp(-32768, 32767), Endian.little);
  }

  final File wavFile = File('${dir.path}/$name');
  wavFile.writeAsBytesSync(header.buffer.asUint8List());
  return wavFile;
}

void main() {
  late String libPath;

  setUpAll(() {
    libPath = _resolveCompiledBridgePath();
  });

  group('MediaImportService Real FFI Probe & Waveform', () {
    test('generates real sample MP4 and probes codec, width/height, and ISO BMFF boxes',
        () async {
      final Directory tmpDir =
          Directory.systemTemp.createTempSync('capstudio_m96_import_');
      addTearDown(() => tmpDir.deleteSync(recursive: true));

      final MediaImportService service = MediaImportService(
        libraryPath: libPath,
        allowNativePicker: false,
      );
      addTearDown(service.dispose);

      final String samplePath = '${tmpDir.path}/sample_probe_m96.mp4';
      final SampleMp4ExportResult exported = await service.generateSampleMp4(
        outputPath: samplePath,
        width: 160,
        height: 90,
        fps: 30,
        frameCount: 4,
        includeAudio: true,
      );
      expect(exported.ok, isTrue, reason: exported.error);
      expect(File(samplePath).existsSync(), isTrue);

      final Mp4ProbeResult probed = await service.importAndProbe(samplePath);
      expect(probed.ok, isTrue, reason: probed.error);
      expect(probed.codec, equals('av01'));
      expect(probed.audioCodec, equals('Opus'));
      expect(probed.width, equals(160));
      expect(probed.height, equals(90));
      expect(probed.frameCount, equals(4));
      expect(probed.fileSizeBytes, greaterThan(0));
      expect(probed.hasFtyp, isTrue);
      expect(probed.hasMoov, isTrue);
      expect(probed.hasMdat, isTrue);
      expect(probed.boxes, isNotEmpty);
      expect(
        probed.boxes.map((Mp4BoxSummary b) => b.boxType),
        containsAll(<String>['ftyp', 'moov', 'mdat']),
      );
      expect(probed.compactBadgeLabel, contains('160x90'));
      expect(probed.compactBadgeLabel, contains('av01'));
    });

    test('extracts real waveform peaks when importing a local WAV audio file',
        () async {
      final Directory tmpDir =
          Directory.systemTemp.createTempSync('capstudio_m96_wav_');
      addTearDown(() => tmpDir.deleteSync(recursive: true));
      final File wavFile = _writeTestSineWav(tmpDir, 'voice_440hz.wav');

      final MediaImportService service = MediaImportService(
        libraryPath: libPath,
        allowNativePicker: false,
      );
      addTearDown(service.dispose);

      final Mp4ProbeResult probed =
          await service.importAndProbe(wavFile.path, waveformBuckets: 16);
      expect(probed.ok, isTrue, reason: probed.error);
      expect(probed.codec, equals('pcm'));
      expect(probed.waveform, isNotNull);
      expect(probed.waveform!.ok, isTrue);
      expect(probed.waveform!.bucketCount, equals(16));
      expect(probed.waveform!.peaks.length, equals(16));
      expect(probed.waveform!.peaks.first.rms, greaterThan(0.1));
    });

    test('rejects empty paths, path traversal, NUL bytes, and missing files',
        () async {
      final MediaImportService service = MediaImportService(
        libraryPath: libPath,
        allowNativePicker: false,
      );
      addTearDown(service.dispose);

      final List<String> invalidPaths = <String>[
        '',
        '   ',
        '../secret.mp4',
        '/tmp/../etc/passwd',
        r'clips\..\escape.mp4',
        '/tmp/bad\u0000clip.mp4',
      ];
      for (final String bad in invalidPaths) {
        expect(MediaImportService.validateMediaPath(bad), isNotNull);
        final Mp4ProbeResult res = await service.importAndProbe(bad);
        expect(res.ok, isFalse);
        expect(res.error, isNotNull);
      }

      final Mp4ProbeResult missing = await service.importAndProbe(
        '${Directory.systemTemp.path}/capstudio_definitely_missing_999999.mp4',
      );
      expect(missing.ok, isFalse);
      expect(missing.error, contains('not found'));

      final SampleMp4ExportResult badExport = await service.generateSampleMp4(
        outputPath: '../escape_export.mp4',
      );
      expect(badExport.ok, isFalse);
      expect(badExport.error, contains('..'));
    });

    test('native picker helper returns null when disabled', () async {
      final MediaImportService service = MediaImportService(
        libraryPath: libPath,
        allowNativePicker: false,
      );
      addTearDown(service.dispose);

      expect(await service.pickMediaFilePath(), isNull);
    });
  });

  group('ProStudioWorkspace Import Media Widget Interaction', () {
    testWidgets(
        'opens Import Media dialog, rejects traversal path, and imports real Sample MP4 with toolbar badge',
        (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 720);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      final CapStudioEngineService engine = CapStudioEngineService();
      expect(engine.initialize(libraryPath: libPath), isTrue);
      addTearDown(engine.dispose);

      final MediaImportService importService = MediaImportService(
        engineService: engine,
        allowNativePicker: false,
      );
      addTearDown(importService.dispose);

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: ProStudioWorkspace(
              initialTab: ProInspectorTab.styles,
              onTabChanged: (_) {},
              mediaImportService: importService,
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      // Toolbar button is visible and badge is not shown before import.
      final Finder importBtn =
          find.byKey(const ValueKey<String>('studio_import_media_btn'));
      expect(importBtn, findsOneWidget);
      expect(
        find.byKey(const ValueKey<String>('studio_imported_media_badge')),
        findsNothing,
      );

      // Tap Import Media -> opens in-app fallback dialog.
      await tester.tap(importBtn);
      await tester.pumpAndSettle();
      expect(
        find.byKey(const ValueKey<String>('media_import_path_field')),
        findsOneWidget,
      );

      // Enter traversal path -> shows inline validation error.
      await tester.enterText(
        find.byKey(const ValueKey<String>('media_import_path_field')),
        '../traversal.mp4',
      );
      await tester.tap(
        find.byKey(const ValueKey<String>('media_import_submit_btn')),
      );
      await tester.pumpAndSettle();
      expect(
        find.byKey(const ValueKey<String>('media_import_error_text')),
        findsOneWidget,
      );

      // Tap 1-click Import Sample MP4 -> generates & probes real MP4 via Rust FFI.
      await tester.tap(
        find.byKey(const ValueKey<String>('media_import_sample_btn')),
      );
      await tester.pumpAndSettle();

      // Dialog closes and compact probed-media info badge appears in toolbar.
      final Finder badge =
          find.byKey(const ValueKey<String>('studio_imported_media_badge'));
      expect(badge, findsOneWidget);
      expect(find.textContaining('320x180'), findsOneWidget);
      expect(find.textContaining('av01'), findsOneWidget);
    });

    testWidgets(
        'ProStudioWorkspace maintains zero overflow across 120x240 to 4K with Import Media wired',
        (WidgetTester tester) async {
      const List<Size> viewports = <Size>[
        Size(120, 240),
        Size(360, 640),
        Size(1920, 1080),
        Size(1280, 720),
        Size(3840, 2160),
      ];

      for (final Size vp in viewports) {
        final List<FlutterErrorDetails> errors = <FlutterErrorDetails>[];
        final FlutterExceptionHandler? prev = FlutterError.onError;
        FlutterError.onError = errors.add;

        tester.view.physicalSize = vp;
        tester.view.devicePixelRatio = 1.0;

        try {
          await tester.pumpWidget(
            MaterialApp(
              home: Scaffold(
                body: ProStudioWorkspace(
                  initialTab: ProInspectorTab.styles,
                  onTabChanged: (_) {},
                ),
              ),
            ),
          );
          await tester.pumpAndSettle();
        } finally {
          FlutterError.onError = prev;
        }

        expect(errors, isEmpty, reason: 'Overflow at ${vp.width}x${vp.height}');
        expect(tester.takeException(), isNull);
      }

      tester.view.resetPhysicalSize();
      tester.view.resetDevicePixelRatio();
    });
  });
}
