// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:io';

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/ffi/capstudio_ffi_models.dart';
import 'package:capstudio_app/features/studio/pro_m7_ffi_adapter.dart';
import 'package:capstudio_app/features/studio/pro_m7_inspector.dart';
import 'package:capstudio_app/features/studio/pro_m7_painters.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

String _resolveBridgeLib() {
  final String? override = Platform.environment['CAPSTUDIO_BRIDGE_LIB'];
  if (override != null && File(override).existsSync()) return override;
  final String target =
      Platform.environment['CARGO_TARGET_DIR'] ?? '/tmp/cargo_target';
  for (final String p in <String>[
    '$target/release/libcapstudio_bridge.so',
    '$target/debug/libcapstudio_bridge.so',
  ]) {
    if (File(p).existsSync()) return p;
  }
  throw StateError('libcapstudio_bridge.so not found in $target');
}

void main() {
  test('ProM7FfiAdapter executes all 5 live M7 Rust C-ABI endpoints (positive & negative)', () {
    final CapStudioEngineService engine = CapStudioEngineService();
    expect(engine.initialize(libraryPath: _resolveBridgeLib()), isTrue);
    addTearDown(engine.dispose);

    final ProM7FfiAdapter adapter = ProM7FfiAdapter(engine);
    expect(adapter.isNativeReady, isTrue);

    // 1. Keyframe curve evaluation (Bézier + Spring)
    final ProM7CurveTelemetry bezier = adapter.evalCurve(
      const ProM7CurvePreset('ease_out', 'Ease Out', false, y1: 1.0, y2: 1.0),
      0.65,
    );
    expect(bezier.usedNativeFfi, isTrue);
    expect(bezier.statusLabel, contains('Rust FFI'));

    final ProM7CurveTelemetry spring = adapter.evalCurve(
      const ProM7CurvePreset('spring_snap', 'Snappy Spring', true, k: 260, c: 22),
      0.8,
    );
    expect(spring.usedNativeFfi, isTrue);
    expect(spring.midpointValue.isFinite, isTrue);

    // 2 & 3. 3D .cube LUT validation + WGSL GPU transitions list
    final ProM7LutFxTelemetry lutFx = adapter.evaluateLutAndTransitions(
      lutTitle: 'Cinema Warm',
      intensity: 0.85,
      transitionId: 'crossfade',
    );
    expect(lutFx.usedNativeFfi, isTrue);
    expect(lutFx.transitionCount, 4);
    expect(lutFx.activeWgslBytes, greaterThan(0));
    expect(lutFx.fitsMobileVram, isTrue);

    // Negative: malformed .cube LUT rejected fail-closed by Rust
    final CubeLutValidationResult badLut = adapter.validateCustomCubeLut('NOT_A_VALID_CUBE');
    expect(badLut.ok, isFalse);

    // 4. EBU R128 2-Pass Audio Mastering + Sidechain Ducking
    final ProM7AudioTelemetry ytAudio = adapter.previewAudioMastering(
      lufsTarget: -14,
      duckingDb: -12.0,
    );
    expect(ytAudio.usedNativeFfi, isTrue);
    expect(ytAudio.targetLufs, -14.0);

    final ProM7AudioTelemetry podAudio = adapter.previewAudioMastering(
      lufsTarget: -16,
      duckingDb: -15.0,
    );
    expect(podAudio.usedNativeFfi, isTrue);
    expect(podAudio.targetLufs, -16.0);

    // 5. 9:16 Smart Auto-Reframe (1-Euro Filter)
    final ProM7ReframeTelemetry reframe = adapter.previewAutoReframe(
      enabled: true,
      smoothness: 0.72,
      shotSnap: true,
    );
    expect(reframe.usedNativeFfi, isTrue);
    expect(reframe.cropWidth, 608);
    expect(reframe.cropHeight, 1080);

    // Negative: uninitialized engine degrades cleanly to offline preview
    const ProM7FfiAdapter offline = ProM7FfiAdapter(null);
    expect(offline.isNativeReady, isFalse);
    expect(offline.validateCustomCubeLut('TITLE "X"').ok, isFalse);
    expect(
      offline.previewAudioMastering(lufsTarget: -14, duckingDb: -12).usedNativeFfi,
      isFalse,
    );
  });

  testWidgets('ProM7Inspector updates live Rust FFI status across all 4 tabs',
      (WidgetTester tester) async {
    final CapStudioEngineService engine = CapStudioEngineService();
    expect(engine.initialize(libraryPath: _resolveBridgeLib()), isTrue);
    addTearDown(engine.dispose);

    tester.view.physicalSize = const Size(420, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      MaterialApp(home: Scaffold(body: ProM7Inspector(engineService: engine))),
    );
    await tester.pumpAndSettle();

    // Tab 1: Curves
    expect(find.byKey(const ValueKey<String>('m7_curves_ffi_status')), findsOneWidget);
    expect(find.textContaining('Rust FFI · mid'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey<String>('m7_curve_preset_spring_snap')));
    await tester.pumpAndSettle();
    expect(find.textContaining('Rust FFI · mid'), findsOneWidget);

    // Tab 2: LUT & FX
    await tester.tap(find.text('LUT & FX'));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey<String>('m7_lutfx_ffi_status')), findsOneWidget);
    expect(find.textContaining('Rust FFI · 4 WGSL'), findsOneWidget);

    // Tab 3: Audio
    await tester.tap(find.text('Audio'));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey<String>('m7_audio_ffi_status')), findsOneWidget);
    expect(find.textContaining('Rust FFI · -14.0 LUFS'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey<String>('m7_lufs_16')));
    await tester.pumpAndSettle();
    expect(find.textContaining('Rust FFI · -16.0 LUFS'), findsOneWidget);

    // Tab 4: Reframe
    await tester.tap(find.text('Reframe'));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey<String>('m7_reframe_ffi_status')), findsOneWidget);
    expect(find.textContaining('Rust FFI · 608x1080'), findsOneWidget);
    expect(tester.takeException(), isNull);
  });

  for (final Size vp in const <Size>[Size(120, 240), Size(360, 640), Size(1920, 1080)]) {
    testWidgets('ProM7Inspector with live Rust FFI has zero overflow at ${vp.width.toInt()}x${vp.height.toInt()}',
        (WidgetTester tester) async {
      final CapStudioEngineService engine = CapStudioEngineService();
      expect(engine.initialize(libraryPath: _resolveBridgeLib()), isTrue);
      addTearDown(engine.dispose);

      tester.view.physicalSize = vp;
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.reset);

      for (final ProM7Tab tab in const <ProM7Tab>[
        ProM7Tab.curves,
        ProM7Tab.lutFx,
        ProM7Tab.audio,
        ProM7Tab.reframe,
      ]) {
        await tester.pumpWidget(
          MaterialApp(
            home: Scaffold(body: ProM7Inspector(initialTab: tab, engineService: engine)),
          ),
        );
        await tester.pumpAndSettle();
        expect(tester.takeException(), isNull);
      }
    });
  }
}
