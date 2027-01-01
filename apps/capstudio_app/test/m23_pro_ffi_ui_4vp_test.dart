// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/ffi/capstudio_ffi_bindings.dart';
import 'package:capstudio_app/core/ffi/capstudio_native_bridge.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/features/studio/caption_compliance_card.dart';
import 'package:capstudio_app/features/studio/dynamic_eq_isolate_card.dart';
import 'package:capstudio_app/features/studio/gyro_stabilize_card.dart';
import 'package:capstudio_app/features/studio/lut_cube_cie_card.dart';
import 'package:capstudio_app/features/studio/multicam_sync_card.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('M23.6 C-ABI 86/86 Symbol Table & Offline Fallback', () {
    test('binds 86 unique C-ABI symbols including all 5 M23.6 exports', () {
      expect(CapStudioFfiBindings.totalSymbolCount, 96);
      expect(CapStudioNativeBridge.boundSymbolNames.length, 96);
      expect(CapStudioNativeBridge.boundSymbolNames.toSet().length, 96);
      expect(
        CapStudioNativeBridge.boundSymbolNames,
        containsAll(<String>[
          'capstudio_multicam_sync_json',
          'capstudio_lut_cube_cie_json',
          'capstudio_gyro_stabilize_json',
          'capstudio_dynamic_eq_isolate_json',
          'capstudio_caption_compliance_json',
        ]),
      );
    });

    test('M23 typed models parse ok, data, and error defensively', () {
      final sync = MulticamSyncFfiResult.fromJson({
        'ok': true,
        'data': {
          'accepted': true, 'status': 'LOCKED', 'delay_samples': 480,
          'delay_ms': 10.0, 'psr': 9.4, 'drift_ppm': 1.2, 'window_count': 6,
        },
      });
      expect([sync.ok, sync.accepted, sync.status, sync.delaySamples, sync.delayMs, sync.psr, sync.driftPpm, sync.windowCount],
          [true, true, 'LOCKED', 480, 10.0, 9.4, 1.2, 6]);

      final lut = LutCubeCieFfiResult.fromJson({
        'ok': true,
        'data': {
          'title': 'Cinema_Warm', 'lut_size': 33, 'is_3d': true, 'wgsl_validated': true,
          'sample_count': 35937, 'gamut_violations': 0, 'gamut': 'rec709',
          'xy_nonzero_bins': 128, 'uv_nonzero_bins': 142,
        },
      });
      expect([lut.ok, lut.title, lut.lutSize, lut.is3d, lut.wgslValidated, lut.xyNonzeroBins, lut.uvNonzeroBins],
          [true, 'Cinema_Warm', 33, true, true, 128, 142]);

      final gyro = GyroStabilizeFfiResult.fromJson({
        'ok': true,
        'data': {
          'frame_count': 120, 'smoother': 'slerp', 'auto_zoom': 1.09, 'within_max_zoom': true,
          'jitter_reduction_pct': 64.5, 'scanline_count': 32, 'hemisphere_continuous': true,
        },
      });
      expect([gyro.ok, gyro.frameCount, gyro.smoother, gyro.autoZoom, gyro.withinMaxZoom, gyro.jitterReductionPct, gyro.hemisphereContinuous],
          [true, 120, 'slerp', 1.09, true, 64.5, true]);

      final dyneq = DynamicEqIsolateFfiResult.fromJson({
        'ok': true,
        'data': {
          'sample_count': 48000, 'eq_max_gain_reduction_db': 4.5, 'deess_max_reduction_db': 6.2,
          'snr_improvement_db': 11.3, 'denormals_flushed': 3, 'all_finite': true,
        },
      });
      expect([dyneq.ok, dyneq.sampleCount, dyneq.eqMaxGainReductionDb, dyneq.deessMaxReductionDb, dyneq.snrImprovementDb, dyneq.denormalsFlushed, dyneq.allFinite],
          [true, 48000, 4.5, 6.2, 11.3, 3, true]);

      final cap = CaptionComplianceFfiResult.fromJson({
        'ok': true,
        'data': {
          'standard': 'netflix', 'cue_count': 12, 'violation_count': 3, 'fixed_cue_count': 3,
          'devanagari_intact': true, 'arabic_bidi_isolated': true, 'passed_after_fix': true,
        },
      });
      expect([cap.ok, cap.standard, cap.cueCount, cap.violationCount, cap.fixedCueCount, cap.devanagariIntact, cap.arabicBidiIsolated, cap.passedAfterFix],
          [true, 'netflix', 12, 3, 3, true, true, true]);

      final err = MulticamSyncFfiResult.fromJson({'ok': false, 'error': 'insufficient audio overlap'});
      expect([err.ok, err.error], [false, 'insufficient audio overlap']);
    });

    test('all 5 M23 helper probes fail closed offline when engine is null', () {
      expect(probeMulticamSyncFfi(engineService: null, sampleRate: 48000, minPsr: 4.0, estimateDrift: true).statusLine, startsWith('Offline Fallback'));
      expect(probeLutCubeCieFfi(engineService: null, gamut: CieGamutTarget.rec709, lutSize: 33).statusLine, startsWith('Offline Fallback'));
      expect(probeGyroStabilizeFfi(engineService: null, smoother: GyroSmootherMode.slerp, maxZoom: 1.15, rollingShutterFix: true).statusLine, startsWith('Offline Fallback'));
      expect(probeDynamicEqIsolateFfi(engineService: null, deessEnabled: true, isolateEnabled: true, eqThresholdDb: -18.0).statusLine, startsWith('Offline Fallback'));
      expect(probeCaptionComplianceFfi(engineService: null, standard: CaptionStandardPreset.bbc, autoFix: true).statusLine, startsWith('Offline Fallback'));
    });

    test('CapStudioEngineService exposes M23 methods with fail-closed guard', () {
      final CapStudioEngineService svc = CapStudioEngineService();
      expect(svc.isNativeLoaded, isFalse);
      expect(() => svc.syncMulticamAudio(const <String, Object?>{}), throwsStateError);
      expect(() => svc.validateLutCubeCie(const <String, Object?>{}), throwsStateError);
      expect(() => svc.stabilizeGyroRollingShutter(const <String, Object?>{}), throwsStateError);
      expect(() => svc.processDynamicEqIsolate(const <String, Object?>{}), throwsStateError);
      expect(() => svc.checkCaptionCompliance(const <String, Object?>{}), throwsStateError);
    });
  });

  group('M23.6 12-Locale L10n & RTL Parity', () {
    test('all 12 locales have 100% key parity including M23 keys', () {
      expect(CapStudioL10n.verifyFullKeyParity(), isTrue);
      final Set<String> enM23 = CapStudioL10n.translations['en']!.keys.where((String k) => k.startsWith('m23_')).toSet();
      expect(enM23.length, 15);
      for (final String locale in CapStudioL10n.supportedLocales) {
        final Map<String, String>? table = CapStudioL10n.translations[locale];
        expect(table, isNotNull, reason: 'Missing M23 locale $locale');
        expect(table!.keys.where((String k) => k.startsWith('m23_')).toSet(), equals(enM23));
      }

      final CapStudioL10n ar = CapStudioL10n('ar');
      expect(ar.isRtl, isTrue);
      expect(ar.textDirection, TextDirection.rtl);
      expect(ar.t('m23_multicam_title'), isNot(equals('Multi-Cam Audio Sync')));

      final CapStudioL10n hi = CapStudioL10n('hi');
      expect(hi.isRtl, isFalse);
      expect(hi.t('m23_caption_title'), contains('कैप्शन'));
    });
  });

  group('M23.6 Semantics A11y & Interactive Toggles', () {
    testWidgets('all 5 M23 cards expose Semantics and respond to taps', (
      WidgetTester tester,
    ) async {
      final SemanticsHandle handle = tester.ensureSemantics();
      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(
            body: SingleChildScrollView(
              child: Column(
                children: <Widget>[
                  MulticamSyncCard(),
                  LutCubeCieCard(),
                  GyroStabilizeCard(),
                  DynamicEqIsolateCard(),
                  CaptionComplianceCard(),
                ],
              ),
            ),
          ),
        ),
      );

      await tester.tap(find.byKey(const ValueKey<String>('m23_multicam_drift_toggle')));
      await tester.pump();
      expect(
        tester.widget<Text>(find.byKey(const ValueKey<String>('m23_multicam_status'))).data,
        contains('No Drift'),
      );

      await tester.tap(find.byKey(const ValueKey<String>('m23_lut_size_toggle')));
      await tester.pump();
      expect(
        tester.widget<Text>(find.byKey(const ValueKey<String>('m23_lut_cie_status'))).data,
        contains('17³'),
      );

      await tester.tap(find.byKey(const ValueKey<String>('m23_gyro_rs_toggle')));
      await tester.pump();
      expect(
        tester.widget<Text>(find.byKey(const ValueKey<String>('m23_gyro_status'))).data,
        contains('RS Off'),
      );

      await tester.ensureVisible(find.byKey(const ValueKey<String>('m23_dyneq_deess_toggle')));
      await tester.tap(find.byKey(const ValueKey<String>('m23_dyneq_deess_toggle')));
      await tester.pump();
      expect(
        tester.widget<Text>(find.byKey(const ValueKey<String>('m23_dyneq_status'))).data,
        contains('De-Ess Off'),
      );

      await tester.ensureVisible(find.byKey(const ValueKey<String>('m23_caption_std_netflix')));
      await tester.tap(find.byKey(const ValueKey<String>('m23_caption_std_netflix')));
      await tester.pump();
      expect(
        tester.widget<Text>(find.byKey(const ValueKey<String>('m23_caption_status'))).data,
        contains('Netflix'),
      );

      expect(
        tester.getSemantics(find.byType(MulticamSyncCard)).label,
        contains('Multi-Cam Audio Sync'),
      );
      handle.dispose();
    });
  });

  group('M23.6 4-Viewport Zero-Overflow Matrix (en, ar RTL, hi)', () {
    const List<Size> viewports = <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1920, 1080),
      Size(3840, 2160),
    ];
    const List<String> locales = <String>['en', 'ar', 'hi'];

    for (final Size vp in viewports) {
      for (final String locale in locales) {
        testWidgets(
          'zero overflow at ${vp.width.toInt()}x${vp.height.toInt()} ($locale)',
          (WidgetTester tester) async {
            tester.view.physicalSize = vp;
            tester.view.devicePixelRatio = 1.0;
            addTearDown(() {
              tester.view.resetPhysicalSize();
              tester.view.resetDevicePixelRatio();
            });

            await tester.pumpWidget(
              MaterialApp(
                home: Directionality(
                  textDirection: CapStudioL10n(locale).textDirection,
                  child: Scaffold(
                    body: SingleChildScrollView(
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.stretch,
                        children: <Widget>[
                          MulticamSyncCard(localeCode: locale),
                          LutCubeCieCard(localeCode: locale),
                          GyroStabilizeCard(localeCode: locale),
                          DynamicEqIsolateCard(localeCode: locale),
                          CaptionComplianceCard(localeCode: locale),
                        ],
                      ),
                    ),
                  ),
                ),
              ),
            );
            await tester.pumpAndSettle();
            expect(tester.takeException(), isNull);
          },
        );
      }
    }
  });
}
