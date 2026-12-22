// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/ffi/capstudio_native_bridge.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/studio/color_match_card.dart';
import 'package:capstudio_app/features/studio/pro_m7_inspector.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  late CapStudioEngineService service;

  setUpAll(() {
    service = CapStudioEngineService();
    service.initialize();
  });

  tearDownAll(() {
    service.dispose();
  });

  group('M17.9 Oklab Continuity Color Match 86/86 C-ABI FFI live E2E', () {
    test('86/86 FFI symbol parity includes capstudio_color_match_oklab_json', () {
      expect(service.isNativeLoaded, isTrue);
      expect(service.engineInfo.boundSymbolCount, 86);
      expect(service.engineInfo.totalExportedSymbols, 86);
      expect(
        CapStudioNativeBridge.boundSymbolNames,
        contains('capstudio_color_match_oklab_json'),
      );
    });

    test('Live presets validate WGSL, reduce ΔE, and protect skin tones on I-line', () {
      final ColorMatchPreviewSnapshot prot = probeColorMatchFfi(
        engineService: service,
        preset: ColorMatchPreset.warmToCool,
        strength: 0.90,
        lumaWeight: 0.75,
        skinProtection: 0.95,
        skinHueTolerance: 0.28,
      );
      expect(prot.usedNativeFfi, isTrue);
      expect(prot.ok, isTrue);
      expect(prot.wgslValidated, isTrue);
      expect(prot.deltaEBefore, greaterThan(0.05));
      expect(prot.deltaEAfter, lessThan(prot.deltaEBefore));
      expect(prot.reductionPct, greaterThan(15.0));
      expect(prot.skinPixelRatio, greaterThan(0.10));
      expect(prot.matchedSamples.length, 18);

      final ColorMatchPreviewSnapshot unprot = probeColorMatchFfi(
        engineService: service,
        preset: ColorMatchPreset.warmToCool,
        strength: 0.90,
        lumaWeight: 0.75,
        skinProtection: 0.0,
        skinHueTolerance: 0.28,
      );
      expect(unprot.ok, isTrue);
      expect(prot.skinDeltaE, lessThan(unprot.skinDeltaE * 0.35));

      final ColorMatchPreviewSnapshot interview = probeColorMatchFfi(
        engineService: service,
        preset: ColorMatchPreset.studioInterview,
        strength: 0.80,
        lumaWeight: 0.65,
        skinProtection: 0.90,
        skinHueTolerance: 0.30,
      );
      expect(interview.ok, isTrue);
      expect(interview.preset, 'studio_interview');
      expect(interview.wgslValidated, isTrue);
    });

    test('Negative cases fail closed on invalid preset, dims & out-of-bounds uniforms', () {
      expect(
        service.colorMatchOklab(<String, Object?>{'preset': 'infrared_lut'})['ok'],
        isFalse,
      );
      expect(
        service.colorMatchOklab(<String, Object?>{'preset': 'warm_to_cool', 'width': 0})['ok'],
        isFalse,
      );
      expect(
        service.colorMatchOklab(<String, Object?>{'preset': 'warm_to_cool', 'strength': 1.5})['ok'],
        isFalse,
      );
      expect(
        service.colorMatchOklab(
          <String, Object?>{'preset': 'warm_to_cool', 'skin_protection': -0.2},
        )['ok'],
        isFalse,
      );

      final ColorMatchPreviewSnapshot offline = probeColorMatchFfi(
        engineService: null,
        preset: ColorMatchPreset.warmToCool,
        strength: 0.85,
        lumaWeight: 0.75,
        skinProtection: 0.85,
        skinHueTolerance: 0.28,
      );
      expect(offline.usedNativeFfi, isFalse);
      expect(offline.ok, isFalse);
      expect(offline.statusLine, contains('Offline'));
    });
  });

  group('M17.9 Liquid Glass ColorMatchCard & ProM7Inspector multi-viewport UI', () {
    testWidgets('Interactive preset switch & skin slider update live Rust FFI status',
        (WidgetTester tester) async {
      await tester.pumpWidget(
        MaterialApp(
          theme: StudioPalettes.obsidianPro.toThemeData(),
          home: Scaffold(
            body: SingleChildScrollView(
              child: ColorMatchCard(engineService: service),
            ),
          ),
        ),
      );
      await tester.pump();

      expect(find.byKey(const ValueKey<String>('m17_color_match_card')), findsOneWidget);
      expect(
        find.byKey(const ValueKey<String>('m17_color_match_preview_canvas')),
        findsOneWidget,
      );
      final Text status = tester.widget<Text>(
        find.byKey(const ValueKey<String>('m17_cm_ffi_status')),
      );
      expect(status.data, contains('● Rust FFI'));
      expect(status.data, contains('WGSL Naga OK'));

      await tester.tap(find.byKey(const ValueKey<String>('m17_cm_preset_cool_to_warm')));
      await tester.pump();
      expect(find.text('I-Line WGSL OK'), findsOneWidget);

      await tester.drag(
        find.byKey(const ValueKey<String>('m17_cm_skin_slider')),
        const Offset(-40, 0),
      );
      await tester.pump();
      expect(tester.takeException(), isNull);
    });

    for (final Size viewport in const <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1920, 1080),
      Size(3840, 2160),
    ]) {
      testWidgets(
        'ProM7Inspector LUT & FX with ColorMatchCard renders overflow-free at '
        '${viewport.width.toInt()}x${viewport.height.toInt()}',
        (WidgetTester tester) async {
          tester.view.physicalSize = viewport;
          tester.view.devicePixelRatio = 1.0;
          addTearDown(tester.view.resetPhysicalSize);
          addTearDown(tester.view.resetDevicePixelRatio);

          await tester.pumpWidget(
            MaterialApp(
              theme: StudioPalettes.obsidianPro.toThemeData(),
              home: Scaffold(
                body: ProM7Inspector(
                  initialTab: ProM7Tab.lutFx,
                  engineService: service,
                ),
              ),
            ),
          );
          await tester.pump();

          expect(find.byKey(const ValueKey<String>('m17_color_match_card')), findsOneWidget);
          expect(tester.takeException(), isNull);
        },
      );
    }
  });
}
