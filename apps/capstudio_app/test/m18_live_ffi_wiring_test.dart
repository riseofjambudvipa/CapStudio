// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:io';

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/ffi/capstudio_native_bridge.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/exporter/c2pa_interchange_card.dart';
import 'package:capstudio_app/features/exporter/c2pa_interchange_ffi_bridge.dart';
import 'package:capstudio_app/features/exporter/c2pa_interchange_model.dart';
import 'package:capstudio_app/features/plugins/wasm_plugin_ffi_bridge.dart';
import 'package:capstudio_app/features/plugins/wasm_plugin_manager_screen.dart';
import 'package:capstudio_app/features/plugins/wasm_plugin_models.dart';
import 'package:capstudio_app/features/studio/pro_m7_inspector.dart';
import 'package:capstudio_app/features/studio/vfx_stabilizer_card.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

String _resolveBridgeLib() {
  final String? explicit = Platform.environment['CAPSTUDIO_BRIDGE_LIB'];
  if (explicit != null && explicit.isNotEmpty && File(explicit).existsSync()) {
    return explicit;
  }
  final String cargoTarget = Platform.environment['CARGO_TARGET_DIR'] ?? '';
  final String libName = Platform.isWindows
      ? 'capstudio_bridge.dll'
      : Platform.isMacOS
          ? 'libcapstudio_bridge.dylib'
          : 'libcapstudio_bridge.so';
  final List<String> candidates = <String>[
    if (cargoTarget.isNotEmpty) '$cargoTarget/debug/deps/$libName',
    if (cargoTarget.isNotEmpty) '$cargoTarget/debug/$libName',
    if (cargoTarget.isNotEmpty) '$cargoTarget/release/$libName',
    libName,
  ];
  for (final String path in candidates) {
    if (File(path).existsSync()) return path;
  }
  throw StateError('Unable to locate $libName in $candidates');
}

Widget _wrapGlass(Widget child) {
  return MaterialApp(
    theme: StudioPalettes.obsidianPro.toThemeData(),
    home: Scaffold(body: child),
  );
}

void main() {
  late CapStudioNativeBridge bridge;
  late CapStudioEngineService service;

  setUpAll(() {
    bridge = CapStudioNativeBridge.open(libraryPath: _resolveBridgeLib());
    service = CapStudioEngineService(bridge);
  });

  tearDownAll(() => service.dispose());

  group('M18.8 Live Rust FFI Bridges (Positive, Negative & Offline Fallback)', () {
    test('probeC2paAndInterchangeFfi signs/verifies C2PA 2.5 + OTIO/FCPXML and catches tampering', () {
      final C2paInterchangeFfiSnapshot otio = probeC2paAndInterchangeFfi(
        engineService: service,
        config: const C2paInterchangeConfig(
          projectTitle: 'LaunchReel',
          interchangeFormat: NleInterchangeFormat.otio,
          c2paEnabled: true,
          containsSyntheticMedia: true,
        ),
      );
      expect(otio.usedNativeFfi, isTrue);
      expect(otio.c2paOk, isTrue);
      expect(otio.c2paValid, isTrue);
      expect(otio.signatureAlg, 'Ed25519');
      expect(otio.hashedBoxCount, 3);
      expect(otio.conformOk, isTrue);
      expect(otio.conformLossless, isTrue);
      expect(otio.roundtripClipName, 'LaunchReel');
      expect(otio.statusLine, contains('Rust FFI'));

      final C2paInterchangeFfiSnapshot fcpxml = probeC2paAndInterchangeFfi(
        engineService: service,
        config: const C2paInterchangeConfig(
          projectTitle: 'CinemaCut',
          interchangeFormat: NleInterchangeFormat.fcpxml111,
          c2paEnabled: false,
        ),
      );
      expect(fcpxml.usedNativeFfi, isTrue);
      expect(fcpxml.conformOk, isTrue);
      expect(fcpxml.conformFormat, 'fcpxml');
      expect(fcpxml.statusLine, contains('C2PA Off'));

      final C2paInterchangeFfiSnapshot tampered = probeC2paAndInterchangeFfi(
        engineService: service,
        config: const C2paInterchangeConfig(c2paEnabled: true),
        tamperLastByte: true,
      );
      expect(tampered.usedNativeFfi, isTrue);
      expect(tampered.c2paValid, isFalse);

      final C2paInterchangeFfiSnapshot offline = probeC2paAndInterchangeFfi(
        engineService: null,
        config: const C2paInterchangeConfig(),
      );
      expect(offline.usedNativeFfi, isFalse);
      expect(offline.statusLine, contains('Offline'));
    });

    test('executeWasmPluginDryRunFfi runs real Rust wasmi sandbox and blocks tampered plugins/hashes', () {
      final WasmPluginManagerController ctrl = WasmPluginManagerController(
        engineService: service,
      );
      addTearDown(ctrl.dispose);

      expect(ctrl.isNativeWasmLive, isTrue);
      final WasmPluginEntry verified = ctrl.plugins.first;
      final WasmDryRunFfiSnapshot live = executeWasmPluginDryRunFfi(
        engineService: service,
        entry: verified,
      );
      expect(live.usedNativeFfi, isTrue);
      expect(live.ok, isTrue);
      expect(live.returnValue, 42);
      expect(live.fuelConsumed, greaterThan(0));
      expect(live.statusLine, contains('Rust wasmi FFI'));

      final WasmDryRunFfiSnapshot tamperedHash = executeWasmPluginDryRunFfi(
        engineService: service,
        entry: verified,
        tamperSha256: true,
      );
      expect(tamperedHash.usedNativeFfi, isTrue);
      expect(tamperedHash.ok, isFalse);

      final WasmPluginEntry untrusted = ctrl.plugins.last;
      final WasmDryRunFfiSnapshot blocked = executeWasmPluginDryRunFfi(
        engineService: service,
        entry: untrusted,
      );
      expect(blocked.ok, isFalse);

      final WasmDryRunFfiSnapshot offline = executeWasmPluginDryRunFfi(
        engineService: null,
        entry: verified,
      );
      expect(offline.usedNativeFfi, isFalse);
      expect(offline.ok, isTrue);
    });

    test('probeVfxStabilizeFfi runs real L1 stabilizer and fails closed on invalid config/offline', () {
      final VfxStabilizerUiSnapshot live = probeVfxStabilizeFfi(
        engineService: service,
        preset: VfxStabilizerPreset.actionWalk,
        lambdaVelocity: 32.0,
        maxCropRatio: 0.18,
      );
      expect(live.usedNativeFfi, isTrue);
      expect(live.ok, isTrue);
      expect(live.correctionCount, 12);
      expect(live.recommendedZoomScale, greaterThanOrEqualTo(1.0));
      expect(live.peakCropRatio, lessThanOrEqualTo(0.18));
      expect(live.statusLine, contains('Rust FFI'));

      final VfxStabilizerUiSnapshot invalid = probeVfxStabilizeFfi(
        engineService: service,
        preset: VfxStabilizerPreset.handheldVlog,
        lambdaVelocity: -5.0,
        maxCropRatio: 0.90,
      );
      expect(invalid.usedNativeFfi, isTrue);
      expect(invalid.ok, isFalse);
      expect(invalid.statusLine, contains('Error:'));

      final VfxStabilizerUiSnapshot offline = probeVfxStabilizeFfi(
        engineService: null,
        preset: VfxStabilizerPreset.cinemaPan,
        lambdaVelocity: 24.0,
        maxCropRatio: 0.10,
      );
      expect(offline.usedNativeFfi, isFalse);
      expect(offline.statusLine, contains('Offline'));
    });
  });

  group('M18.8 Live Rust FFI Widget E2E & 4-Viewport Zero-Overflow QA', () {
    testWidgets('C2paInterchangeCard, WasmPluginManagerScreen & VfxStabilizerCard execute live Rust FFI', (
      WidgetTester tester,
    ) async {
      await tester.binding.setSurfaceSize(const Size(1280, 900));
      addTearDown(() => tester.binding.setSurfaceSize(null));

      // 1. C2paInterchangeCard live preview & validate
      await tester.pumpWidget(_wrapGlass(SingleChildScrollView(child: C2paInterchangeCard(engineService: service))));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const Key('nle_preview_validate_button')));
      await tester.pumpAndSettle();
      expect(find.byKey(const Key('c2pa_ffi_status_text')), findsOneWidget);
      final Text c2paStatus = tester.widget<Text>(find.byKey(const Key('c2pa_ffi_status_text')));
      expect(c2paStatus.data, contains('Rust FFI'));
      expect(c2paStatus.data, contains('Ed25519'));

      // 2. WasmPluginManagerScreen live wasmi dry-run
      await tester.pumpWidget(_wrapGlass(WasmPluginManagerScreen(engineService: service)));
      await tester.pumpAndSettle();
      expect(find.byKey(const Key('wasm_plugin_ffi_badge')), findsOneWidget);
      await tester.tap(find.byKey(const Key('wasm_plugin_run_vskill.kinetic_emphasis')));
      await tester.pumpAndSettle();
      final Text wasmBanner = tester.widget<Text>(find.byKey(const Key('wasm_plugin_status_banner')));
      expect(wasmBanner.data, contains('Rust wasmi FFI'));

      // 3. VfxStabilizerCard inside ProM7Inspector (Reframe tab)
      await tester.pumpWidget(
        _wrapGlass(ProM7Inspector(initialTab: ProM7Tab.reframe, engineService: service)),
      );
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey<String>('m18_vfx_stabilizer_card')), findsOneWidget);
      await tester.ensureVisible(find.byKey(const ValueKey<String>('m18_vfx_stab_preset_locked_tripod')));
      await tester.tap(find.byKey(const ValueKey<String>('m18_vfx_stab_preset_locked_tripod')));
      await tester.pumpAndSettle();
      final Text stabStatus = tester.widget<Text>(find.byKey(const ValueKey<String>('m18_vfx_stab_status')));
      expect(stabStatus.data, contains('Rust FFI'));
      expect(tester.takeException(), isNull);
    });

    for (final Size vp in const <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1920, 1080),
      Size(3840, 2160),
    ]) {
      testWidgets('Zero RenderFlex overflow across M18.8 live FFI widgets at ${vp.width.toInt()}x${vp.height.toInt()}', (
        WidgetTester tester,
      ) async {
        await tester.binding.setSurfaceSize(vp);
        addTearDown(() => tester.binding.setSurfaceSize(null));

        await tester.pumpWidget(_wrapGlass(SingleChildScrollView(child: C2paInterchangeCard(engineService: service))));
        await tester.pumpAndSettle();
        expect(tester.takeException(), isNull);

        await tester.pumpWidget(_wrapGlass(WasmPluginManagerScreen(engineService: service)));
        await tester.pumpAndSettle();
        expect(tester.takeException(), isNull);

        await tester.pumpWidget(_wrapGlass(SingleChildScrollView(child: VfxStabilizerCard(engineService: service))));
        await tester.pumpAndSettle();
        expect(tester.takeException(), isNull);
      });
    }
  });
}
