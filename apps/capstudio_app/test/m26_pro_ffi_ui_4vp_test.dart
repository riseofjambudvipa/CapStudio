// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/ffi/capstudio_ffi_bindings.dart';
import 'package:capstudio_app/core/ffi/capstudio_ffi_bindings_m26.dart';
import 'package:capstudio_app/core/ffi/capstudio_native_bridge.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/features/editor/widgets/m26_pro_cards.dart';
import 'package:capstudio_app/features/editor/widgets/m26_visual_cards.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('M26.6 C-ABI 96+5=101 Symbols & Typed Models', () {
    test('keeps 96 core symbols and defines 5 unique M26.6 exports', () {
      expect(CapStudioFfiBindings.totalSymbolCount, 96);
      expect(CapStudioNativeBridge.boundSymbolNames.length, 96);
      expect(CapStudioFfiBindingsM26.m26SymbolCount, 5);
      expect(CapStudioFfiBindingsM26.symbolNames.toSet().length, 5);
      expect(
        CapStudioFfiBindingsM26.symbolNames,
        containsAll(<String>[
          'capstudio_color_wheels_grade_json',
          'capstudio_telea_inpaint_json',
          'capstudio_audio_restore_json',
          'capstudio_tempo_map_eval_json',
          'capstudio_imf_package_validate_json',
        ]),
      );
      final Set<String> combined = <String>{
        ...CapStudioNativeBridge.boundSymbolNames,
        ...CapStudioFfiBindingsM26.symbolNames,
      };
      expect(combined.length, 101);
    });

    test('M26 typed models parse ok, data, error, and deterministic fallbacks', () {
      final ColorWheelsGradeResult cw =
          ColorWheelsGradeResult.fromJson(<String, Object?>{
        'ok': true,
        'data': <String, Object?>{
          'wgsl_validated': true,
          'adaptation': 'cat16',
          'temperature_k': 5600.0,
          'tint_duv': 0.01,
          'pixels_processed': 4096,
          'identity_bypass': false,
          'mean_luma_delta': 0.04,
          'output_bytes': 16384,
        },
      });
      expect(cw.ok, isTrue);
      expect(cw.wgslValidated, isTrue);
      expect(cw.adaptation, 'cat16');
      expect(cw.temperatureK, closeTo(5600.0, 1e-6));

      final TeleaInpaintResult ti =
          TeleaInpaintResult.fromJson(<String, Object?>{
        'ok': true,
        'data': <String, Object?>{
          'width': 64,
          'height': 64,
          'masked_pixels': 128,
          'roi_pixels': 256,
          'epsilon_radius': 3,
          'output_bytes': 16384,
          'unmasked_preserved': true,
        },
      });
      expect(ti.ok, isTrue);
      expect(ti.unmaskedPreserved, isTrue);
      expect(ti.maskedPixels, 128);

      final AudioRestoreResult ar =
          AudioRestoreResult.fromJson(<String, Object?>{
        'ok': true,
        'data': <String, Object?>{
          'sample_rate_hz': 48000,
          'channels': 2,
          'samples_processed': 48000,
          'clicks_repaired': 4,
          'clipped_runs_repaired': 2,
          'dehum_applied': true,
          'deplosive_applied': true,
          'peak_abs': 0.85,
        },
      });
      expect(ar.ok, isTrue);
      expect(ar.clicksRepaired, 4);
      expect(ar.dehumApplied, isTrue);

      final TempoMapEvalResult tm =
          TempoMapEvalResult.fromJson(<String, Object?>{
        'ok': true,
        'data': <String, Object?>{
          'ppqn': 960,
          'query_sec': 2.0,
          'tick': 3840,
          'bar': 2,
          'beat': 1,
          'beat_tick': 0,
          'bpm_at_query': 130.0,
          'snapped_sec': 2.0,
          'roundtrip_tick_error': 0,
        },
      });
      expect(tm.ok, isTrue);
      expect(tm.bar, 2);
      expect(tm.roundtripTickError, 0);

      final ImfPackageValidateResult imf =
          ImfPackageValidateResult.fromJson(<String, Object?>{
        'ok': true,
        'data': <String, Object?>{
          'valid': false,
          'error_count': 1,
          'warning_count': 0,
          'asset_count': 2,
          'segment_count': 1,
          'hash_algorithm': 'sha256',
          'issue_codes': <Object?>['HASH_MISMATCH'],
        },
      });
      expect(imf.ok, isTrue);
      expect(imf.valid, isFalse);
      expect(imf.issueCodes, contains('HASH_MISMATCH'));

      final CapStudioEngineService svc = CapStudioEngineService();
      expect(svc.applyColorWheelsGrade(const <String, Object?>{}).isFallback, isTrue);
      expect(svc.runTeleaInpaint(const <String, Object?>{}).isFallback, isTrue);
      expect(svc.runAudioRestore(const <String, Object?>{}).isFallback, isTrue);
      expect(svc.evaluateTempoMap(const <String, Object?>{}).isFallback, isTrue);
      expect(
        svc.validateImfPackage(const <String, Object?>{'tamper_test': true}).valid,
        isFalse,
      );
    });
  });

  group('M26.6 12-Locale L10n, RTL, A11y & 4-Viewport Zero-Overflow UI', () {
    test('all 12 locales have 100% key parity including M26 keys', () {
      expect(CapStudioL10n.verifyFullKeyParity(), isTrue);
      final Set<String> enM26 = CapStudioL10n.translations['en']!.keys.where((String k) => k.startsWith('m26_')).toSet();
      expect(enM26.length, 15);
      for (final String locale in CapStudioL10n.supportedLocales) {
        final Map<String, String>? table = CapStudioL10n.translations[locale];
        expect(table, isNotNull, reason: 'Missing M26 locale $locale');
        expect(table!.keys.where((String k) => k.startsWith('m26_')).toSet(), equals(enM26));
      }
      expect(CapStudioL10n('hi').t('m26_wheels_title'), isNotEmpty);
      expect(CapStudioL10n('ar').t('m26_imf_title'), isNotEmpty);
      expect(CapStudioL10n('ar').isRtl, isTrue);
    });

    for (final Size vp in const <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1024, 768),
      Size(1920, 1080),
    ]) {
      final bool isRtlTest = vp.width == 360;
      testWidgets(
        'renders & invokes all 5 M26 Liquid Glass cards at ${vp.width.toInt()}x${vp.height.toInt()}${isRtlTest ? ' (RTL 2x)' : ''}',
        (WidgetTester tester) async {
          tester.view.physicalSize = vp;
          tester.view.devicePixelRatio = 1.0;
          addTearDown(tester.view.reset);

          final String locale = isRtlTest ? 'ar' : 'en';
          final CapStudioEngineService svc = CapStudioEngineService();

          await tester.pumpWidget(
            MaterialApp(
              home: MediaQuery(
                data: MediaQueryData(
                  size: vp,
                  textScaler: TextScaler.linear(isRtlTest ? 2.0 : 1.0),
                ),
                child: Directionality(
                  textDirection: isRtlTest ? TextDirection.rtl : TextDirection.ltr,
                  child: Scaffold(
                    body: SingleChildScrollView(
                      child: Column(
                        children: <Widget>[
                          M26ColorWheelsCard(engineService: svc, localeCode: locale),
                          M26TeleaInpaintCard(engineService: svc, localeCode: locale),
                          M26AudioRestoreCard(engineService: svc, localeCode: locale),
                          M26TempoMapCard(engineService: svc, localeCode: locale),
                          M26ImfValidateCard(engineService: svc, localeCode: locale),
                        ],
                      ),
                    ),
                  ),
                ),
              ),
            ),
          );
          await tester.pumpAndSettle();

          for (final String cardKey in const <String>[
            'm26_color_wheels_card',
            'm26_telea_inpaint_card',
            'm26_audio_restore_card',
            'm26_tempo_map_card',
            'm26_imf_validate_card',
          ]) {
            expect(find.byKey(ValueKey<String>(cardKey)), findsOneWidget);
          }

          for (final String actionKey in const <String>[
            'm26_color_wheels_action',
            'm26_telea_inpaint_action',
            'm26_audio_restore_action',
            'm26_tempo_map_action',
            'm26_imf_validate_action',
          ]) {
            final Finder btn = find.byKey(ValueKey<String>(actionKey));
            await tester.ensureVisible(btn);
            await tester.tap(btn);
            await tester.pump();
          }

          final CapStudioL10n t = CapStudioL10n(locale);
          for (final String key in const <String>[
            'm26_wheels_title',
            'm26_telea_title',
            'm26_restore_title',
            'm26_tempo_title',
            'm26_imf_title',
          ]) {
            expect(
              find.byWidgetPredicate(
                (Widget w) => w is Semantics && w.properties.label == t.t(key),
              ),
              findsOneWidget,
            );
          }
          expect(tester.takeException(), isNull);
        },
      );
    }
  });
}
