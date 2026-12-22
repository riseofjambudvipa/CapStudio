// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:io';

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/ffi/capstudio_native_bridge.dart';
import 'package:capstudio_app/core/theme/studio_glass.dart';
import 'package:capstudio_app/features/studio/assist_overlay_card.dart';
import 'package:capstudio_app/features/studio/film_emulation_card.dart';
import 'package:capstudio_app/features/studio/multiband_dynamics_card.dart';
import 'package:capstudio_app/features/studio/pro_m7_inspector.dart';
import 'package:capstudio_app/features/timeline/smart_cache_plan_card.dart';
import 'package:capstudio_app/features/timeline/timeline_screen.dart';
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
}) =>
    MaterialApp(
      theme: ThemeData.dark(),
      home: Scaffold(
        backgroundColor: StudioTokens.bgCanvas,
        body: Padding(
          padding: const EdgeInsets.all(6),
          child: ProM7Inspector(
            key: ValueKey<ProM7Tab>(tab),
            initialTab: tab,
            engineService: service,
          ),
        ),
      ),
    );

Widget _wrapTimeline({CapStudioEngineService? service}) => MaterialApp(
      theme: ThemeData.dark(),
      home: TimelineStudioScreen(engineService: service),
    );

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

  group('M20.7 Live Rust FFI & Offline Fallback Helpers', () {
    test('probeFilmEmulationFfi runs live Rust FFI and falls back offline', () {
      final FilmEmulationUiSnapshot live = probeFilmEmulationFfi(
        engineService: service,
        preset: FilmStockPreset.kodak2383,
        grainAmount: 0.08,
        halationIntensity: 0.45,
        vignetteStrength: 0.30,
        chromaticAberrationPx: 0.9,
      );
      expect(live.usedNativeFfi, isTrue);
      expect(live.ok, isTrue);
      expect(live.wgslValidated, isTrue);
      expect(live.outputRgbaLen, 16 * 16 * 4);
      expect(live.statusLine, contains('● Rust FFI'));

      final FilmEmulationUiSnapshot offline = probeFilmEmulationFfi(
        engineService: null,
        preset: FilmStockPreset.portra400,
        grainAmount: 0.05,
        halationIntensity: 0.25,
        vignetteStrength: 0.15,
        chromaticAberrationPx: 0.4,
      );
      expect(offline.usedNativeFfi, isFalse);
      expect(offline.ok, isFalse);
      expect(offline.statusLine, startsWith('Offline Fallback'));
    });

    test('probeAssistOverlayFfi supports all 3 modes and falls back offline', () {
      for (final AssistOverlayModeUi mode in AssistOverlayModeUi.values) {
        final AssistOverlayUiSnapshot live = probeAssistOverlayFfi(
          engineService: service,
          mode: mode,
          threshold: 0.9,
        );
        expect(live.usedNativeFfi, isTrue);
        expect(live.ok, isTrue);
        expect(live.mode, mode.wireValue);
        expect(live.statusLine, contains('● Rust FFI'));
      }

      final AssistOverlayUiSnapshot offline = probeAssistOverlayFfi(
        engineService: null,
        mode: AssistOverlayModeUi.focusPeaking,
        threshold: 0.5,
      );
      expect(offline.usedNativeFfi, isFalse);
      expect(offline.ok, isFalse);
      expect(offline.statusLine, startsWith('Offline Fallback'));
    });

    test('probeMultibandDynamicsFfi processes 3-band LR4 and handles invalid crossover', () {
      final MultibandDynamicsUiSnapshot live = probeMultibandDynamicsFfi(
        engineService: service,
        lowMidHz: 200.0,
        midHighHz: 2500.0,
        thresholdDb: -20.0,
        ratio: 3.0,
      );
      expect(live.usedNativeFfi, isTrue);
      expect(live.ok, isTrue);
      expect(live.maxGainReductionDb.length, 3);
      expect(live.statusLine, contains('● Rust FFI'));

      final MultibandDynamicsUiSnapshot bad = probeMultibandDynamicsFfi(
        engineService: service,
        lowMidHz: 4000.0,
        midHighHz: 1000.0, // invalid ordering
        thresholdDb: -20.0,
        ratio: 3.0,
      );
      expect(bad.usedNativeFfi, isTrue);
      expect(bad.ok, isFalse);
      expect(bad.statusLine, startsWith('Error:'));

      final MultibandDynamicsUiSnapshot offline = probeMultibandDynamicsFfi(
        engineService: null,
        lowMidHz: 200.0,
        midHighHz: 2500.0,
        thresholdDb: -18.0,
        ratio: 2.5,
      );
      expect(offline.usedNativeFfi, isFalse);
      expect(offline.statusLine, startsWith('Offline Fallback'));
    });

    test('probeSmartCachePlanFfi plans hits, dirty invalidation, and eviction', () {
      final SmartCachePlanUiSnapshot clean = probeSmartCachePlanFfi(
        engineService: service,
        maxBudgetMib: 96,
        markClipDirty: false,
      );
      expect(clean.usedNativeFfi, isTrue);
      expect(clean.ok, isTrue);
      expect(clean.hitRatio, closeTo(1.0, 0.01));
      expect(clean.dirtySegments, isEmpty);
      expect(clean.evictedSegments, contains('seg_stale'));

      final SmartCachePlanUiSnapshot dirty = probeSmartCachePlanFfi(
        engineService: service,
        maxBudgetMib: 48,
        markClipDirty: true,
      );
      expect(dirty.usedNativeFfi, isTrue);
      expect(dirty.ok, isTrue);
      expect(dirty.dirtySegments, contains('seg_main'));
      expect(dirty.hitRatio, lessThan(1.0));

      final SmartCachePlanUiSnapshot offline = probeSmartCachePlanFfi(
        engineService: null,
        maxBudgetMib: 96,
        markClipDirty: true,
      );
      expect(offline.usedNativeFfi, isFalse);
      expect(offline.statusLine, startsWith('Offline Fallback'));
    });
  });

  group('M20.7 Interactive Cards, Semantics & Live FFI Wiring', () {
    testWidgets('All 4 M19 cards expose non-empty Semantics and respond to taps',
        (WidgetTester tester) async {
      final SemanticsHandle semanticsHandle = tester.ensureSemantics();
      try {
        tester.view.physicalSize = const Size(1280, 1080);
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);

        // 1. LUT & FX tab -> FilmEmulationCard + AssistOverlayCard
        await tester.pumpWidget(_wrapInspector(tab: ProM7Tab.lutFx, service: service));
        await tester.pumpAndSettle();

        final Finder filmCard = find.byKey(const ValueKey<String>('m19_film_emulation_card'));
        expect(filmCard, findsOneWidget);
        expect(tester.getSemantics(filmCard).label, isNotEmpty);
        expect(
          tester.widget<Text>(find.byKey(const ValueKey<String>('m19_film_status'))).data,
          contains('● Rust FFI'),
        );
        final Finder triX = find.byKey(const ValueKey<String>('m19_film_preset_tri_x_400'));
        await tester.ensureVisible(triX);
        await tester.tap(triX);
        await tester.pumpAndSettle();
        expect(tester.getSemantics(filmCard).label, contains('Tri-X 400'));

        final Finder assistCard = find.byKey(const ValueKey<String>('m19_assist_overlay_card'));
        expect(assistCard, findsOneWidget);
        expect(tester.getSemantics(assistCard).label, isNotEmpty);
        final Finder peakingChip = find.byKey(const ValueKey<String>('m19_assist_mode_focus_peaking'));
        await tester.ensureVisible(peakingChip);
        await tester.tap(peakingChip);
        await tester.pumpAndSettle();
        expect(
          tester.widget<Text>(find.byKey(const ValueKey<String>('m19_assist_status'))).data,
          contains('focus_peaking'),
        );

        // 2. Audio tab -> MultibandDynamicsCard
        await tester.pumpWidget(_wrapInspector(tab: ProM7Tab.audio, service: service));
        await tester.pumpAndSettle();
        final Finder mbCard = find.byKey(const ValueKey<String>('m19_multiband_dynamics_card'));
        expect(mbCard, findsOneWidget);
        expect(tester.getSemantics(mbCard).label, isNotEmpty);
        expect(
          tester.widget<Text>(find.byKey(const ValueKey<String>('m19_multiband_status'))).data,
          contains('● Rust FFI'),
        );

        // 3. Timeline screen -> SmartCachePlanCard
        await tester.pumpWidget(_wrapTimeline(service: service));
        await tester.pumpAndSettle();
        final Finder cacheCard = find.byKey(const ValueKey<String>('m19_smart_cache_plan_card'));
        expect(cacheCard, findsOneWidget);
        expect(tester.getSemantics(cacheCard).label, isNotEmpty);
        final Finder dirtyToggle = find.byKey(const ValueKey<String>('m19_cache_dirty_toggle'));
        await tester.ensureVisible(dirtyToggle);
        await tester.tap(dirtyToggle);
        await tester.pumpAndSettle();
        expect(
          tester.widget<Text>(find.byKey(const ValueKey<String>('m19_smart_cache_status'))).data,
          contains('1 dirty'),
        );
      } finally {
        semanticsHandle.dispose();
      }
    });
  });

  group('M20.7 4-Viewport Zero-Overflow Matrix (120x240 to 3840x2160)', () {
    const List<Size> viewports = <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1920, 1080),
      Size(3840, 2160),
    ];

    for (final Size vp in viewports) {
      testWidgets(
        'M19 cards in ProM7Inspector & TimelineStudioScreen render overflow-free at ${vp.width.round()}x${vp.height.round()}',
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

          await tester.pumpWidget(_wrapTimeline(service: service));
          await tester.pumpAndSettle();
          expect(tester.takeException(), isNull);
        },
      );
    }
  });
}
