// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/ffi/capstudio_ffi_bindings.dart';
import 'package:capstudio_app/core/ffi/capstudio_native_bridge.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/features/exporter/edl_hdr10plus_card.dart';
import 'package:capstudio_app/features/studio/ambisonics_foa_card.dart';
import 'package:capstudio_app/features/studio/asc_cdl_rgc_card.dart';
import 'package:capstudio_app/features/studio/planar_homography_card.dart';
import 'package:capstudio_app/features/timeline/script_to_timeline_card.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('M22.6 C-ABI 86/86 Symbol Table & Offline Fallback', () {
    test('binds 86 unique C-ABI symbols including all 5 M22.6 exports', () {
      expect(CapStudioFfiBindings.totalSymbolCount, 96);
      expect(CapStudioNativeBridge.boundSymbolNames.length, 96);
      expect(CapStudioNativeBridge.boundSymbolNames.toSet().length, 96);
      expect(
        CapStudioNativeBridge.boundSymbolNames,
        containsAll(<String>[
          'capstudio_asc_cdl_rgc_json',
          'capstudio_planar_homography_json',
          'capstudio_ambisonics_foa_json',
          'capstudio_script_to_timeline_json',
          'capstudio_edl_hdr10plus_json',
        ]),
      );
    });

    test('M22 typed models parse ok, data, and error defensively', () {
      final AscCdlRgcFfiResult cdl = AscCdlRgcFfiResult.fromJson(<String, Object?>{
        'ok': true,
        'data': <String, Object?>{'wgsl_validated': true, 'width': 16, 'height': 16, 'compressed_pixels': 12, 'clipped_channels': 0, 'max_channel_out': 0.98},
      });
      expect(cdl.ok, isTrue);
      expect(cdl.wgslValidated, isTrue);
      expect(cdl.compressedPixels, 12);
      expect(cdl.maxChannelOut, 0.98);

      final PlanarHomographyFfiResult homo = PlanarHomographyFfiResult.fromJson(<String, Object?>{
        'ok': true,
        'data': <String, Object?>{'inlier_count': 18, 'total_points': 20, 'mean_reprojection_error_px': 0.42, 'iterations_run': 35, 'determinant': 1.01, 'matrix': <double>[1, 0, 0, 0, 1, 0, 0, 0, 1]},
      });
      expect(homo.ok, isTrue);
      expect(homo.inlierCount, 18);
      expect(homo.matrix.length, 9);

      final AmbisonicsFoaFfiResult foa = AmbisonicsFoaFfiResult.fromJson(<String, Object?>{'ok': false, 'error': 'invalid frame count'});
      expect(foa.ok, isFalse);
      expect(foa.error, 'invalid frame count');

      final ScriptToTimelineFfiResult script = ScriptToTimelineFfiResult.fromJson(<String, Object?>{
        'ok': true,
        'data': <String, Object?>{'segment_count': 4, 'unmatched_count': 1, 'total_duration_ms': 12500, 'mean_coverage': 0.85, 'selected_takes': <Map<String, Object?>>[<String, Object?>{'line': 1, 'take': 'A'}]},
      });
      expect(script.ok, isTrue);
      expect(script.segmentCount, 4);
      expect(script.selectedTakes.length, 1);

      final EdlHdr10PlusFfiResult edl = EdlHdr10PlusFfiResult.fromJson(<String, Object?>{
        'ok': true,
        'data': <String, Object?>{'event_count': 3, 'edl_roundtrip_ok': true, 'fcpxml_114_valid': true, 't35_bytes_len': 42, 't35_roundtrip_ok': true, 'target_nits': 2000},
      });
      expect(edl.ok, isTrue);
      expect(edl.fcpxml114Valid, isTrue);
      expect(edl.t35BytesLen, 42);
      expect(edl.targetNits, 2000);
    });

    test('all 5 M22 helper probes fail closed offline when engine is null', () {
      final AscCdlRgcUiSnapshot cdl = probeAscCdlRgcFfi(
        engineService: null,
        rgcEnabled: true,
        direction: RgcDirectionOption.compress,
        saturation: 1.0,
      );
      expect(cdl.usedNativeFfi, isFalse);
      expect(cdl.ok, isFalse);
      expect(cdl.statusLine, startsWith('Offline Fallback'));

      final PlanarHomographyUiSnapshot homo = probePlanarHomographyFfi(
        engineService: null,
        refineInliers: true,
        thresholdPx: 3.0,
      );
      expect(homo.usedNativeFfi, isFalse);
      expect(homo.ok, isFalse);
      expect(homo.statusLine, startsWith('Offline Fallback'));

      final AmbisonicsFoaUiSnapshot foa = probeAmbisonicsFoaFfi(
        engineService: null,
        azimuthDeg: 0.0,
        yawDeg: 0.0,
      );
      expect(foa.usedNativeFfi, isFalse);
      expect(foa.ok, isFalse);
      expect(foa.statusLine, startsWith('Offline Fallback'));

      final ScriptToTimelineUiSnapshot script = probeScriptToTimelineFfi(
        engineService: null,
        preset: ScriptRollPreset.balanced,
      );
      expect(script.usedNativeFfi, isFalse);
      expect(script.ok, isFalse);
      expect(script.statusLine, startsWith('Offline Fallback'));

      final EdlHdr10PlusUiSnapshot edl = probeEdlHdr10PlusFfi(
        engineService: null,
        title: 'Test',
        dropFrame: false,
        targetNits: 1000,
      );
      expect(edl.usedNativeFfi, isFalse);
      expect(edl.ok, isFalse);
      expect(edl.statusLine, startsWith('Offline Fallback'));
    });

    test('CapStudioEngineService exposes M22 methods with fail-closed guard', () {
      final CapStudioEngineService svc = CapStudioEngineService();
      expect(svc.isNativeLoaded, isFalse);
      expect(() => svc.applyAscCdlRgc(const <String, Object?>{}), throwsStateError);
      expect(() => svc.solvePlanarHomography(const <String, Object?>{}), throwsStateError);
      expect(() => svc.processAmbisonicsFoa(const <String, Object?>{}), throwsStateError);
      expect(() => svc.buildScriptToTimeline(const <String, Object?>{}), throwsStateError);
      expect(() => svc.exportEdlHdr10Plus(const <String, Object?>{}), throwsStateError);
    });
  });

  group('M22.6 12-Locale L10n & RTL Parity', () {
    test('all 12 locales have 100% key parity including M22 keys', () {
      expect(CapStudioL10n.verifyFullKeyParity(), isTrue);
      final Set<String> enM22 = CapStudioL10n.translations['en']!.keys.where((String k) => k.startsWith('m22_')).toSet();
      expect(enM22.length, 15);
      for (final String locale in CapStudioL10n.supportedLocales) {
        final Map<String, String>? table = CapStudioL10n.translations[locale];
        expect(table, isNotNull, reason: 'Missing M22 locale $locale');
        expect(table!.keys.where((String k) => k.startsWith('m22_')).toSet(), equals(enM22));
      }

      final CapStudioL10n ar = CapStudioL10n('ar');
      expect(ar.isRtl, isTrue);
      expect(ar.textDirection, TextDirection.rtl);
      expect(ar.t('m22_cdl_title'), isNot(equals('ASC CDL & Gamut Compress')));

      final CapStudioL10n hi = CapStudioL10n('hi');
      expect(hi.isRtl, isFalse);
      expect(hi.t('m22_script_title'), contains('स्क्रिप्ट'));
    });
  });

  group('M22.6 Semantics A11y & Interactive Toggles', () {
    testWidgets('all 5 M22 cards expose Semantics and respond to taps', (
      WidgetTester tester,
    ) async {
      final SemanticsHandle handle = tester.ensureSemantics();
      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(
            body: SingleChildScrollView(
              child: Column(
                children: <Widget>[
                  AscCdlRgcCard(),
                  PlanarHomographyCard(),
                  AmbisonicsFoaCard(),
                  ScriptToTimelineCard(),
                  EdlHdr10PlusCard(),
                ],
              ),
            ),
          ),
        ),
      );

      expect(find.byKey(const ValueKey<String>('m22_asc_cdl_rgc_card')), findsOneWidget);
      expect(find.byKey(const ValueKey<String>('m22_planar_homography_card')), findsOneWidget);
      expect(find.byKey(const ValueKey<String>('m22_ambisonics_foa_card')), findsOneWidget);
      expect(find.byKey(const ValueKey<String>('m22_script_to_timeline_card')), findsOneWidget);
      expect(find.byKey(const ValueKey<String>('m22_edl_hdr10plus_card')), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey<String>('m22_cdl_rgc_toggle')));
      await tester.pump();
      expect(
        tester.widget<Text>(find.byKey(const ValueKey<String>('m22_cdl_status'))).data,
        contains('Bypass'),
      );

      await tester.tap(find.byKey(const ValueKey<String>('m22_homography_refine_toggle')));
      await tester.pump();
      expect(
        tester.widget<Text>(find.byKey(const ValueKey<String>('m22_homography_status'))).data,
        contains('Fast'),
      );

      await tester.tap(find.byKey(const ValueKey<String>('m22_foa_az_left')));
      await tester.pump();
      expect(
        tester.widget<Text>(find.byKey(const ValueKey<String>('m22_foa_status'))).data,
        contains('90°'),
      );

      await tester.ensureVisible(find.byKey(const ValueKey<String>('m22_script_preset_tight')));
      await tester.tap(find.byKey(const ValueKey<String>('m22_script_preset_tight')));
      await tester.pump();
      expect(
        tester.widget<Text>(find.byKey(const ValueKey<String>('m22_script_status'))).data,
        contains('Tight 80ms'),
      );

      await tester.ensureVisible(find.byKey(const ValueKey<String>('m22_hdr10plus_df_toggle')));
      await tester.tap(find.byKey(const ValueKey<String>('m22_hdr10plus_df_toggle')));
      await tester.pump();
      expect(
        tester.widget<Text>(find.byKey(const ValueKey<String>('m22_hdr10plus_status'))).data,
        contains('DF'),
      );

      expect(
        tester.getSemantics(find.byType(AscCdlRgcCard)).label,
        contains('ASC CDL'),
      );
      handle.dispose();
    });
  });

  group('M22.6 4-Viewport Zero-Overflow Matrix', () {
    const List<Size> viewports = <Size>[
      Size(120, 240),
      Size(390, 844),
      Size(1024, 768),
      Size(3840, 2160),
    ];

    for (final Size vp in viewports) {
      testWidgets('zero overflow at ${vp.width.toInt()}x${vp.height.toInt()}', (
        WidgetTester tester,
      ) async {
        tester.view.physicalSize = vp;
        tester.view.devicePixelRatio = 1.0;
        addTearDown(() {
          tester.view.resetPhysicalSize();
          tester.view.resetDevicePixelRatio();
        });

        await tester.pumpWidget(
          const MaterialApp(
            home: Scaffold(
              body: SingleChildScrollView(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: <Widget>[
                    AscCdlRgcCard(),
                    PlanarHomographyCard(),
                    AmbisonicsFoaCard(),
                    ScriptToTimelineCard(),
                    EdlHdr10PlusCard(),
                  ],
                ),
              ),
            ),
          ),
        );
        await tester.pumpAndSettle();
        expect(tester.takeException(), isNull);
      });
    }
  });
}
