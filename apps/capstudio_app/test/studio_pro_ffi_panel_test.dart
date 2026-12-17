// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors
// =============================================================================
// CapStudio — Live Studio Pro FFI & RetentionVoicePanel E2E Test Suite (M14.2)
// Module:      apps/capstudio_app/test/studio_pro_ffi_panel_test.dart
// Purpose:     Verifies dart:ffi bindings for enhanceVoicePreview,
//              analyzeRetention, and probeFrameCache (positive + negative) plus
//              RetentionVoicePanel live Rust FFI sync and graceful fallback.
// =============================================================================

import 'dart:io';

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/ffi/capstudio_native_bridge.dart';
import 'package:capstudio_app/features/studio/retention_voice_ffi_adapter.dart';
import 'package:capstudio_app/features/studio/retention_voice_panel.dart';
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
  throw StateError('Compiled libcapstudio_bridge.so not found in $candidates');
}

void main() {
  late String libPath;
  late CapStudioEngineService engine;

  setUpAll(() {
    libPath = _resolveCompiledBridgePath();
    engine = CapStudioEngineService();
    expect(engine.initialize(libraryPath: libPath), isTrue, reason: engine.lastError);
  });

  tearDownAll(() {
    engine.dispose();
  });

  group('Studio Pro Live dart:ffi Bindings (M14.2)', () {
    test('enhanceVoicePreview processes real PCM and fails closed on invalid sample rate', () {
      final List<double> pcm = StudioProFfiAdapter.buildProbePcm(sampleRateHz: 16000, count: 1024);
      final Map<String, Object?> okResp = engine.enhanceVoicePreview(<String, Object?>{
        'preset': 'shorts_crisp',
        'sample_rate_hz': 16000,
        'samples': pcm,
        'include_output_samples': true,
      });
      expect(okResp['ok'], isTrue, reason: okResp.toString());
      expect(okResp['brickwall_safe'], isTrue);
      final Map<String, Object?> report = okResp['report']! as Map<String, Object?>;
      expect(report['samples_processed'], equals(1024));
      expect((report['peak_dbfs']! as num).toDouble(), lessThanOrEqualTo(0.001));
      expect((okResp['output_samples']! as List<Object?>).length, equals(1024));

      // Negative: invalid sample rate fails closed.
      final Map<String, Object?> badResp = engine.enhanceVoicePreview(<String, Object?>{
        'preset': 'podcast_warm',
        'sample_rate_hz': 500,
        'samples': <double>[0.1, 0.2],
      });
      expect(badResp['ok'], isFalse);
      expect(badResp['error'], isNotNull);
    });

    test('analyzeRetention computes real scores/suggestions and rejects zero duration', () {
      final Map<String, Object?> okResp = engine.analyzeRetention(<String, Object?>{
        'duration_ms': 12000,
        'platform': 'YoutubeShorts',
        'words': StudioProFfiAdapter.defaultRetentionWords,
        'events': const <Map<String, Object?>>[
          <String, Object?>{'timestamp_ms': 8500, 'kind': 'Cut'},
        ],
      });
      expect(okResp['ok'], isTrue, reason: okResp.toString());
      final Map<String, Object?> report = okResp['report']! as Map<String, Object?>;
      expect((report['dead_air_ms']! as num).toInt(), greaterThanOrEqualTo(2500));
      expect((report['suggestions']! as List<Object?>), isNotEmpty);

      // Negative: zero duration fails closed.
      final Map<String, Object?> badResp = engine.analyzeRetention(<String, Object?>{
        'duration_ms': 0,
        'platform': 'TikTok',
        'words': const <Object?>[],
        'events': const <Object?>[],
      });
      expect(badResp['ok'], isFalse);
    });

    test('probeFrameCache validates Linux DMA-BUF 4K admission and blocks paused Android scrub', () {
      final Map<String, Object?> okResp = engine.probeFrameCache(<String, Object?>{
        'platform': 'Linux',
        'velocity_x': 1.0,
        'playhead_frame': 10,
        'clip_id': 'clip-uhd',
        'pts_num': 10,
        'pts_den': 60,
        'submission_id': 7,
        'admissions': <Map<String, Object?>>[
          <String, Object?>{
            'key': <String, Object?>{
              'clip_id': 'clip-uhd',
              'pts_num': 10,
              'pts_den': 60,
              'tier': 'Playback4k',
            },
            'width': 4440,
            'height': 2160,
            'format': 'Nv12Biplanar8',
            'handle': <String, Object?>{
              'VaApiDmaBuf': <String, Object?>{
                'dma_buf_fd': 12,
                'va_surface_id': 4,
                'drm_modifier': 0,
                'y_stride': 4440,
                'uv_stride': 4440,
              },
            },
            'frame_index': 10,
            'is_keyframe': true,
            'submission_id': 7,
          },
        ],
      });
      expect(okResp['ok'], isTrue, reason: okResp.toString());
      expect(okResp['within_128mib_budget'], isTrue);
      final Map<String, Object?> outcome = okResp['outcome']! as Map<String, Object?>;
      expect(outcome['cache_hit'], isTrue);

      // Negative: paused Android surface fails closed.
      final Map<String, Object?> pausedResp = engine.probeFrameCache(<String, Object?>{
        'platform': 'Android',
        'velocity_x': 3.5,
        'playhead_frame': 20,
        'clip_id': 'clip-android',
        'pts_num': 20,
        'pts_den': 60,
        'simulate_surface_pause': true,
      });
      expect(pausedResp['ok'], isFalse);
    });
  });

  group('RetentionVoicePanel Live Rust FFI & Fallback Widget E2E', () {
    test('controller syncs real Rust retention & voice metrics and falls back cleanly without FFI', () {
      final RetentionVoiceController liveCtrl = RetentionVoiceController(engineService: engine);
      expect(liveCtrl.engineBackend, equals(StudioProBackend.rustNativeFfi));
      expect(liveCtrl.syncRetentionFromEngine(), isTrue);
      expect(liveCtrl.deadAirMs, greaterThanOrEqualTo(2500));
      expect(liveCtrl.suggestions.first.id, startsWith('rust_'));

      expect(liveCtrl.syncVoicePreviewFromEngine(), isTrue);
      expect(liveCtrl.nativeSamplesProcessed, equals(1024));
      expect(liveCtrl.nativePeakDbfs, isNotNull);

      // Graceful fallback when engineService is null (Web/uninitialized).
      final RetentionVoiceController fallbackCtrl = RetentionVoiceController();
      expect(fallbackCtrl.engineBackend, equals(StudioProBackend.localFallback));
      expect(fallbackCtrl.syncRetentionFromEngine(), isFalse);
      expect(fallbackCtrl.syncVoicePreviewFromEngine(), isFalse);
      expect(fallbackCtrl.estimatedSnrGainDb, greaterThan(0.0));
    });

    testWidgets('renders Rust FFI badge, runs live Analyze & Preview DSP, and has zero overflow',
        (WidgetTester tester) async {
      final List<FlutterErrorDetails> errors = <FlutterErrorDetails>[];
      final FlutterExceptionHandler? prev = FlutterError.onError;
      FlutterError.onError = errors.add;
      try {
        for (final Size viewport in const <Size>[Size(120, 240), Size(1280, 720)]) {
          tester.view.physicalSize = viewport;
          tester.view.devicePixelRatio = 1.0;

          await tester.pumpWidget(
            MaterialApp(
              home: Scaffold(
                body: RetentionVoicePanel(engineService: engine),
              ),
            ),
          );
          await tester.pumpAndSettle();

          expect(find.text('Rust FFI'), findsOneWidget);
          final Finder syncBtn = find.byKey(const ValueKey<String>('rv_sync_rust_btn'));
          await tester.ensureVisible(syncBtn);
          await tester.tap(syncBtn);
          await tester.pumpAndSettle();

          // Switch to Voice Enhance and trigger live Rust DSP preview.
          final Finder voiceTab = find.text('Voice Enhance');
          await tester.ensureVisible(voiceTab);
          await tester.tap(voiceTab);
          await tester.pumpAndSettle();
          await tester.ensureVisible(syncBtn);
          await tester.tap(syncBtn);
          await tester.pumpAndSettle();
          expect(find.byKey(const ValueKey<String>('rv_snr_value_text')), findsOneWidget);
        }

        // Verify fallback badge renders when no native engine is attached.
        tester.view.physicalSize = const Size(360, 640);
        await tester.pumpWidget(const MaterialApp(home: Scaffold(body: RetentionVoicePanel())));
        await tester.pumpAndSettle();
        expect(find.text('Fallback'), findsOneWidget);
        expect(errors, isEmpty);
      } finally {
        FlutterError.onError = prev;
        tester.view.resetPhysicalSize();
        tester.view.resetDevicePixelRatio();
      }
    });
  });

  test('CapStudioNativeBridge exposes 49 bound symbols including Studio Pro FFI', () {
    expect(CapStudioNativeBridge.boundSymbolNames.length, equals(49));
    expect(
      CapStudioNativeBridge.boundSymbolNames,
      containsAll(<String>[
        'capstudio_enhance_voice_preview_json',
        'capstudio_analyze_retention_json',
        'capstudio_frame_cache_probe_json',
      ]),
    );
  });
}
