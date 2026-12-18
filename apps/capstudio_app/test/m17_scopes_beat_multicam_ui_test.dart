// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:io';

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/studio/beat_sync_montage_card.dart';
import 'package:capstudio_app/features/studio/multicam_director_card.dart';
import 'package:capstudio_app/features/studio/pro_m7_inspector.dart';
import 'package:capstudio_app/features/studio/video_scopes_card.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

String _resolveBridgePath() {
  final String? envOverride = Platform.environment['CAPSTUDIO_BRIDGE_LIB'];
  if (envOverride != null && File(envOverride).existsSync()) {
    return envOverride;
  }
  final String cargoTarget =
      Platform.environment['CARGO_TARGET_DIR'] ?? '/tmp/cargo_target';
  for (final String candidate in <String>[
    '$cargoTarget/release/libcapstudio_bridge.so',
    '$cargoTarget/debug/libcapstudio_bridge.so',
  ]) {
    if (File(candidate).existsSync()) {
      return candidate;
    }
  }
  throw StateError('libcapstudio_bridge.so not found in $cargoTarget');
}

Widget _wrap(Widget child) => MaterialApp(
      theme: StudioPalettes.obsidianPro.toThemeData(),
      home: Scaffold(body: SingleChildScrollView(child: child)),
    );

void main() {
  late CapStudioEngineService engine;

  setUpAll(() {
    engine = CapStudioEngineService();
    expect(engine.initialize(libraryPath: _resolveBridgePath()), isTrue);
  });

  tearDownAll(() {
    engine.dispose();
  });

  test('Live FFI helpers return real Rust data and fail closed offline/invalid', () {
    final VideoScopesSnapshot scopes = computeVideoScopesFfi(
      engineService: engine,
      colorSpace: 'rec709',
    );
    expect(scopes.usedNativeFfi, isTrue);
    expect(scopes.ok, isTrue);
    expect(scopes.lumaAvg.length, 28);
    expect(scopes.peakLumaIre, greaterThan(50.0));

    final VideoScopesSnapshot badScopes = computeVideoScopesFfi(
      engineService: engine,
      colorSpace: 'invalid_matrix',
    );
    expect(badScopes.usedNativeFfi, isTrue);
    expect(badScopes.ok, isFalse);

    final VideoScopesSnapshot offlineScopes = computeVideoScopesFfi(
      engineService: null,
    );
    expect(offlineScopes.usedNativeFfi, isFalse);

    final BeatSyncSnapshot beats = detectBeatsFfi(
      engineService: engine,
      syntheticBpm: 120.0,
      sensitivity: 1.0,
      preferDownbeats: true,
    );
    expect(beats.usedNativeFfi, isTrue);
    expect(beats.ok, isTrue);
    expect((beats.estimatedBpm - 120.0).abs(), lessThanOrEqualTo(4.0));
    expect(beats.snappedCuts.length, 3);

    final BeatSyncSnapshot badBeats = detectBeatsFfi(
      engineService: engine,
      syntheticBpm: -10.0,
      sensitivity: 1.0,
      preferDownbeats: true,
    );
    expect(badBeats.ok, isFalse);

    final MulticamDirectorSnapshot multicam = planMulticamAutodirectFfi(
      engineService: engine,
      minShotDurationMs: 1500,
      wideOnOverlap: true,
      wideOnSilence: true,
    );
    expect(multicam.usedNativeFfi, isTrue);
    expect(multicam.ok, isTrue);
    expect(multicam.cuts.length, greaterThanOrEqualTo(3));
    expect(multicam.angleUsageMs.length, 3);

    final MulticamDirectorSnapshot badMulticam = planMulticamAutodirectFfi(
      engineService: engine,
      minShotDurationMs: 1500,
      wideOnOverlap: true,
      wideOnSilence: true,
      totalDurationMs: 0,
    );
    expect(badMulticam.ok, isFalse);
  });

  testWidgets('VideoScopesCard switches all 4 scope modes and Rec.709/BT.2020 live',
      (WidgetTester tester) async {
    await tester.pumpWidget(_wrap(VideoScopesCard(engineService: engine)));
    await tester.pumpAndSettle();

    expect(find.byKey(const ValueKey<String>('m17_video_scopes_card')), findsOneWidget);
    expect(find.text('● Rust FFI'), findsOneWidget);
    expect(find.textContaining('REC709'), findsOneWidget);

    for (final String mode in const <String>['parade', 'vectorscope', 'histogram', 'waveform']) {
      await tester.tap(find.byKey(ValueKey<String>('m17_scope_mode_$mode')));
      await tester.pumpAndSettle();
    }

    await tester.tap(find.byKey(const ValueKey<String>('m17_scope_cs_bt2020')));
    await tester.pumpAndSettle();
    expect(find.textContaining('BT2020'), findsOneWidget);
  });

  testWidgets('BeatSyncMontageCard updates BPM presets & downbeat toggle live',
      (WidgetTester tester) async {
    await tester.pumpWidget(_wrap(BeatSyncMontageCard(engineService: engine)));
    await tester.pumpAndSettle();

    expect(find.byKey(const ValueKey<String>('m17_beat_sync_card')), findsOneWidget);
    expect(find.text('● Rust FFI'), findsOneWidget);
    expect(find.textContaining('BPM'), findsWidgets);

    await tester.tap(find.byKey(const ValueKey<String>('m17_bpm_90')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey<String>('m17_beats_downbeat_switch')));
    await tester.pumpAndSettle();
    expect(find.textContaining('cuts'), findsOneWidget);
  });

  testWidgets('MulticamDirectorCard toggles wide-shot switches live via Rust FFI',
      (WidgetTester tester) async {
    await tester.pumpWidget(_wrap(MulticamDirectorCard(engineService: engine)));
    await tester.pumpAndSettle();

    expect(find.byKey(const ValueKey<String>('m17_multicam_card')), findsOneWidget);
    expect(find.text('● Rust FFI'), findsOneWidget);
    expect(find.textContaining('cuts'), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey<String>('m17_multicam_overlap_switch')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey<String>('m17_multicam_silence_switch')));
    await tester.pumpAndSettle();
    expect(find.textContaining('angles'), findsOneWidget);
  });

  for (final Size vp in const <Size>[
    Size(120, 240),
    Size(360, 640),
    Size(1920, 1080),
    Size(3840, 2160),
  ]) {
    testWidgets(
      'ProM7Inspector with M17.6 Scopes/BeatSync/Multicam has zero overflow at ${vp.width.round()}x${vp.height.round()}',
      (WidgetTester tester) async {
        tester.view.physicalSize = vp;
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.reset);

        for (final ProM7Tab tab in const <ProM7Tab>[
          ProM7Tab.lutFx,
          ProM7Tab.audio,
          ProM7Tab.reframe,
        ]) {
          await tester.pumpWidget(
            MaterialApp(
              theme: StudioPalettes.obsidianPro.toThemeData(),
              home: Scaffold(
                body: ProM7Inspector(initialTab: tab, engineService: engine),
              ),
            ),
          );
          await tester.pumpAndSettle();
          expect(tester.takeException(), isNull);
        }
      },
    );
  }
}
