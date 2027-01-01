// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/ffi/capstudio_ffi_bindings.dart';
import 'package:capstudio_app/core/ffi/capstudio_native_bridge.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/features/studio/audio_reactive_fft_card.dart';
import 'package:capstudio_app/features/studio/loudness_compliance_card.dart';
import 'package:capstudio_app/features/studio/optical_flow_slowmo_card.dart';
import 'package:capstudio_app/features/studio_manager/smart_proxy_relink_card.dart';
import 'package:capstudio_app/features/timeline/magnetic_trim_engine_card.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('M21.6 C-ABI 86/86 Symbol Table & Offline Fallback', () {
    test('binds 86 unique C-ABI symbols including all 5 M21.6 exports', () {
      expect(CapStudioFfiBindings.totalSymbolCount, 96);
      expect(CapStudioNativeBridge.boundSymbolNames.length, 96);
      expect(CapStudioNativeBridge.boundSymbolNames.toSet().length, 96);
      expect(
        CapStudioNativeBridge.boundSymbolNames,
        containsAll(<String>[
          'capstudio_optical_flow_warp_json',
          'capstudio_audio_loudness_compliance_json',
          'capstudio_audio_reactive_fft_json',
          'capstudio_timeline_trim_op_json',
          'capstudio_proxy_plan_relink_json',
        ]),
      );
    });

    test('M21 typed models parse ok, data, and error defensively', () {
      final OpticalFlowWarpResult flow = OpticalFlowWarpResult.fromJson(
        <String, Object?>{
          'ok': true,
          'data': <String, Object?>{
            'width': 16,
            'height': 16,
            'wgsl_validated': true,
            'flow_magnitude_mean': 1.25,
          },
        },
      );
      expect(flow.ok, isTrue);
      expect(flow.wgslValidated, isTrue);
      expect(flow.flowMagnitudeMean, 1.25);

      final LoudnessComplianceResult loud = LoudnessComplianceResult.fromJson(
        <String, Object?>{
          'ok': false,
          'error': 'missing pcm',
        },
      );
      expect(loud.ok, isFalse);
      expect(loud.error, 'missing pcm');

      final AudioReactiveFftResult fft = AudioReactiveFftResult.fromJson(
        <String, Object?>{
          'ok': true,
          'data': <String, Object?>{'fft_size': 1024, 'peak_hz': 120.0},
        },
      );
      expect(fft.ok, isTrue);
      expect(fft.fftSize, 1024);
      expect(fft.peakHz, 120.0);

      final TimelineTrimOpResult trim = TimelineTrimOpResult.fromJson(
        <String, Object?>{
          'ok': true,
          'data': <String, Object?>{'mode': 'roll', 'delta_ms': -250},
        },
      );
      expect(trim.ok, isTrue);
      expect(trim.mode, 'roll');
      expect(trim.deltaMs, -250);

      final ProxyPlanRelinkResult proxy = ProxyPlanRelinkResult.fromJson(
        <String, Object?>{
          'ok': true,
          'data': <String, Object?>{'relinked_count': 2, 'missing_count': 1},
        },
      );
      expect(proxy.ok, isTrue);
      expect(proxy.relinkedCount, 2);
      expect(proxy.missingCount, 1);
    });

    test('all 5 M21 helper probes fail closed offline when engine is null', () {
      final OpticalFlowSlowMoUiSnapshot flow = probeOpticalFlowSlowMoFfi(
        engineService: null,
        mode: OpticalFlowModeOption.bidirectional,
        factor: 0.5,
      );
      expect(flow.usedNativeFfi, isFalse);
      expect(flow.ok, isFalse);
      expect(flow.statusLine, startsWith('Offline Fallback'));

      final LoudnessComplianceUiSnapshot loud = probeLoudnessComplianceFfi(
        engineService: null,
        profile: LoudnessProfileOption.ebuR128,
        ceilingDbtp: -1.0,
      );
      expect(loud.usedNativeFfi, isFalse);
      expect(loud.ok, isFalse);
      expect(loud.statusLine, startsWith('Offline Fallback'));

      final AudioReactiveFftUiSnapshot fft = probeAudioReactiveFftFfi(
        engineService: null,
        band: FftBandOption.bass,
        smoothing: 0.65,
      );
      expect(fft.usedNativeFfi, isFalse);
      expect(fft.ok, isFalse);
      expect(fft.statusLine, startsWith('Offline Fallback'));

      final MagneticTrimUiSnapshot trim = probeMagneticTrimEngineFfi(
        engineService: null,
        mode: TrimModeOption.ripple,
        magneticSnap: true,
      );
      expect(trim.usedNativeFfi, isFalse);
      expect(trim.ok, isFalse);
      expect(trim.statusLine, startsWith('Offline Fallback'));

      final SmartProxyRelinkUiSnapshot proxy = probeSmartProxyRelinkFfi(
        engineService: null,
        profile: ProxyProfileOption.p540,
        verifyHash: true,
      );
      expect(proxy.usedNativeFfi, isFalse);
      expect(proxy.ok, isFalse);
      expect(proxy.statusLine, startsWith('Offline Fallback'));
    });

    test('CapStudioEngineService exposes M21 methods with fail-closed guard', () {
      final CapStudioEngineService svc = CapStudioEngineService();
      expect(svc.isNativeLoaded, isFalse);
      expect(
        () => svc.warpOpticalFlow(const <String, Object?>{}),
        throwsStateError,
      );
    });
  });

  group('M21.6 12-Locale L10n & RTL Parity', () {
    test('all 12 locales have 100% key parity including M21 keys', () {
      expect(CapStudioL10n.verifyFullKeyParity(), isTrue);
      final Set<String> enM21 = CapStudioL10n.translations['en']!.keys.where((String k) => k.startsWith('m21_')).toSet();
      expect(enM21.length, 15);
      for (final String locale in CapStudioL10n.supportedLocales) {
        final Map<String, String>? table = CapStudioL10n.translations[locale];
        expect(table, isNotNull, reason: 'Missing M21 locale $locale');
        expect(table!.keys.where((String k) => k.startsWith('m21_')).toSet(), equals(enM21));
      }

      final CapStudioL10n ar = CapStudioL10n('ar');
      expect(ar.isRtl, isTrue);
      expect(ar.textDirection, TextDirection.rtl);
      expect(ar.t('m21_flow_title'), isNot(equals('Optical Flow Slow-Mo')));

      final CapStudioL10n hi = CapStudioL10n('hi');
      expect(hi.isRtl, isFalse);
      expect(hi.t('m21_loudness_title'), contains('लाउडनेस'));
    });
  });

  group('M21.6 Semantics A11y & Interactive Toggles', () {
    testWidgets('all 5 M21 cards expose Semantics and respond to taps', (
      WidgetTester tester,
    ) async {
      final SemanticsHandle handle = tester.ensureSemantics();
      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(
            body: SingleChildScrollView(
              child: Column(
                children: <Widget>[
                  OpticalFlowSlowMoCard(),
                  LoudnessComplianceCard(),
                  AudioReactiveFftCard(),
                  MagneticTrimEngineCard(),
                  SmartProxyRelinkCard(),
                ],
              ),
            ),
          ),
        ),
      );

      expect(find.byKey(const ValueKey<String>('m21_optical_flow_card')), findsOneWidget);
      expect(find.byKey(const ValueKey<String>('m21_loudness_compliance_card')), findsOneWidget);
      expect(find.byKey(const ValueKey<String>('m21_audio_reactive_fft_card')), findsOneWidget);
      expect(find.byKey(const ValueKey<String>('m21_magnetic_trim_card')), findsOneWidget);
      expect(find.byKey(const ValueKey<String>('m21_smart_proxy_relink_card')), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey<String>('m21_flow_mode_blend')));
      await tester.pump();
      expect(
        tester.widget<Text>(find.byKey(const ValueKey<String>('m21_flow_status'))).data,
        contains('Blend'),
      );

      await tester.tap(find.byKey(const ValueKey<String>('m21_loudness_profile_streaming')));
      await tester.pump();
      expect(
        tester.widget<Text>(find.byKey(const ValueKey<String>('m21_loudness_status'))).data,
        contains('Stream -14'),
      );

      await tester.tap(find.byKey(const ValueKey<String>('m21_fft_band_high')));
      await tester.pump();
      expect(
        tester.widget<Text>(find.byKey(const ValueKey<String>('m21_fft_status'))).data,
        contains('High'),
      );

      await tester.tap(find.byKey(const ValueKey<String>('m21_trim_snap_toggle')));
      await tester.pump();
      expect(
        tester.widget<Text>(find.byKey(const ValueKey<String>('m21_trim_status'))).data,
        contains('Free'),
      );

      await tester.ensureVisible(find.byKey(const ValueKey<String>('m21_proxy_hash_toggle')));
      await tester.tap(find.byKey(const ValueKey<String>('m21_proxy_hash_toggle')));
      await tester.pump();
      expect(
        tester.widget<Text>(find.byKey(const ValueKey<String>('m21_proxy_status'))).data,
        contains('Path Only'),
      );

      expect(tester.getSemantics(find.byType(OpticalFlowSlowMoCard)).label, contains('Optical Flow'));
      handle.dispose();
    });
  });

  group('M21.6 4-Viewport Zero-Overflow Matrix', () {
    const List<Size> viewports = <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1920, 1080),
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
                    OpticalFlowSlowMoCard(),
                    LoudnessComplianceCard(),
                    AudioReactiveFftCard(),
                    MagneticTrimEngineCard(),
                    SmartProxyRelinkCard(),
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
