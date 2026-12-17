// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors
// =============================================================================
// CapStudio — Live 6-Platform NV12 4K60 Frame-Cache Ring FFI & Timeline E2E Tests
// Module:      apps/capstudio_app/test/frame_cache_live_ffi_test.dart
// =============================================================================

import 'dart:io';

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/features/timeline/frame_cache_ffi_adapter.dart';
import 'package:capstudio_app/features/timeline/timeline_screen.dart';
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
  late CapStudioEngineService engine;

  setUpAll(() {
    engine = CapStudioEngineService();
    expect(
      engine.initialize(libraryPath: _resolveCompiledBridgePath()),
      isTrue,
      reason: engine.lastError,
    );
  });

  tearDownAll(() {
    engine.dispose();
  });

  group('FrameCacheFfiAdapter Live Rust C-ABI Unit Tests', () {
    test('probes all 6 platforms with zero-copy handles under 128 MiB dual-tier cap', () {
      for (final FrameCachePlatform platform in FrameCachePlatform.values) {
        final FrameCacheProbeSnapshot slow = FrameCacheFfiAdapter.probe(
          engine: engine,
          platform: platform,
          scrubVelocity: 1.0,
          playheadFrame: 12,
        );
        expect(slow.backend, equals(FrameCacheBackend.rustNativeFfi));
        expect(slow.ok, isTrue, reason: '${platform.id}: ${slow.error}');
        expect(slow.within128MibBudget, isTrue);
        expect(slow.cacheHit, isTrue);
        expect(slow.isZeroCopyHandle, isTrue);
        expect(slow.scrubMode, equals('RealtimePlayback4k'));
        expect(slow.preferredTier, equals('Playback4k'));
        expect(slow.cancelPendingBpDecodes, isFalse);
        expect(slow.activeBytes, lessThanOrEqualTo(FrameCacheFfiAdapter.hardCapBytes));
        expect(slow.playback4kSlots, equals(1));
        expect(slow.scrub540pSlots, equals(1));

        final FrameCacheProbeSnapshot fast = FrameCacheFfiAdapter.probe(
          engine: engine,
          platform: platform,
          scrubVelocity: 4.0,
          playheadFrame: 12,
        );
        expect(fast.ok, isTrue, reason: '${platform.id} fast: ${fast.error}');
        expect(fast.within128MibBudget, isTrue);
        expect(fast.cacheHit, isTrue);
        expect(fast.scrubMode, equals('FastScrubProxy540p'));
        expect(fast.preferredTier, equals('ScrubProxy540p'));
        expect(fast.cancelPendingBpDecodes, isTrue);
      }
    });

    test('enforces <128 MiB cap across full 8x 4K + 32x 540p dual-tier ring', () {
      final FrameCacheProbeSnapshot full = FrameCacheFfiAdapter.probe(
        engine: engine,
        platform: FrameCachePlatform.linux,
        scrubVelocity: 1.0,
        playbackSlotCount: 8,
        scrubSlotCount: 32,
      );
      expect(full.ok, isTrue, reason: full.error);
      expect(full.within128MibBudget, isTrue);
      expect(full.playback4kSlots, equals(8));
      expect(full.scrub540pSlots, equals(32));
      expect(full.activeMib, greaterThan(110.0));
      expect(full.activeMib, lessThan(128.0));
    });

    test('Android and iOS surface pause fail closed in live Rust FFI', () {
      for (final FrameCachePlatform mobile in const <FrameCachePlatform>[
        FrameCachePlatform.android,
        FrameCachePlatform.ios,
      ]) {
        expect(mobile.isMobileSurfaceGuarded, isTrue);
        final FrameCacheProbeSnapshot paused = FrameCacheFfiAdapter.probe(
          engine: engine,
          platform: mobile,
          scrubVelocity: 3.5,
          surfacePaused: true,
        );
        expect(paused.backend, equals(FrameCacheBackend.rustNativeFfi));
        expect(paused.ok, isFalse);
        expect(paused.surfacePaused, isTrue);
        expect(paused.cacheHit, isFalse);
        expect(paused.activeBytes, equals(0));
        expect(paused.error, isNotNull);
      }
    });

    test('rejects invalid odd NV12 dimensions fail-closed', () {
      final FrameCacheProbeSnapshot odd = FrameCacheFfiAdapter.probe(
        engine: engine,
        platform: FrameCachePlatform.linux,
        width: 1921,
        height: 1080,
      );
      expect(odd.ok, isFalse);
      expect(odd.cacheHit, isFalse);
      expect(odd.error, isNotNull);
    });

    test('falls back cleanly to Offline when engine is null or uninitialized', () {
      final CapStudioEngineService uninit = CapStudioEngineService();
      addTearDown(uninit.dispose);

      for (final CapStudioEngineService? svc in <CapStudioEngineService?>[null, uninit]) {
        final FrameCacheProbeSnapshot snap = FrameCacheFfiAdapter.probe(
          engine: svc,
          platform: FrameCachePlatform.macos,
          scrubVelocity: 4.0,
        );
        expect(snap.backend, equals(FrameCacheBackend.offline));
        expect(snap.ok, isTrue);
        expect(snap.within128MibBudget, isTrue);
        expect(snap.preferredTier, equals('ScrubProxy540p'));
        expect(snap.isZeroCopyHandle, isFalse);

        final FrameCacheProbeSnapshot paused = FrameCacheFfiAdapter.probe(
          engine: svc,
          platform: FrameCachePlatform.android,
          surfacePaused: true,
        );
        expect(paused.backend, equals(FrameCacheBackend.offline));
        expect(paused.ok, isFalse);
        expect(paused.surfacePaused, isTrue);
        expect(paused.activeBytes, equals(0));
      }
    });
  });

  group('TimelineStudioScreen FrameCacheTelemetryCard Widget E2E', () {
    testWidgets('switches platform, velocity, and surface pause live in TimelineStudioScreen',
        (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 900);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      await tester.pumpWidget(
        MaterialApp(home: TimelineStudioScreen(engineService: engine)),
      );
      await tester.pumpAndSettle();

      expect(find.byKey(const Key('frame_cache_telemetry_card')), findsOneWidget);
      expect(find.text('Rust FFI'), findsOneWidget);
      expect(find.textContaining('VaApiDmaBuf'), findsOneWidget);
      expect(find.textContaining('Playback4k'), findsOneWidget);

      // Switch to 4.0x fast-scrub and verify 540p tier activation.
      final Finder fastChip = find.byKey(const Key('frame_cache_velocity_4x'));
      await tester.ensureVisible(fastChip);
      await tester.tap(fastChip);
      await tester.pumpAndSettle();
      expect(find.textContaining('ScrubProxy540p'), findsOneWidget);

      // Switch platform to Android and verify zero-copy AHardwareBuffer handle.
      final Finder androidChip = find.byKey(const Key('frame_cache_platform_android'));
      await tester.ensureVisible(androidChip);
      await tester.tap(androidChip);
      await tester.pumpAndSettle();
      expect(find.textContaining('AMediaCodecHardwareBuffer'), findsOneWidget);

      // Toggle surface pause on Android and verify fail-closed guard.
      final Finder pauseChip = find.byKey(const Key('frame_cache_surface_pause_toggle'));
      await tester.ensureVisible(pauseChip);
      await tester.tap(pauseChip);
      await tester.pumpAndSettle();
      expect(find.byKey(const Key('frame_cache_error_banner')), findsOneWidget);
      expect(find.textContaining('0.00 / 128 MiB'), findsOneWidget);

      // Unpause and verify live handle recovery.
      await tester.tap(pauseChip);
      await tester.pumpAndSettle();
      expect(find.byKey(const Key('frame_cache_error_banner')), findsNothing);
      expect(find.textContaining('AMediaCodecHardwareBuffer'), findsOneWidget);

      // Verify Offline badge when engineService is omitted.
      await tester.pumpWidget(const MaterialApp(home: TimelineStudioScreen()));
      await tester.pumpAndSettle();
      expect(find.text('Offline'), findsOneWidget);
      expect(tester.takeException(), isNull);
    });

    for (final Size viewport in const <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1920, 1080),
    ]) {
      testWidgets(
        'zero RenderFlex overflow at ${viewport.width.toInt()}x${viewport.height.toInt()}',
        (WidgetTester tester) async {
          final List<FlutterErrorDetails> errors = <FlutterErrorDetails>[];
          final FlutterExceptionHandler? prev = FlutterError.onError;
          FlutterError.onError = errors.add;
          tester.view.physicalSize = viewport;
          tester.view.devicePixelRatio = 1.0;

          try {
            await tester.pumpWidget(
              MaterialApp(home: TimelineStudioScreen(engineService: engine)),
            );
            await tester.pumpAndSettle();

            expect(find.byKey(const Key('frame_cache_telemetry_card')), findsOneWidget);
            expect(find.byKey(const Key('frame_cache_mib_usage')), findsOneWidget);
            expect(errors, isEmpty, reason: errors.map((FlutterErrorDetails e) => e.toString()).join('\n'));
            expect(tester.takeException(), isNull);
          } finally {
            FlutterError.onError = prev;
            tester.view.resetPhysicalSize();
            tester.view.resetDevicePixelRatio();
          }
        },
      );
    }
  });
}
