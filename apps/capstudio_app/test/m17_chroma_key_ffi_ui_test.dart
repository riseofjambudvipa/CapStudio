// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/ffi/capstudio_native_bridge.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/studio/chroma_key_card.dart';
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

  group('M17.8 Chroma Key 71/71 C-ABI FFI live E2E', () {
    test('71/71 FFI symbol parity includes capstudio_chroma_key_preview_json', () {
      expect(service.isNativeLoaded, isTrue);
      expect(service.engineInfo.boundSymbolCount, 71);
      expect(service.engineInfo.totalExportedSymbols, 71);
      expect(
        CapStudioNativeBridge.boundSymbolNames,
        contains('capstudio_chroma_key_preview_json'),
      );
    });

    test('Live green, blue & custom chroma key preview validates WGSL & despills', () {
      final ChromaKeyPreviewSnapshot green = probeChromaKeyFfi(
        engineService: service,
        preset: ChromaKeyPreset.green,
        similarity: 0.36,
        smoothness: 0.14,
        despillStrength: 0.80,
        lightWrapStrength: 0.25,
        edgeGamma: 1.05,
      );
      expect(green.usedNativeFfi, isTrue);
      expect(green.ok, isTrue);
      expect(green.wgslValidated, isTrue);
      expect(green.keyedRatio, greaterThan(0.30));
      expect(green.foregroundRatio, greaterThan(0.20));
      expect(green.despillPct, greaterThan(15.0));
      expect(green.sampleColors.length, 32);

      final ChromaKeyPreviewSnapshot blue = probeChromaKeyFfi(
        engineService: service,
        preset: ChromaKeyPreset.blue,
        similarity: 0.34,
        smoothness: 0.14,
        despillStrength: 0.72,
        lightWrapStrength: 0.22,
        edgeGamma: 1.0,
      );
      expect(blue.ok, isTrue);
      expect(blue.preset, 'blue');
      expect(blue.wgslValidated, isTrue);
      expect(blue.sampleColors.length, 32);

      final ChromaKeyPreviewSnapshot custom = probeChromaKeyFfi(
        engineService: service,
        preset: ChromaKeyPreset.custom,
        similarity: 0.35,
        smoothness: 0.14,
        despillStrength: 0.75,
        lightWrapStrength: 0.20,
        edgeGamma: 1.0,
      );
      expect(custom.ok, isTrue);
      expect(custom.preset, 'custom');
    });

    test('Negative cases fail closed on invalid preset, dims & uniform bounds', () {
      final Map<String, Object?> badPreset = service.chromaKeyPreview(
        <String, Object?>{'preset': 'ultraviolet'},
      );
      expect(badPreset['ok'], isFalse);

      final Map<String, Object?> badDims = service.chromaKeyPreview(
        <String, Object?>{'preset': 'green', 'width': 0, 'height': 16},
      );
      expect(badDims['ok'], isFalse);

      final Map<String, Object?> badDespill = service.chromaKeyPreview(
        <String, Object?>{'preset': 'green', 'despill_strength': 1.5},
      );
      expect(badDespill['ok'], isFalse);

      final ChromaKeyPreviewSnapshot offline = probeChromaKeyFfi(
        engineService: null,
        preset: ChromaKeyPreset.green,
        similarity: 0.36,
        smoothness: 0.14,
        despillStrength: 0.78,
        lightWrapStrength: 0.25,
        edgeGamma: 1.05,
      );
      expect(offline.usedNativeFfi, isFalse);
      expect(offline.ok, isFalse);
      expect(offline.statusLine, contains('Offline'));
    });
  });

  group('M17.8 Liquid Glass ChromaKeyCard & ProM7Inspector multi-viewport UI', () {
    testWidgets('Interactive preset switch & sliders update live Rust FFI status',
        (WidgetTester tester) async {
      await tester.pumpWidget(
        MaterialApp(
          theme: StudioPalettes.obsidianPro.toThemeData(),
          home: Scaffold(
            body: SingleChildScrollView(
              child: ChromaKeyCard(engineService: service),
            ),
          ),
        ),
      );
      await tester.pump();

      expect(find.byKey(const ValueKey<String>('m17_chroma_key_card')), findsOneWidget);
      expect(find.byKey(const ValueKey<String>('m17_chroma_preview_canvas')), findsOneWidget);
      final Text initialStatus = tester.widget<Text>(
        find.byKey(const ValueKey<String>('m17_chroma_ffi_status')),
      );
      expect(initialStatus.data, contains('● Rust FFI'));
      expect(initialStatus.data, contains('WGSL Naga OK'));

      await tester.tap(find.byKey(const ValueKey<String>('m17_chroma_preset_blue')));
      await tester.pump();
      expect(find.text('WGSL Naga OK'), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey<String>('m17_chroma_preset_custom')));
      await tester.pump();

      await tester.drag(
        find.byKey(const ValueKey<String>('m17_chroma_despill_slider')),
        const Offset(40, 0),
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
        'ProM7Inspector LUT & FX with ChromaKeyCard renders overflow-free at '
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

          expect(find.byKey(const ValueKey<String>('m17_chroma_key_card')), findsOneWidget);
          expect(tester.takeException(), isNull);
        },
      );
    }
  });
}
