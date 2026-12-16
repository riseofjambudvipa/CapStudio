// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Live Rust Preview & Waveform Canvas FFI Test Suite (M9.5)
// Module:      apps/capstudio_app/test/live_preview_waveform_ffi_test.dart
// Purpose:     Verifies real libcapstudio_bridge.so RGBA frame rendering into
//              ProStudioPreviewStage (RawImage + Rust GPU/Fallback badge +
//              ui.Image disposal), real FFI waveform peak extraction & painting
//              in ProStudioTimelineDock, and zero overflow at 120x240 & 1280x800.
// Platforms:   Linux (real native C-ABI bridge)
// Invariants:  package:material_ui/material_ui.dart only; strictly <500 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'dart:io';
import 'dart:math' as math;
import 'dart:ui' as ui;

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/features/editor/editor_studio_controller.dart';
import 'package:capstudio_app/features/studio/caption_style_cards.dart';
import 'package:capstudio_app/features/studio/pro_studio_stage.dart';
import 'package:capstudio_app/features/studio/pro_studio_timeline.dart';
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
    if (File(candidate).existsSync()) return candidate;
  }
  throw StateError(
    'Compiled libcapstudio_bridge.so not found in $candidates.',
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

Future<void> _pumpUntilFound(
  WidgetTester tester,
  Finder finder, {
  int maxAttempts = 20,
}) async {
  for (int i = 0; i < maxAttempts; i++) {
    await tester.runAsync(() async {
      await Future<void>.delayed(const Duration(milliseconds: 25));
    });
    await tester.pump();
    if (finder.evaluate().isNotEmpty) return;
  }
}

void main() {
  late String libPath;
  late Directory tempDir;
  late File sampleWav;

  setUpAll(() {
    libPath = _resolveCompiledBridgePath();
    tempDir = Directory.systemTemp.createTempSync('capstudio_m95_ffi_');
    sampleWav = _writeTestSineWav(tempDir, 'tone_440hz.wav');
  });

  tearDownAll(() {
    if (tempDir.existsSync()) {
      tempDir.deleteSync(recursive: true);
    }
  });

  group('Live Rust Preview Stage (Real FFI)', () {
    testWidgets(
      'renders real libcapstudio_bridge.so RGBA frames into RawImage, shows Rust GPU badge, updates on scrub/ratio, and disposes ui.Image cleanly',
      (WidgetTester tester) async {
        tester.view.physicalSize = const Size(1280, 800);
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);

        final CapStudioEngineService engine = CapStudioEngineService();
        addTearDown(engine.dispose);
        expect(engine.initialize(libraryPath: libPath), isTrue);

        final EditorStudioController controller = EditorStudioController();
        addTearDown(controller.dispose);
        StudioAspectRatio ratio = StudioAspectRatio.ratio9x16;

        await tester.pumpWidget(
          MaterialApp(
            home: Scaffold(
              body: StatefulBuilder(
                builder: (BuildContext _, StateSetter setState) {
                  return AnimatedBuilder(
                    animation: controller,
                    builder: (BuildContext _, Widget? _) {
                      return ProStudioPreviewStage(
                        controller: controller,
                        engineService: engine,
                        selectedPreset: kProCaptionPresets.first,
                        aspectRatio: ratio,
                        isPlaying: false,
                        onSelectAspectRatio: (StudioAspectRatio r) =>
                            setState(() => ratio = r),
                        onTogglePlay: () {},
                      );
                    },
                  );
                },
              ),
            ),
          ),
        );

        final Finder rawImageFinder =
            find.byKey(const ValueKey<String>('stage_rust_preview_image'));
        await _pumpUntilFound(tester, rawImageFinder);

        expect(rawImageFinder, findsOneWidget);
        expect(find.text('Rust GPU'), findsOneWidget);
        expect(find.text('Fallback'), findsNothing);

        final RawImage firstRaw = tester.widget<RawImage>(rawImageFinder);
        final ui.Image? firstImg = firstRaw.image;
        expect(firstImg, isNotNull);
        expect(firstImg!.width, equals(180));
        expect(firstImg.height, equals(320));

        // Scrub playhead -> renders a fresh frame and disposes previous ui.Image
        controller.setPlayheadMs(1200);
        await tester.runAsync(() async {
          await Future<void>.delayed(const Duration(milliseconds: 60));
        });
        await tester.pump();

        final RawImage scrubbedRaw = tester.widget<RawImage>(rawImageFinder);
        final ui.Image? scrubbedImg = scrubbedRaw.image;
        expect(scrubbedImg, isNotNull);
        expect(identical(scrubbedImg, firstImg), isFalse);
        expect(firstImg.debugDisposed, isTrue);

        // Switch aspect ratio to 16:9 -> renders 320x180 Rust frame
        await tester.tap(find.text('16:9'));
        await tester.pump();
        await tester.runAsync(() async {
          await Future<void>.delayed(const Duration(milliseconds: 60));
        });
        await tester.pump();

        final ui.Image? wideImg =
            tester.widget<RawImage>(rawImageFinder).image;
        expect(wideImg, isNotNull);
        expect(wideImg!.width, equals(320));
        expect(wideImg.height, equals(180));
        expect(scrubbedImg!.debugDisposed, isTrue);

        // Unmount stage -> disposes active ui.Image cleanly (zero leaks)
        await tester.pumpWidget(const MaterialApp(home: Scaffold()));
        await tester.pump();
        expect(wideImg.debugDisposed, isTrue);
      },
    );

    testWidgets(
      'displays Fallback badge when CapStudioEngineService is not initialized',
      (WidgetTester tester) async {
        tester.view.physicalSize = const Size(1280, 800);
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);

        final CapStudioEngineService uninitEngine = CapStudioEngineService();
        addTearDown(uninitEngine.dispose);
        final EditorStudioController controller = EditorStudioController();
        addTearDown(controller.dispose);

        await tester.pumpWidget(
          MaterialApp(
            home: Scaffold(
              body: ProStudioPreviewStage(
                controller: controller,
                engineService: uninitEngine,
                selectedPreset: kProCaptionPresets.first,
                aspectRatio: StudioAspectRatio.ratio9x16,
                isPlaying: false,
                onSelectAspectRatio: (_) {},
                onTogglePlay: () {},
              ),
            ),
          ),
        );
        await tester.pump();

        expect(find.text('Fallback'), findsOneWidget);
        expect(find.text('Rust GPU'), findsNothing);
        expect(
          find.byKey(const ValueKey<String>('stage_rust_preview_image')),
          findsNothing,
        );
      },
    );
  });

  group('Live Rust Waveform Timeline (Real FFI)', () {
    testWidgets(
      'extracts and renders real waveform peaks from audioPath via libcapstudio_bridge.so',
      (WidgetTester tester) async {
        tester.view.physicalSize = const Size(1280, 800);
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);

        final CapStudioEngineService engine = CapStudioEngineService();
        addTearDown(engine.dispose);
        expect(engine.initialize(libraryPath: libPath), isTrue);

        final EditorStudioController controller = EditorStudioController();
        addTearDown(controller.dispose);

        await tester.pumpWidget(
          MaterialApp(
            home: Scaffold(
              body: Center(
                child: ProStudioTimelineDock(
                  controller: controller,
                  onScrub: controller.setPlayheadMs,
                  audioPath: sampleWav.path,
                  engineService: engine,
                ),
              ),
            ),
          ),
        );

        final Finder liveWaveform =
            find.byKey(const ValueKey<String>('timeline_audio_waveform_live'));
        await _pumpUntilFound(tester, liveWaveform);
        expect(liveWaveform, findsOneWidget);
      },
    );

    testWidgets(
      'supports explicit liveWaveformPeaks override and falls back cleanly without audioPath',
      (WidgetTester tester) async {
        tester.view.physicalSize = const Size(1280, 800);
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);

        final EditorStudioController controller = EditorStudioController();
        addTearDown(controller.dispose);

        await tester.pumpWidget(
          MaterialApp(
            home: Scaffold(
              body: Center(
                child: ProStudioTimelineDock(
                  controller: controller,
                  onScrub: controller.setPlayheadMs,
                  liveWaveformPeaks: const <double>[0.2, 0.85, 0.5, 0.95, 0.3],
                ),
              ),
            ),
          ),
        );
        await tester.pump();
        expect(
          find.byKey(const ValueKey<String>('timeline_audio_waveform_live')),
          findsOneWidget,
        );

        await tester.pumpWidget(
          MaterialApp(
            home: Scaffold(
              body: Center(
                child: ProStudioTimelineDock(
                  controller: controller,
                  onScrub: controller.setPlayheadMs,
                ),
              ),
            ),
          ),
        );
        await tester.pump();
        expect(
          find.byKey(const ValueKey<String>('timeline_audio_waveform_fallback')),
          findsOneWidget,
        );
      },
    );
  });

  group('Zero-Overflow Viewport QA (120x240 & 1280x800)', () {
    for (final Size vp in const <Size>[Size(120, 240), Size(1280, 800)]) {
      testWidgets(
        'ProStudioPreviewStage & ProStudioTimelineDock have zero overflow at ${vp.width.toInt()}x${vp.height.toInt()}',
        (WidgetTester tester) async {
          final List<FlutterErrorDetails> errors = <FlutterErrorDetails>[];
          final FlutterExceptionHandler? prev = FlutterError.onError;
          FlutterError.onError = errors.add;

          tester.view.physicalSize = vp;
          tester.view.devicePixelRatio = 1.0;
          addTearDown(tester.view.resetPhysicalSize);
          addTearDown(tester.view.resetDevicePixelRatio);

          final CapStudioEngineService engine = CapStudioEngineService();
          addTearDown(engine.dispose);
          expect(engine.initialize(libraryPath: libPath), isTrue);

          final EditorStudioController controller = EditorStudioController();
          addTearDown(controller.dispose);

          try {
            await tester.pumpWidget(
              MaterialApp(
                home: Scaffold(
                  body: ProStudioPreviewStage(
                    controller: controller,
                    engineService: engine,
                    selectedPreset: kProCaptionPresets.first,
                    aspectRatio: StudioAspectRatio.ratio9x16,
                    isPlaying: false,
                    onSelectAspectRatio: (_) {},
                    onTogglePlay: () {},
                  ),
                ),
              ),
            );
            await tester.runAsync(() async {
              await Future<void>.delayed(const Duration(milliseconds: 50));
            });
            await tester.pump();

            await tester.pumpWidget(
              MaterialApp(
                home: Scaffold(
                  body: Center(
                    child: ProStudioTimelineDock(
                      controller: controller,
                      onScrub: controller.setPlayheadMs,
                      audioPath: sampleWav.path,
                      engineService: engine,
                    ),
                  ),
                ),
              ),
            );
            await tester.runAsync(() async {
              await Future<void>.delayed(const Duration(milliseconds: 50));
            });
            await tester.pump();
          } finally {
            FlutterError.onError = prev;
          }

          expect(errors, isEmpty);
          expect(tester.takeException(), isNull);
        },
      );
    }
  });
}
