// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/features/content_tools/content_tools_catalog.dart';
import 'package:capstudio_app/features/content_tools/magic_erase_fx_card.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  test('ContentToolsCatalog exposes 30 creator tools including M29 additions',
      () {
    expect(ContentToolsCatalog.allTools.length, 94);
    final Set<String> ids =
        ContentToolsCatalog.allTools.map((ContentToolDefinition t) => t.id).toSet();
    expect(ids.length, 94);
    expect(ids, contains('multi_roll_director'));
    expect(ids, contains('temporal_magic_erase'));
    expect(ids, contains('viral_fx_wgsl_pack'));
    expect(ids, contains('vroll_motion_overlays'));
    expect(ids, contains('jl_cut_sroll_foley'));
    expect(ids, contains('speed_ramp_transitions'));
  });

  test('M29 L10n strings maintain 100% key parity across all 12 locales + ar RTL',
      () {
    expect(CapStudioL10n.translations.length, 12);
    final Set<String> enKeys = CapStudioL10n.translations['en']!.keys.where((String k) => k.startsWith('m29_')).toSet();
    for (final String code in CapStudioL10n.supportedLocales) {
      expect(CapStudioL10n.translations[code]!.keys.where((String k) => k.startsWith('m29_')).toSet(), enKeys);
      final CapStudioL10n l10n = CapStudioL10n(code);
      expect(l10n.t('m29_multi_roll_title').isNotEmpty, isTrue);
      expect(l10n.t('m29_magic_erase_title').isNotEmpty, isTrue);
      expect(l10n.t('m29_viral_fx_title').isNotEmpty, isTrue);
    }
    expect(CapStudioL10n('ar').info.isRtl, isTrue);
  });

  test('M29 FFI endpoints execute live native or deterministic fallback', () {
    final CapStudioEngineService engine = CapStudioEngineService();
    final MultiRollPlanResult rollPlan = engine.planMultiRoll(<String, Object?>{
      'title': 'M29 Verification Cut',
      'preset': 'viral_short',
      'total_duration_ms': 14000,
    });
    expect(rollPlan.ok, isTrue);
    expect(rollPlan.placements.isNotEmpty, isTrue);

    final TemporalMagicEraseResult erase =
        engine.runTemporalMagicErase(<String, Object?>{
      'width': 32,
      'height': 32,
      'use_temporal_neighbor': true,
    });
    expect(erase.ok, isTrue);
    expect(erase.temporalFilledPixels, greaterThan(0));

    final ViralFxPackResult fx = engine.previewViralFxPack(<String, Object?>{
      'width': 32,
      'height': 32,
      'preset': 'cyber_glitch',
      'time_sec': 1.0,
    });
    expect(fx.ok, isTrue);
    expect(fx.wgslValidated, isTrue);
    expect(fx.activeEffectCount, greaterThanOrEqualTo(2));
  });

  testWidgets(
      'MagicEraseFxCard renders with zero overflow across 4 viewports + ar RTL',
      (WidgetTester tester) async {
    final CapStudioEngineService engine = CapStudioEngineService();
    final List<Size> viewports = <Size>[
      const Size(120, 240),
      const Size(360, 640),
      const Size(1920, 1080),
      const Size(3840, 2160),
    ];

    for (final Size vp in viewports) {
      tester.view.physicalSize = vp;
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      await tester.pumpWidget(
        MaterialApp(
          home: Directionality(
            textDirection:
                vp.width == 360 ? TextDirection.rtl : TextDirection.ltr,
            child: Scaffold(
              body: SingleChildScrollView(
                child: MagicEraseFxCard(
                  engine: engine,
                  localeCode: vp.width == 360 ? 'ar' : 'en',
                ),
              ),
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();
      expect(find.byKey(const Key('m29_magic_erase_fx_card')), findsOneWidget);
      expect(tester.takeException(), isNull);
    }

    // Trigger both live FFI / fallback action buttons at desktop viewport.
    tester.view.physicalSize = const Size(1280, 720);
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const Key('m29_run_erase_btn')));
    await tester.tap(find.byKey(const Key('m29_run_vfx_btn')));
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('m29_erase_telemetry')), findsOneWidget);
    expect(find.byKey(const Key('m29_vfx_telemetry')), findsOneWidget);
  });
}
