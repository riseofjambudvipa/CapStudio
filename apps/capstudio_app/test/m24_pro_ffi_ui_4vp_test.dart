// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/ffi/capstudio_ffi_bindings.dart';
import 'package:capstudio_app/core/ffi/capstudio_native_bridge.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/features/studio/m24_pro_cards.dart';
import 'package:capstudio_app/features/studio/m24_visual_cards.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('M24.6 C-ABI 96/96 Symbol Table & Typed Models', () {
    test('binds 96 unique C-ABI symbols including all 5 M24.6 exports', () {
      expect(CapStudioFfiBindings.totalSymbolCount, 96);
      expect(CapStudioNativeBridge.boundSymbolNames.length, 96);
      expect(CapStudioNativeBridge.boundSymbolNames.toSet().length, 96);
      expect(
        CapStudioNativeBridge.boundSymbolNames,
        containsAll(<String>[
          'capstudio_lens_distortion_json',
          'capstudio_guided_matte_refine_json',
          'capstudio_phase_vocoder_stretch_json',
          'capstudio_reconform_diff_json',
          'capstudio_bwf_ixml_meta_json',
        ]),
      );
    });

    test('M24 typed models parse ok, data, and error defensively', () {
      final lens = LensDistortionFfiResult.fromJson(<String, Object?>{
        'ok': true,
        'data': <String, Object?>{
          'wgsl_validated': true,
          'width': 32,
          'height': 32,
          'mode': 'undistort',
          'effective_zoom': 1.12,
          'out_of_bounds_pixels': 0,
          'valid_pixel_ratio': 1.0,
          'auto_crop_applied': true,
        },
      });
      expect(lens.ok, isTrue);
      expect(lens.wgslValidated, isTrue);
      expect(lens.effectiveZoom, closeTo(1.12, 1e-6));

      final matte = GuidedMatteFfiResult.fromJson(<String, Object?>{
        'ok': true,
        'data': <String, Object?>{
          'width': 32,
          'height': 32,
          'radius': 4,
          'eps': 0.001,
          'guidance_mode': 'rgb',
          'mean_abs_delta': 0.04,
          'soft_edge_ratio': 0.12,
        },
      });
      expect(matte.ok, isTrue);
      expect(matte.radius, 4);

      final pvoc = PhaseVocoderFfiResult.fromJson(<String, Object?>{
        'ok': true,
        'data': <String, Object?>{
          'input_len': 4096,
          'output_len': 6144,
          'target_len': 6144,
          'fft_size': 1024,
          'output_peak_abs': 0.52,
        },
      });
      expect(pvoc.ok, isTrue);
      expect(pvoc.outputLen, 6144);

      final diff = ReconformDiffFfiResult.fromJson(<String, Object?>{
        'ok': true,
        'data': <String, Object?>{
          'myers_distance': 3,
          'old_duration': 220,
          'new_duration': 244,
          'net_frame_delta': 24,
          'frame_conservation_ok': true,
          'event_count': 3,
          'changed_events': 2,
        },
      });
      expect(diff.ok, isTrue);
      expect(diff.frameConservationOk, isTrue);

      final bwf = BwfIxmlMetaFfiResult.fromJson(<String, Object?>{
        'ok': true,
        'data': <String, Object?>{
          'bext_version': 2,
          'time_reference': 4800000000,
          'loudness_value': -2300,
          'scene': '12A',
          'take': '2',
          'track_count': 1,
          'chunk_count': 4,
          'total_bytes': 1100,
          'roundtrip_ok': true,
        },
      });
      expect(bwf.ok, isTrue);
      expect(bwf.roundtripOk, isTrue);
      expect(bwf.scene, '12A');

      final err = LensDistortionFfiResult.fromJson(
        const <String, Object?>{'ok': false, 'error': 'invalid k1'},
      );
      expect(err.ok, isFalse);
      expect(err.error, 'invalid k1');
    });

    test('CapStudioEngineService exposes M24 methods with fail-closed guard', () {
      final CapStudioEngineService svc = CapStudioEngineService();
      expect(svc.isNativeLoaded, isFalse);
      expect(() => svc.applyLensDistortion(const <String, Object?>{}), throwsStateError);
      expect(() => svc.refineGuidedMatte(const <String, Object?>{}), throwsStateError);
      expect(() => svc.processPhaseVocoder(const <String, Object?>{}), throwsStateError);
      expect(() => svc.computeReconformDiff(const <String, Object?>{}), throwsStateError);
      expect(() => svc.inspectBwfIxmlMeta(const <String, Object?>{}), throwsStateError);
    });
  });

  group('M24.6 12-Locale L10n, RTL & 4-Viewport Zero-Overflow UI', () {
    test('all 12 locales have 100% key parity including M24 keys', () {
      expect(CapStudioL10n.verifyFullKeyParity(), isTrue);
      final Set<String> enM24 = CapStudioL10n.translations['en']!.keys.where((String k) => k.startsWith('m24_')).toSet();
      expect(enM24.length, 15);
      for (final String locale in CapStudioL10n.supportedLocales) {
        final Map<String, String>? table = CapStudioL10n.translations[locale];
        expect(table, isNotNull, reason: 'Missing M24 locale $locale');
        expect(table!.keys.where((String k) => k.startsWith('m24_')).toSet(), equals(enM24));
      }
      expect(CapStudioL10n('hi').t('m24_lens_title'), isNotEmpty);
      expect(CapStudioL10n('ar').t('m24_reconform_title'), isNotEmpty);
    });

    for (final Size vp in const <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1920, 1080),
      Size(3840, 2160),
    ]) {
      testWidgets('renders all 5 M24 Liquid Glass cards cleanly at ${vp.width.toInt()}x${vp.height.toInt()}', (
        WidgetTester tester,
      ) async {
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
                      LensDistortionCard(localeCode: vp.width == 360 ? 'ar' : 'en'),
                      GuidedMatteRefineCard(localeCode: vp.width == 360 ? 'hi' : 'en'),
                      const PhaseVocoderStretchCard(),
                      const ReconformDiffCard(),
                      const BwfIxmlMetaCard(),
                    ],
                  ),
                ),
              ),
            ),
          ),
        );
        await tester.pumpAndSettle();

        expect(find.byKey(const ValueKey<String>('m24_lens_distortion_card')), findsOneWidget);
        expect(find.byKey(const ValueKey<String>('m24_guided_matte_card')), findsOneWidget);
        expect(find.byKey(const ValueKey<String>('m24_phase_vocoder_card')), findsOneWidget);
        expect(find.byKey(const ValueKey<String>('m24_reconform_diff_card')), findsOneWidget);
        expect(find.byKey(const ValueKey<String>('m24_bwf_ixml_card')), findsOneWidget);
        expect(tester.takeException(), isNull);
      });
    }
  });
}
