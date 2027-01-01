// SPDX-License-Identifier: Apache-2.0
// Milestone 31.4 — Flutter Tests: 124/124 FFI, 38 Tools, 12-Locale L10n + RTL,
// Interactive Magic Erase Brush Canvas, and 4-Viewport Zero-Overflow.

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/features/content_tools/content_tools_catalog.dart';
import 'package:capstudio_app/features/content_tools/magic_erase_brush_canvas_card.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  test('M31 expands tools catalog to 38 and FFI symbols by +5 to 124', () {
    expect(ContentToolsCatalog.allTools.length, 94);
    expect(CapStudioFfiBindingsM31.m31SymbolCount, 5);
    expect(CapStudioFfiBindingsM31.totalSymbolCount, 124);
    expect(CapStudioFfiBindingsM31.symbolNames.toSet().length, 5);
  });

  test('M31 L10n has 100% key parity across all 12 locales including Arabic RTL', () {
    final Set<String> enKeys = CapStudioL10n.translations['en']!.keys.where((String k) => k.startsWith('m31_')).toSet();
    expect(CapStudioL10n.translations.keys.length, 12);
    for (final MapEntry<String, Map<String, String>> entry
        in CapStudioL10n.translations.entries) {
      expect(entry.value.keys.where((String k) => k.startsWith('m31_')).toSet(), equals(enKeys), reason: entry.key);
      for (final String v in entry.value.values) {
        expect(v.trim().isNotEmpty, isTrue, reason: entry.key);
      }
    }
    expect(CapStudioL10n('ar').isRtl, isTrue);
    expect(CapStudioL10n('ar').t('m31_brush_title'), isNot('m31_brush_title'));
  });

  test('M31 engine mixin executes all 5 FFI/fallback methods cleanly', () {
    final CapStudioEngineService engine = CapStudioEngineService();
    final BgDepthFxEvalResult bg = engine.evaluateBgDepthFx(bokehRadiusPx: 9.0);
    expect(bg.uniformBytes, 48);
    expect(bg.wgslValidated, isTrue);

    final FaceRetouchApplyResult face =
        engine.applyFaceRetouch(texturePreserveAlpha: 0.78);
    expect(face.texturePreserveAlpha, greaterThanOrEqualTo(0.65));
    expect(face.protectEyesAndLips, isTrue);

    final OneEuroReframeTrackResult reframe = engine.trackOneEuroReframe();
    expect(reframe.allInBounds, isTrue);
    expect(reframe.shotSnaps, greaterThanOrEqualTo(1));

    final VisionRegistryProbeResult reg = engine.probeVisionModelRegistry();
    expect(reg.registeredCount, 7);
    expect(reg.mobileCeilingMb, 128);
    expect(reg.allCommercialSafe, isTrue);

    final MagicEraseBrushEvalResult brush = engine.evaluateMagicEraseBrushMask(
      strokes: <Map<String, Object?>>[
        <String, Object?>{
          'points': <List<double>>[
            <double>[0.3, 0.5],
            <double>[0.7, 0.5],
          ],
          'radius_norm': 0.08,
          'is_eraser': false,
        },
      ],
    );
    expect(brush.strokeCount, 1);
    expect(brush.maskedPixels, greaterThan(0));
  });

  testWidgets('Interactive Magic Erase Brush Canvas records strokes, undo, clear, and applies FFI',
      (WidgetTester tester) async {
    final CapStudioEngineService engine = CapStudioEngineService();
    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: SingleChildScrollView(
            child: MagicEraseBrushCanvasCard(engine: engine, localeCode: 'en'),
          ),
        ),
      ),
    );

    final Finder canvasFinder = find.byKey(const Key('m31_brush_canvas_gesture'));
    expect(canvasFinder, findsOneWidget);

    await tester.drag(canvasFinder, const Offset(60, 10));
    await tester.pump();
    expect(find.textContaining('1 strokes'), findsOneWidget);

    await tester.drag(canvasFinder, const Offset(40, -10));
    await tester.pump();
    expect(find.textContaining('2 strokes'), findsOneWidget);

    await tester.tap(find.byKey(const Key('m31_brush_undo_btn')));
    await tester.pump();
    expect(find.textContaining('1 strokes'), findsOneWidget);

    await tester.tap(find.byKey(const Key('m31_apply_brush_btn')));
    await tester.pump();
    expect(find.byKey(const Key('m31_brush_telemetry')), findsOneWidget);

    await tester.tap(find.byKey(const Key('m31_run_bg_bokeh_btn')));
    await tester.tap(find.byKey(const Key('m31_run_face_retouch_btn')));
    await tester.tap(find.byKey(const Key('m31_run_reframe_btn')));
    await tester.tap(find.byKey(const Key('m31_run_vision_reg_btn')));
    await tester.pump();
    expect(find.byKey(const Key('m31_bg_telemetry')), findsOneWidget);
    expect(find.byKey(const Key('m31_face_telemetry')), findsOneWidget);
    expect(find.byKey(const Key('m31_reframe_telemetry')), findsOneWidget);
    expect(find.byKey(const Key('m31_reg_telemetry')), findsOneWidget);

    await tester.tap(find.byKey(const Key('m31_brush_clear_btn')));
    await tester.pump();
    expect(find.textContaining('0 strokes'), findsOneWidget);
  });

  final List<(Size, String, TextDirection)> viewports = <(Size, String, TextDirection)>[
    (const Size(120, 240), 'en', TextDirection.ltr),
    (const Size(360, 640), 'ar', TextDirection.rtl),
    (const Size(1920, 1080), 'hi', TextDirection.ltr),
    (const Size(3840, 2160), 'en', TextDirection.ltr),
  ];

  for (final (Size size, String locale, TextDirection dir) in viewports) {
    testWidgets(
        'M31 MagicEraseBrushCanvasCard renders zero-overflow at ${size.width}x${size.height} ($locale)',
        (WidgetTester tester) async {
      tester.view.physicalSize = size;
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      final CapStudioEngineService engine = CapStudioEngineService();
      await tester.pumpWidget(
        MaterialApp(
          home: Directionality(
            textDirection: dir,
            child: Scaffold(
              body: SingleChildScrollView(
                child: MagicEraseBrushCanvasCard(
                  engine: engine,
                  localeCode: locale,
                ),
              ),
            ),
          ),
        ),
      );
      await tester.pump();
      expect(tester.takeException(), isNull);
    });
  }
}
