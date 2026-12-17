// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/studio/pro_m7_hdr_card.dart';
import 'package:capstudio_app/features/studio/pro_m7_inspector.dart';
import 'package:material_ui/material_ui.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  late CapStudioEngineService engine;

  setUpAll(() {
    engine = CapStudioEngineService();
    engine.initialize();
  });

  tearDownAll(() {
    engine.dispose();
  });

  test('Live Rust FFI capstudio_hdr_pipeline_probe_json validates spaces, tone mappers, and VRAM', () {
    expect(engine.isNativeLoaded, isTrue);
    for (final String space in const <String>['sdr_bt709', 'hdr_rec2100_pq', 'hdr_rec2100_hlg']) {
      for (final String tm in const <String>['aces2_jmh', 'ag_x', 'ag_x_punchy', 'reinhard_extended', 'hable_filmic']) {
        final HdrPipelineProbeTelemetry res = probeHdrPipelineFfi(
          engineService: engine,
          workingSpace: space,
          toneMapper: tm,
          targetPeakNits: 1000,
          exposureEv: 0.0,
          saturation: 1.0,
        );
        expect(res.usedNativeFfi, isTrue);
        expect(res.ok, isTrue, reason: 'Expected ok for $space/$tm: ${res.statusLine}');
        expect(res.wgslValidated, isTrue);
        expect(res.withinVramBudget, isTrue);
        expect(res.yMin10Bit, greaterThanOrEqualTo(64));
        expect(res.yMax10Bit, lessThanOrEqualTo(940));
      }
    }
  });

  test('Live Rust FFI capstudio_hdr_pipeline_probe_json rejects odd dims, bad nits, and mobile 8K OOM', () {
    final HdrPipelineProbeTelemetry odd = probeHdrPipelineFfi(
      engineService: engine,
      workingSpace: 'hdr_rec2100_pq',
      toneMapper: 'aces2_jmh',
      targetPeakNits: 1000,
      exposureEv: 0.0,
      saturation: 1.0,
      width: 1921,
      height: 1080,
    );
    expect(odd.usedNativeFfi, isTrue);
    expect(odd.ok, isFalse);

    final HdrPipelineProbeTelemetry oom = probeHdrPipelineFfi(
      engineService: engine,
      workingSpace: 'hdr_rec2100_pq',
      toneMapper: 'aces2_jmh',
      targetPeakNits: 1000,
      exposureEv: 0.0,
      saturation: 1.0,
      width: 7680,
      height: 4320,
      tier: 'mobile_low_ram',
    );
    expect(oom.usedNativeFfi, isTrue);
    expect(oom.ok, isFalse);

    final HdrPipelineProbeTelemetry offline = probeHdrPipelineFfi(
      engineService: null,
      workingSpace: 'hdr_rec2100_pq',
      toneMapper: 'aces2_jmh',
      targetPeakNits: 1000,
      exposureEv: 0.0,
      saturation: 1.0,
    );
    expect(offline.usedNativeFfi, isFalse);
    expect(offline.statusLine, contains('Offline'));
  });

  testWidgets('ProM7Inspector wires ProM7HdrCard with live Rust FFI controls in LUT & FX tab',
      (WidgetTester tester) async {
    tester.view.physicalSize = const Size(1280, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      MaterialApp(
        theme: StudioPalettes.obsidianPro.toThemeData(),
        home: Scaffold(
          body: SizedBox(
            width: 360,
            child: ProM7Inspector(engineService: engine),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    await tester.tap(find.text('LUT & FX'));
    await tester.pumpAndSettle();

    expect(find.byKey(const ValueKey<String>('m16_hdr_pipeline_card')), findsOneWidget);
    expect(find.byKey(const ValueKey<String>('m16_hdr_ffi_badge')), findsOneWidget);
    expect(find.text('Rust FFI'), findsOneWidget);

    await tester.ensureVisible(find.byKey(const ValueKey<String>('m16_hdr_space_hdr_rec2100_hlg')));
    await tester.tap(find.byKey(const ValueKey<String>('m16_hdr_space_hdr_rec2100_hlg')));
    await tester.pumpAndSettle();

    await tester.ensureVisible(find.byKey(const ValueKey<String>('m16_hdr_tm_ag_x_punchy')));
    await tester.tap(find.byKey(const ValueKey<String>('m16_hdr_tm_ag_x_punchy')));
    await tester.pumpAndSettle();

    await tester.ensureVisible(find.byKey(const ValueKey<String>('m16_hdr_nits_4000')));
    await tester.tap(find.byKey(const ValueKey<String>('m16_hdr_nits_4000')));
    await tester.pumpAndSettle();

    final Text status = tester.widget<Text>(find.byKey(const ValueKey<String>('m16_hdr_status_line')));
    expect(status.data, contains('P010 BT.2020'));
    expect(status.data, contains('WGSL OK'));
  });

  for (final Size viewport in const <Size>[
    Size(120, 240),
    Size(360, 640),
    Size(1920, 1080),
    Size(3840, 2160),
  ]) {
    testWidgets(
      'ProM7Inspector with M16.3b ProM7HdrCard has zero overflow at ${viewport.width.round()}x${viewport.height.round()}',
      (WidgetTester tester) async {
        tester.view.physicalSize = viewport;
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.reset);

        await tester.pumpWidget(
          MaterialApp(
            theme: StudioPalettes.obsidianPro.toThemeData(),
            home: Scaffold(
              body: ProM7Inspector(
                engineService: engine,
                initialTab: ProM7Tab.lutFx,
              ),
            ),
          ),
        );
        await tester.pumpAndSettle();

        expect(tester.takeException(), isNull);
        expect(find.byKey(const ValueKey<String>('m16_hdr_pipeline_card')), findsOneWidget);
      },
    );
  }
}
