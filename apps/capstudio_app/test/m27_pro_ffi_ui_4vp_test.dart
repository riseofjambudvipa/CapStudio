// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/ffi/capstudio_ffi_bindings.dart';
import 'package:capstudio_app/core/ffi/capstudio_ffi_bindings_m26.dart';
import 'package:capstudio_app/core/ffi/capstudio_ffi_bindings_m27.dart';
import 'package:capstudio_app/core/ffi/capstudio_native_bridge.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/features/studio/m27_pro_cards.dart';
import 'package:capstudio_app/features/studio/m27_visual_cards.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('M27.6 C-ABI 96+5+5=106 Symbols & Typed Models', () {
    test('keeps 96 core + 5 M26 + 5 unique M27.6 exports', () {
      expect(CapStudioFfiBindings.totalSymbolCount, 96);
      expect(CapStudioNativeBridge.boundSymbolNames.length, 96);
      expect(CapStudioFfiBindingsM26.m26SymbolCount, 5);
      expect(CapStudioFfiBindingsM27.m27SymbolCount, 5);
      expect(CapStudioFfiBindingsM27.symbolNames.toSet().length, 5);
      expect(
        CapStudioFfiBindingsM27.symbolNames,
        containsAll(<String>[
          'capstudio_anamorphic_glow_blur_json',
          'capstudio_kalman_box_track_json',
          'capstudio_true_peak_limiter_json',
          'capstudio_marker_chapter_sync_json',
          'capstudio_adm_bwf_validate_json',
        ]),
      );
      final Set<String> combined = <String>{
        ...CapStudioNativeBridge.boundSymbolNames,
        ...CapStudioFfiBindingsM26.symbolNames,
        ...CapStudioFfiBindingsM27.symbolNames,
      };
      expect(combined.length, 106);
    });

    test('M27 typed models parse ok, data, error, and deterministic fallbacks', () {
      final AnamorphicGlowBlurResult glow =
          AnamorphicGlowBlurResult.fromJson(<String, Object?>{
        'ok': true,
        'data': <String, Object?>{
          'wgsl_validated': true,
          'width': 64,
          'height': 64,
          'identity_bypass': false,
          'bloom_applied': true,
          'motion_blur_applied': true,
          'bright_pixel_count': 410,
          'peak_bloom_luma': 0.91,
          'output_bytes': 16384,
        },
      });
      expect(glow.ok, isTrue);
      expect(glow.wgslValidated, isTrue);
      expect(glow.bloomApplied, isTrue);
      expect(glow.motionBlurApplied, isTrue);
      expect(glow.brightPixelCount, 410);
      expect(glow.peakBloomLuma, closeTo(0.91, 1e-6));

      final KalmanBoxTrackResult track =
          KalmanBoxTrackResult.fromJson(<String, Object?>{
        'ok': true,
        'data': <String, Object?>{
          'frames_processed': 30,
          'confirmed_tracks': 2,
          'callout_anchor_count': 30,
          'privacy_pixels_modified': 2048,
          'privacy_mode': 'pixelate',
          'coasted_occlusion': true,
        },
      });
      expect(track.ok, isTrue);
      expect(track.framesProcessed, 30);
      expect(track.confirmedTracks, 2);
      expect(track.privacyMode, 'pixelate');
      expect(track.coastedOcclusion, isTrue);

      final TruePeakLimiterResult lim =
          TruePeakLimiterResult.fromJson(<String, Object?>{
        'ok': true,
        'data': <String, Object?>{
          'input_true_peak_dbtp': 1.2,
          'output_true_peak_dbtp': -1.0,
          'max_gain_reduction_db': 2.2,
          'samples_attenuated': 512,
          'lookahead_frames': 240,
          'total_frames': 48000,
          'compliant': true,
        },
      });
      expect(lim.ok, isTrue);
      expect(lim.outputTruePeakDbtp, closeTo(-1.0, 1e-6));
      expect(lim.maxGainReductionDb, closeTo(2.2, 1e-6));
      expect(lim.compliant, isTrue);

      final MarkerChapterSyncResult mcs =
          MarkerChapterSyncResult.fromJson(<String, Object?>{
        'ok': true,
        'data': <String, Object?>{
          'marker_count': 4,
          'shifted_count': 2,
          'shortened_count': 1,
          'removed_count': 0,
          'chapter_count': 3,
          'valid_youtube': true,
          'youtube_text': '00:00 Intro\n00:10 Main\n00:30 Outro',
          'csv_lines': 5,
          'edl_lines': 8,
        },
      });
      expect(mcs.ok, isTrue);
      expect(mcs.markerCount, 4);
      expect(mcs.shiftedCount, 2);
      expect(mcs.validYoutube, isTrue);
      expect(mcs.youtubeText, contains('00:00 Intro'));

      final AdmBwfValidateResult adm =
          AdmBwfValidateResult.fromJson(<String, Object?>{
        'ok': true,
        'data': <String, Object?>{
          'preset': 'atmos_7_1_4',
          'valid': true,
          'programme_count': 1,
          'object_count': 12,
          'track_uid_count': 12,
          'chna_uid_count': 12,
          'issue_count': 0,
          'axml_bytes': 2560,
          'chna_bytes': 484,
          'wav_roundtrip_ok': true,
        },
      });
      expect(adm.ok, isTrue);
      expect(adm.preset, 'atmos_7_1_4');
      expect(adm.valid, isTrue);
      expect(adm.objectCount, 12);
      expect(adm.wavRoundtripOk, isTrue);

      final CapStudioEngineService svc = CapStudioEngineService();
      expect(
        svc.applyAnamorphicGlowBlur(const <String, Object?>{}).isFallback,
        isTrue,
      );
      expect(
        svc.runKalmanBoxTrack(const <String, Object?>{}).isFallback,
        isTrue,
      );
      expect(
        svc.runTruePeakLimiter(const <String, Object?>{}).isFallback,
        isTrue,
      );
      expect(
        svc.syncMarkerChapters(const <String, Object?>{}).isFallback,
        isTrue,
      );
      expect(
        svc.validateAdmBwf(const <String, Object?>{'preset': '5_1'}).objectCount,
        6,
      );
    });
  });

  group('M27.6 12-Locale L10n, RTL, A11y & 4-Viewport Zero-Overflow UI', () {
    test('all 12 locales have 100% key parity including M27 keys', () {
      expect(CapStudioL10n.verifyFullKeyParity(), isTrue);
      final Set<String> enM27 = CapStudioL10n.translations['en']!.keys.where((String k) => k.startsWith('m27_')).toSet();
      expect(enM27.length, 15);
      for (final String locale in CapStudioL10n.supportedLocales) {
        final Map<String, String>? table = CapStudioL10n.translations[locale];
        expect(table, isNotNull, reason: 'Missing M27 locale $locale');
        expect(table!.keys.where((String k) => k.startsWith('m27_')).toSet(), equals(enM27));
      }
      expect(CapStudioL10n('hi').t('m27_glow_title'), isNotEmpty);
      expect(CapStudioL10n('ar').t('m27_adm_title'), isNotEmpty);
      expect(CapStudioL10n('ar').isRtl, isTrue);
    });

    for (final Size vp in const <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(768, 1024),
      Size(1920, 1080),
    ]) {
      final bool isRtlTest = vp.width == 360;
      testWidgets(
        'renders & invokes all 5 M27 Liquid Glass cards at ${vp.width.toInt()}x${vp.height.toInt()}${isRtlTest ? ' (RTL 2x)' : ''}',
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
                  textDirection:
                      isRtlTest ? TextDirection.rtl : TextDirection.ltr,
                  child: Scaffold(
                    body: SingleChildScrollView(
                      child: Column(
                        children: <Widget>[
                          AnamorphicGlowBlurCard(
                            engineService: svc,
                            localeCode: locale,
                          ),
                          KalmanBoxTrackCard(
                            engineService: svc,
                            localeCode: locale,
                          ),
                          TruePeakLimiterCard(
                            engineService: svc,
                            localeCode: locale,
                          ),
                          MarkerChapterSyncCard(
                            engineService: svc,
                            localeCode: locale,
                          ),
                          AdmBwfValidateCard(
                            engineService: svc,
                            localeCode: locale,
                          ),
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
            'm27_anamorphic_glow_card',
            'm27_kalman_track_card',
            'm27_true_peak_card',
            'm27_marker_sync_card',
            'm27_adm_bwf_card',
          ]) {
            expect(find.byKey(ValueKey<String>(cardKey)), findsOneWidget);
          }

          for (final String actionKey in const <String>[
            'm27_anamorphic_glow_action',
            'm27_kalman_track_action',
            'm27_true_peak_action',
            'm27_marker_sync_action',
            'm27_adm_bwf_action',
          ]) {
            final Finder btn = find.byKey(ValueKey<String>(actionKey));
            await tester.ensureVisible(btn);
            await tester.tap(btn);
            await tester.pump();
          }

          final CapStudioL10n t = CapStudioL10n(locale);
          for (final String key in const <String>[
            'm27_glow_title',
            'm27_kalman_title',
            'm27_limiter_title',
            'm27_markers_title',
            'm27_adm_title',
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
