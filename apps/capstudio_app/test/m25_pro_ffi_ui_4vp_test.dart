// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/ffi/capstudio_ffi_bindings.dart';
import 'package:capstudio_app/core/ffi/capstudio_native_bridge.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/features/studio/m25_pro_cards.dart';
import 'package:capstudio_app/features/studio/m25_visual_cards.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('M25.6 C-ABI 96/96 Symbol Table & Typed Models', () {
    test('binds 96 unique C-ABI symbols including all 5 M25.6 exports', () {
      expect(CapStudioFfiBindings.totalSymbolCount, 96);
      expect(CapStudioNativeBridge.boundSymbolNames.length, 96);
      expect(CapStudioNativeBridge.boundSymbolNames.toSet().length, 96);
      expect(
        CapStudioNativeBridge.boundSymbolNames,
        containsAll(<String>[
          'capstudio_hue_curves_grade_json',
          'capstudio_roto_bezier_mask_json',
          'capstudio_fdn_reverb_json',
          'capstudio_take_comping_json',
          'capstudio_ale_dailies_json',
        ]),
      );
    });

    test('M25 typed models parse ok, data, and error defensively', () {
      final HueCurvesGradeFfiResult hue =
          HueCurvesGradeFfiResult.fromJson(<String, Object?>{
        'ok': true,
        'data': <String, Object?>{
          'wgsl_validated': true,
          'width': 32,
          'height': 32,
          'pixel_count': 1024,
          'is_identity': false,
          'max_channel_delta_lsb': 18,
          'cpu_lut_max_diff_lsb': 1,
          'wrap_value_gap': 0.0,
          'mix': 1.0,
        },
      });
      expect(hue.ok, isTrue);
      expect(hue.wgslValidated, isTrue);
      expect(hue.cpuLutMaxDiffLsb, lessThanOrEqualTo(1));

      final RotoBezierMaskFfiResult roto =
          RotoBezierMaskFfiResult.fromJson(<String, Object?>{
        'ok': true,
        'data': <String, Object?>{
          'width': 32,
          'height': 32,
          'fill_rule': 'non_zero',
          'subpath_count': 1,
          'coverage_ratio': 0.36,
          'feathered_pixel_count': 120,
          'max_alpha': 1.0,
        },
      });
      expect(roto.ok, isTrue);
      expect(roto.fillRule, 'non_zero');
      expect(roto.coverageRatio, closeTo(0.36, 1e-6));

      final FdnReverbFfiResult fdn =
          FdnReverbFfiResult.fromJson(<String, Object?>{
        'ok': true,
        'data': <String, Object?>{
          'preset': 'studio_plate',
          'frames_processed': 2048,
          'sample_rate': 48000,
          'output_peak_dbfs': -6.2,
          'measured_rt60_s': 1.48,
          'late_tail_lr_correlation': 0.14,
        },
      });
      expect(fdn.ok, isTrue);
      expect(fdn.measuredRt60S, closeTo(1.48, 1e-6));

      final TakeCompingFfiResult comp =
          TakeCompingFfiResult.fromJson(<String, Object?>{
        'ok': true,
        'data': <String, Object?>{
          'slot_id': 'audition_1',
          'active_take_id': 'take_1',
          'take_count': 3,
          'segment_count': 3,
          'flattened_clip_count': 3,
          'crossfade_count': 2,
          'command_count': 5,
          'duration_conserved': true,
          'crossfade_ms': 15,
        },
      });
      expect(comp.ok, isTrue);
      expect(comp.durationConserved, isTrue);
      expect(comp.crossfadeCount, 2);

      final AleDailiesFfiResult ale =
          AleDailiesFfiResult.fromJson(<String, Object?>{
        'ok': true,
        'data': <String, Object?>{
          'row_count': 2,
          'column_count': 9,
          'fps': '23.976',
          'cdl_row_count': 2,
          'total_duration_frames': 252,
          'roundtrip_ok': true,
          'first_clip_name': 'A001C001_260101',
          'first_scene': '14A',
          'first_take': '3',
        },
      });
      expect(ale.ok, isTrue);
      expect(ale.roundtripOk, isTrue);
      expect(ale.firstScene, '14A');

      final HueCurvesGradeFfiResult err = HueCurvesGradeFfiResult.fromJson(
        const <String, Object?>{'ok': false, 'error': 'invalid width'},
      );
      expect(err.ok, isFalse);
      expect(err.error, 'invalid width');
    });

    test('live Rust FFI executes all 5 M25.6 symbols and fails closed on invalid input', () {
      final CapStudioEngineService svc = CapStudioEngineService();
      if (!svc.initialize()) return;

      expect(svc.engineInfo.boundSymbolCount, 96);
      final HueCurvesGradeFfiResult hue = svc.applyHueCurvesGrade(
        const <String, Object?>{'hue_shift_turns': 0.08, 'sat_multiplier': 1.2},
      );
      expect(hue.ok, isTrue);
      expect(hue.wgslValidated, isTrue);
      expect(hue.cpuLutMaxDiffLsb, lessThanOrEqualTo(1));

      final RotoBezierMaskFfiResult roto = svc.rasterizeRotoBezierMask(
        const <String, Object?>{'inner_feather_px': 2.0, 'outer_feather_px': 2.0},
      );
      expect(roto.ok, isTrue);
      expect(roto.coverageRatio, greaterThan(0.1));

      final FdnReverbFfiResult fdn = svc.processFdnReverb(
        const <String, Object?>{'preset': 'tight_room', 'wet_mix': 0.35},
      );
      expect(fdn.ok, isTrue);
      expect(fdn.framesProcessed, greaterThan(0));

      final TakeCompingFfiResult comp = svc.evaluateTakeComping(
        const <String, Object?>{'crossfade_ms': 15},
      );
      expect(comp.ok, isTrue);
      expect(comp.durationConserved, isTrue);
      expect(comp.segmentCount, 3);

      final AleDailiesFfiResult ale = svc.inspectAleDailies(
        const <String, Object?>{'emit_roundtrip': true},
      );
      expect(ale.ok, isTrue);
      expect(ale.roundtripOk, isTrue);
      expect(ale.rowCount, 2);

      expect(svc.applyHueCurvesGrade(const <String, Object?>{'width': 9999}).ok, isFalse);
      expect(svc.processFdnReverb(const <String, Object?>{'preset': 'bad_room'}).ok, isFalse);
      svc.dispose();
    });

    test('CapStudioEngineService exposes M25 methods with fail-closed guard', () {
      final CapStudioEngineService svc = CapStudioEngineService();
      expect(svc.isNativeLoaded, isFalse);
      expect(() => svc.applyHueCurvesGrade(const <String, Object?>{}), throwsStateError);
      expect(() => svc.rasterizeRotoBezierMask(const <String, Object?>{}), throwsStateError);
      expect(() => svc.processFdnReverb(const <String, Object?>{}), throwsStateError);
      expect(() => svc.evaluateTakeComping(const <String, Object?>{}), throwsStateError);
      expect(() => svc.inspectAleDailies(const <String, Object?>{}), throwsStateError);
    });
  });

  group('M25.6 12-Locale L10n, RTL & 4-Viewport Zero-Overflow UI', () {
    test('all 12 locales have 100% key parity including M25 keys', () {
      expect(CapStudioL10n.verifyFullKeyParity(), isTrue);
      final Set<String> enM25 = CapStudioL10n.translations['en']!.keys.where((String k) => k.startsWith('m25_')).toSet();
      expect(enM25.length, 15);
      for (final String locale in CapStudioL10n.supportedLocales) {
        final Map<String, String>? table = CapStudioL10n.translations[locale];
        expect(table, isNotNull, reason: 'Missing M25 locale $locale');
        expect(table!.keys.where((String k) => k.startsWith('m25_')).toSet(), equals(enM25));
      }
      expect(CapStudioL10n('hi').t('m25_hue_title'), isNotEmpty);
      expect(CapStudioL10n('ar').t('m25_ale_title'), isNotEmpty);
    });

    for (final Size vp in const <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1920, 1080),
      Size(3840, 2160),
    ]) {
      testWidgets(
        'renders all 5 M25 Liquid Glass cards cleanly at ${vp.width.toInt()}x${vp.height.toInt()}',
        (WidgetTester tester) async {
          tester.view.physicalSize = vp;
          tester.view.devicePixelRatio = 1.0;
          addTearDown(tester.view.reset);

          await tester.pumpWidget(
            MaterialApp(
              home: Directionality(
                textDirection: vp.width == 360 ? TextDirection.rtl : TextDirection.ltr,
                child: Scaffold(
                  body: SingleChildScrollView(
                    child: Column(
                      children: <Widget>[
                        HueCurvesGradeCard(localeCode: vp.width == 360 ? 'ar' : 'en'),
                        RotoBezierMaskCard(localeCode: vp.width == 360 ? 'hi' : 'en'),
                        const FdnReverbCard(),
                        const TakeCompingCard(),
                        const AleDailiesCard(),
                      ],
                    ),
                  ),
                ),
              ),
            ),
          );
          await tester.pumpAndSettle();

          expect(find.byKey(const ValueKey<String>('m25_hue_curves_card')), findsOneWidget);
          expect(find.byKey(const ValueKey<String>('m25_roto_bezier_card')), findsOneWidget);
          expect(find.byKey(const ValueKey<String>('m25_fdn_reverb_card')), findsOneWidget);
          expect(find.byKey(const ValueKey<String>('m25_take_comping_card')), findsOneWidget);
          expect(find.byKey(const ValueKey<String>('m25_ale_dailies_card')), findsOneWidget);
          expect(tester.takeException(), isNull);
        },
      );
    }
  });
}
