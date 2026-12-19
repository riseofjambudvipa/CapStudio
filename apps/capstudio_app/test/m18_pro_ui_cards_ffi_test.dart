// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:io';

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/ffi/capstudio_native_bridge.dart';
import 'package:capstudio_app/core/theme/studio_glass.dart';
import 'package:capstudio_app/features/studio/hsl_power_window_card.dart';
import 'package:capstudio_app/features/studio/motion_tracker_card.dart';
import 'package:capstudio_app/features/studio/parametric_eq_deesser_card.dart';
import 'package:capstudio_app/features/studio/pro_m7_inspector.dart';
import 'package:capstudio_app/features/studio/time_remap_card.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

String _resolveBridgeLib() {
  final String? explicit = Platform.environment['CAPSTUDIO_BRIDGE_LIB'];
  if (explicit != null && explicit.isNotEmpty && File(explicit).existsSync()) {
    return explicit;
  }
  final String cargoTarget = Platform.environment['CARGO_TARGET_DIR'] ?? '';
  final String libName = Platform.isWindows
      ? 'capstudio_bridge.dll'
      : Platform.isMacOS
          ? 'libcapstudio_bridge.dylib'
          : 'libcapstudio_bridge.so';
  final List<String> candidates = <String>[
    if (cargoTarget.isNotEmpty) '$cargoTarget/debug/deps/$libName',
    if (cargoTarget.isNotEmpty) '$cargoTarget/debug/$libName',
    if (cargoTarget.isNotEmpty) '$cargoTarget/release/$libName',
    libName,
  ];
  for (final String path in candidates) {
    if (File(path).existsSync()) return path;
  }
  throw StateError('Unable to locate $libName in $candidates');
}

Widget _wrapInspector({
  required ProM7Tab tab,
  CapStudioEngineService? service,
}) {
  return MaterialApp(
    theme: ThemeData.dark(),
    home: Scaffold(
      backgroundColor: StudioTokens.bgCanvas,
      body: Padding(
        padding: const EdgeInsets.all(6),
        child: ProM7Inspector(key: ValueKey<ProM7Tab>(tab), initialTab: tab, engineService: service),
      ),
    ),
  );
}

void main() {
  late CapStudioNativeBridge bridge;
  late CapStudioEngineService service;

  setUpAll(() {
    bridge = CapStudioNativeBridge.open(libraryPath: _resolveBridgeLib());
    service = CapStudioEngineService(bridge);
  });

  tearDownAll(() {
    service.dispose();
  });

  group('M18.7 Live Rust FFI & Offline Fallback Helpers', () {
    test('probeTimeRemapFfi runs live Rust FFI and falls back cleanly offline', () {
      final TimeRemapUiSnapshot live = probeTimeRemapFfi(
        engineService: service,
        preset: TimeRemapPreset.heroRamp,
        blendMode: TimeRemapBlendUi.opticalFlowHint,
        peakSpeed: 2.5,
        sourceDurationS: 8.0,
        preserveAudioPitch: true,
      );
      expect(live.usedNativeFfi, isTrue);
      expect(live.ok, isTrue);
      expect(live.mode, 'OpticalFlowHint');
      expect(live.sampleCount, 9);
      expect(live.statusLine, contains('● Rust FFI'));

      final TimeRemapUiSnapshot offline = probeTimeRemapFfi(
        engineService: null,
        preset: TimeRemapPreset.freezeHold,
        blendMode: TimeRemapBlendUi.frameBlend,
        peakSpeed: 1.0,
        sourceDurationS: 5.0,
        preserveAudioPitch: false,
      );
      expect(offline.usedNativeFfi, isFalse);
      expect(offline.ok, isFalse);
      expect(offline.statusLine, startsWith('Offline'));
    });

    test('probeHslPowerWindowFfi validates WGSL in Rust and handles offline/negative', () {
      final HslPowerWindowUiSnapshot live = probeHslPowerWindowFfi(
        engineService: service,
        shape: PowerWindowShapeUi.ellipse,
        hueCenterDeg: 24.0,
        hueWidthDeg: 35.0,
        feather: 0.1,
        saturation: 1.25,
        mix: 0.85,
        invertMatte: false,
        matteView: false,
      );
      expect(live.usedNativeFfi, isTrue);
      expect(live.ok, isTrue);
      expect(live.wgslValidated, isTrue);
      expect(live.statusLine, contains('WGSL Naga OK'));

      final HslPowerWindowUiSnapshot bad = probeHslPowerWindowFfi(
        engineService: service,
        shape: PowerWindowShapeUi.ellipse,
        hueCenterDeg: 24.0,
        hueWidthDeg: 250.0, // invalid (> 180.0)
        feather: 0.1,
        saturation: 1.0,
        mix: 1.0,
        invertMatte: false,
        matteView: false,
      );
      expect(bad.usedNativeFfi, isTrue);
      expect(bad.ok, isFalse);
      expect(bad.statusLine, startsWith('Error:'));

      final HslPowerWindowUiSnapshot offline = probeHslPowerWindowFfi(
        engineService: null,
        shape: PowerWindowShapeUi.linearGradient,
        hueCenterDeg: 180.0,
        hueWidthDeg: 30.0,
        feather: 0.1,
        saturation: 1.0,
        mix: 0.5,
        invertMatte: true,
        matteView: true,
      );
      expect(offline.usedNativeFfi, isFalse);
      expect(offline.statusLine, startsWith('Offline'));
    });

    test('probeParametricEqDeEsserFfi runs live 5-band EQ + de-esser & fails closed on invalid', () {
      final ParametricEqUiSnapshot live = probeParametricEqDeEsserFfi(
        engineService: service,
        hpfHz: 85.0,
        presenceGainDb: 2.5,
        deEsserThresholdDb: -24.0,
        deEsserMaxReductionDb: 12.0,
        matchRoomTone: true,
      );
      expect(live.usedNativeFfi, isTrue);
      expect(live.ok, isTrue);
      expect(live.processedSampleCount, 512);
      expect(live.statusLine, contains('● Rust FFI'));

      final ParametricEqUiSnapshot bad = probeParametricEqDeEsserFfi(
        engineService: service,
        hpfHz: 99999.0, // invalid > Nyquist
        presenceGainDb: 0.0,
        deEsserThresholdDb: -24.0,
        deEsserMaxReductionDb: 10.0,
        matchRoomTone: false,
      );
      expect(bad.usedNativeFfi, isTrue);
      expect(bad.ok, isFalse);
      expect(bad.statusLine, startsWith('Error:'));

      final ParametricEqUiSnapshot offline = probeParametricEqDeEsserFfi(
        engineService: null,
        hpfHz: 80.0,
        presenceGainDb: 1.0,
        deEsserThresholdDb: -24.0,
        deEsserMaxReductionDb: 10.0,
        matchRoomTone: false,
      );
      expect(offline.usedNativeFfi, isFalse);
      expect(offline.statusLine, startsWith('Offline'));
    });

    test('probeMotionTrack2dFfi tracks 1-point & 2-point planar and handles offline/negative', () {
      final MotionTrackerUiSnapshot single = probeMotionTrack2dFfi(
        engineService: service,
        mode: MotionTrackModeUi.singlePoint,
        patchRadiusPx: 2,
        searchRadiusPx: 5,
        minConfidence: 0.5,
      );
      expect(single.usedNativeFfi, isTrue);
      expect(single.ok, isTrue);
      expect(single.mode, 'single_point');
      expect(single.frameCount, 4);

      final MotionTrackerUiSnapshot planar = probeMotionTrack2dFfi(
        engineService: service,
        mode: MotionTrackModeUi.twoPointSimilarity,
        patchRadiusPx: 2,
        searchRadiusPx: 5,
        minConfidence: 0.5,
      );
      expect(planar.usedNativeFfi, isTrue);
      expect(planar.ok, isTrue);
      expect(planar.mode, 'two_point_similarity');
      expect(planar.frameCount, 4);

      final MotionTrackerUiSnapshot bad = probeMotionTrack2dFfi(
        engineService: service,
        mode: MotionTrackModeUi.singlePoint,
        patchRadiusPx: 0, // invalid
        searchRadiusPx: 5,
        minConfidence: 0.5,
      );
      expect(bad.usedNativeFfi, isTrue);
      expect(bad.ok, isFalse);
      expect(bad.statusLine, startsWith('Error:'));

      final MotionTrackerUiSnapshot offline = probeMotionTrack2dFfi(
        engineService: null,
        mode: MotionTrackModeUi.singlePoint,
        patchRadiusPx: 2,
        searchRadiusPx: 4,
        minConfidence: 0.5,
      );
      expect(offline.usedNativeFfi, isFalse);
      expect(offline.statusLine, startsWith('Offline'));
    });
  });

  group('M18.7 Interactive ProM7Inspector Wiring & Live Rust FFI', () {
    testWidgets('All 4 M18 cards respond to taps and display live Rust FFI status',
        (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 900);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);

      // 1. Curves tab -> TimeRemapCard
      await tester.pumpWidget(_wrapInspector(tab: ProM7Tab.curves, service: service));
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey<String>('m18_time_remap_card')), findsOneWidget);
      final Finder modeChip = find.byKey(const ValueKey<String>('m18_time_remap_mode_FrameBlend'));
      await tester.ensureVisible(modeChip);
      await tester.tap(modeChip);
      await tester.pumpAndSettle();
      expect(
        tester.widget<Text>(find.byKey(const ValueKey<String>('m18_time_remap_status'))).data,
        contains('FrameBlend'),
      );

      // 2. LUT & FX tab -> HslPowerWindowCard
      await tester.pumpWidget(_wrapInspector(tab: ProM7Tab.lutFx, service: service));
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey<String>('m18_hsl_window_card')), findsOneWidget);
      final Finder roundedShape = find.byKey(const ValueKey<String>('m18_hsl_shape_RoundedRect'));
      await tester.ensureVisible(roundedShape);
      await tester.tap(roundedShape);
      await tester.pumpAndSettle();
      expect(
        tester.widget<Text>(find.byKey(const ValueKey<String>('m18_hsl_window_status'))).data,
        contains('WGSL Naga OK'),
      );

      // 3. Audio tab -> ParametricEqDeesserCard
      await tester.pumpWidget(_wrapInspector(tab: ProM7Tab.audio, service: service));
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey<String>('m18_eq_deesser_card')), findsOneWidget);
      final Finder shortsPreset = find.byKey(const ValueKey<String>('m18_eq_preset_shorts'));
      await tester.ensureVisible(shortsPreset);
      await tester.tap(shortsPreset);
      await tester.pumpAndSettle();
      expect(
        tester.widget<Text>(find.byKey(const ValueKey<String>('m18_eq_deesser_status'))).data,
        contains('● Rust FFI'),
      );

      // 4. Reframe tab -> MotionTrackerCard
      await tester.pumpWidget(_wrapInspector(tab: ProM7Tab.reframe, service: service));
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey<String>('m18_motion_tracker_card')), findsOneWidget);
      final Finder planarChip = find.byKey(const ValueKey<String>('m18_tracker_mode_two_point_similarity'));
      await tester.ensureVisible(planarChip);
      await tester.tap(planarChip);
      await tester.pumpAndSettle();
      expect(
        tester.widget<Text>(find.byKey(const ValueKey<String>('m18_motion_tracker_status'))).data,
        contains('two_point_similarity'),
      );
    });
  });

  group('M18.7 4-Viewport Zero-Overflow Matrix (120x240 to 3840x2160)', () {
    const List<Size> viewports = <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1920, 1080),
      Size(3840, 2160),
    ];

    for (final Size vp in viewports) {
      testWidgets(
        'All 4 M18 tabs in ProM7Inspector render overflow-free at ${vp.width.round()}x${vp.height.round()}',
        (WidgetTester tester) async {
          tester.view.physicalSize = vp;
          tester.view.devicePixelRatio = 1.0;
          addTearDown(tester.view.resetPhysicalSize);

          for (final ProM7Tab tab in const <ProM7Tab>[
            ProM7Tab.curves,
            ProM7Tab.lutFx,
            ProM7Tab.audio,
            ProM7Tab.reframe,
          ]) {
            await tester.pumpWidget(_wrapInspector(tab: tab, service: service));
            await tester.pumpAndSettle();
            expect(tester.takeException(), isNull);
          }
        },
      );
    }
  });
}
