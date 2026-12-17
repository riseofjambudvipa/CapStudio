// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:io';

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/features/editor_panels/denoise_depth_ffi_adapter.dart';
import 'package:capstudio_app/features/editor_panels/denoise_depth_panel.dart';
import 'package:capstudio_app/features/editor_panels/editor_panels_screen.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

String _resolveCompiledBridgePath() {
  final String? envOverride = Platform.environment['CAPSTUDIO_BRIDGE_LIB'];
  if (envOverride != null && File(envOverride).existsSync()) {
    return envOverride;
  }
  final String cargoTarget =
      Platform.environment['CARGO_TARGET_DIR'] ?? '/tmp/cargo_target';
  for (final String path in <String>[
    '$cargoTarget/release/libcapstudio_bridge.so',
    '$cargoTarget/debug/libcapstudio_bridge.so',
  ]) {
    if (File(path).existsSync()) return path;
  }
  throw StateError('Compiled libcapstudio_bridge.so not found in $cargoTarget.');
}

void main() {
  late CapStudioEngineService engine;

  setUpAll(() {
    engine = CapStudioEngineService();
    expect(
      engine.initialize(libraryPath: _resolveCompiledBridgePath()),
      isTrue,
      reason: engine.lastError,
    );
  });

  tearDownAll(() {
    engine.dispose();
  });

  group('M14.3 Live Rust FFI — Denoise/Matting & Firewall', () {
    test('permits DeepFilterNet3, MediaPipe Selfie, MODNet, and U2-Netp under mobile caps', () {
      final DenoiseDepthFfiAdapter adapter = DenoiseDepthFfiAdapter(engineService: engine);
      expect(adapter.isNativeAvailable, isTrue);

      for (final DenoiseMattingPreset preset in kPermissiveDenoiseMattingPresets) {
        expect(
          DenoiseMattingFirewall.validateCandidate(
            modelId: preset.modelId,
            taskWireValue: preset.task.wireValue,
            licenseSpdx: preset.licenseSpdx,
            weightMib: preset.weightMib,
          ),
          isNull,
          reason: 'Expected ${preset.displayName} to pass firewall',
        );
        final DenoiseMattingProbeResult res = adapter.probeDenoiseMatting(
          preset: preset,
          emaAlpha: 0.5,
          prevMatte: const <int>[0, 100, 200, 255],
          currMatte: const <int>[100, 100, 100, 255],
        );
        expect(res.ok, isTrue, reason: '${preset.displayName}: ${res.error}');
        expect(res.usedNativeFfi, isTrue);
        expect(res.registeredModelCount, 5);
        expect(res.recommendedDenoiser, isNotNull);
        expect(res.recommendedMatting, isNotNull);
        expect(res.emaPixelCount, 4);
        expect(res.smoothedMatte.length, 4);
        expect(res.allowedSpdxLicenses, containsAll(<String>['MIT', 'Apache-2.0']));
      }
    });

    test('rejects banned RMBG-2.0, RMBG-3.0, RobustVideoMatting, GPL/CC-BY-NC, and oversized models', () {
      final DenoiseDepthFfiAdapter adapter = DenoiseDepthFfiAdapter(engineService: engine);
      const String dummySha =
          '0000000000000000000000000000000000000000000000000000000000000000';

      final List<Map<String, Object?>> rejectedModels = <Map<String, Object?>>[
        <String, Object?>{
          'model_id': 'bria-RMBG-2.0-onnx',
          'task': 'portrait_matting',
          'license_spdx': 'Apache-2.0',
          'weight_mib': 24.0,
          'estimated_ram_mb': 64,
          'sha256_hex': dummySha,
        },
        <String, Object?>{
          'model_id': 'RMBG-3.0-fp16',
          'task': 'portrait_matting',
          'license_spdx': 'CC-BY-NC-4.0',
          'weight_mib': 30.0,
          'estimated_ram_mb': 64,
          'sha256_hex': dummySha,
        },
        <String, Object?>{
          'model_id': 'RobustVideoMatting-mobilenetv3',
          'task': 'portrait_matting',
          'license_spdx': 'GPL-3.0-only',
          'weight_mib': 14.0,
          'estimated_ram_mb': 48,
          'sha256_hex': dummySha,
        },
        <String, Object?>{
          'model_id': 'oversized-denoiser-onnx',
          'task': 'speech_denoise',
          'license_spdx': 'MIT',
          'weight_mib': 55.0,
          'estimated_ram_mb': 64,
          'sha256_hex': dummySha,
          'sample_rate_hz': 48000,
        },
        <String, Object?>{
          'model_id': 'oversized-matting-onnx',
          'task': 'portrait_matting',
          'license_spdx': 'Apache-2.0',
          'weight_mib': 85.0,
          'estimated_ram_mb': 64,
          'sha256_hex': dummySha,
        },
      ];

      for (final Map<String, Object?> bad in rejectedModels) {
        final DenoiseMattingProbeResult res =
            adapter.probeDenoiseMatting(customModel: bad);
        expect(res.ok, isFalse, reason: 'Expected rejection for ${bad['model_id']}');
        expect(res.usedNativeFfi, isTrue);
        expect(res.error, isNotNull);
      }
    });
  });

  group('M14.3 Live Rust FFI — 3-Layer Depth-Behind-Subject WGSL & Offline Fallback', () {
    test('validates WGSL via naga and verifies 3-layer CPU parity + fails closed on 0x0', () {
      final DenoiseDepthFfiAdapter adapter = DenoiseDepthFfiAdapter(engineService: engine);
      final DepthBehindSubjectProbeResult ok = adapter.probeDepthBehindSubject(
        width: 2,
        height: 2,
        matteThreshold: 0.5,
        edgeFeather: 0.1,
        captionOpacity: 0.9,
        captionBehindSubject: true,
      );
      expect(ok.ok, isTrue, reason: ok.error);
      expect(ok.usedNativeFfi, isTrue);
      expect(ok.wgslValidated, isTrue);
      expect(ok.wgslEntryPoint, 'main');
      expect(ok.wgslBytes, greaterThan(100));
      expect(ok.pixelCount, 4);
      expect(ok.foregroundPixelCount, 2);
      expect(ok.backgroundPixelCount, 2);
      expect(ok.opaqueAlphaVerified, isTrue);
      expect(ok.outputSha256Hex, hasLength(64));
      expect(ok.outputRgba.length, 16);

      final DepthBehindSubjectProbeResult bad = adapter.probeDepthBehindSubject(
        width: 0,
        height: 0,
      );
      expect(bad.ok, isFalse);
      expect(bad.wgslValidated, isFalse);
      expect(bad.error, isNotNull);
    });

    test('fails closed offline when engineService is null or uninitialized', () {
      final CapStudioEngineService uninit = CapStudioEngineService();
      addTearDown(uninit.dispose);

      for (final DenoiseDepthFfiAdapter adapter in <DenoiseDepthFfiAdapter>[
        const DenoiseDepthFfiAdapter(),
        DenoiseDepthFfiAdapter(engineService: uninit),
      ]) {
        expect(adapter.isNativeAvailable, isFalse);

        final DenoiseMattingProbeResult dm = adapter.probeDenoiseMatting();
        expect(dm.ok, isFalse);
        expect(dm.usedNativeFfi, isFalse);
        expect(dm.error, contains('offline fail-closed'));

        final DenoiseMattingProbeResult banned = adapter.probeDenoiseMatting(
          customModel: const <String, Object?>{
            'model_id': 'RMBG-2.0',
            'task': 'portrait_matting',
            'license_spdx': 'CC-BY-NC-4.0',
            'weight_mib': 20.0,
          },
        );
        expect(banned.ok, isFalse);
        expect(banned.error, contains('firewall blocked'));

        final DepthBehindSubjectProbeResult depth = adapter.probeDepthBehindSubject();
        expect(depth.ok, isFalse);
        expect(depth.usedNativeFfi, isFalse);
        expect(depth.wgslValidated, isFalse);
      }
    });
  });

  group('EditorPanelsScreen — Denoise & Depth Widget E2E + 3-Viewport Zero Overflow', () {
    testWidgets('wires DenoiseDepthPanel into EditorPanelsScreen with live Rust FFI and offline states', (WidgetTester tester) async {
      await tester.binding.setSurfaceSize(const Size(1280, 900));
      addTearDown(() => tester.binding.setSurfaceSize(null));

      await tester.pumpWidget(
        MaterialApp(home: EditorPanelsScreen(engineService: engine)),
      );
      await tester.pumpAndSettle();

      await tester.tap(find.byKey(const Key('editor_panel_tab_denoiseDepth')));
      await tester.pumpAndSettle();

      expect(find.byType(DenoiseDepthPanel), findsOneWidget);
      expect(find.byKey(const Key('denoise_matting_glass_card')), findsOneWidget);
      expect(find.byKey(const Key('depth_compositor_glass_card')), findsOneWidget);
      expect(find.text('Rust FFI'), findsNWidgets(2));
      expect(find.textContaining('Rust FFI OK: 5 Zero-GPL models'), findsOneWidget);
      expect(find.textContaining('WGSL naga OK'), findsOneWidget);

      await tester.tap(find.byKey(const Key('denoise_model_modnet-portrait-fp16-onnx')));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const Key('depth_caption_behind_switch')));
      await tester.pumpAndSettle();
      expect(find.textContaining('CPU parity 0fg/16bg'), findsOneWidget);

      await tester.tap(find.byKey(const Key('denoise_matting_probe_btn')));
      await tester.tap(find.byKey(const Key('depth_compositor_probe_btn')));
      await tester.pumpAndSettle();
      expect(tester.takeException(), isNull);

      // Verify offline fallback badge inside EditorPanelsScreen when engine is null.
      await tester.pumpWidget(const MaterialApp(home: EditorPanelsScreen()));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const Key('editor_panel_tab_denoiseDepth')));
      await tester.pumpAndSettle();
      expect(find.text('Offline'), findsNWidgets(2));
      expect(tester.takeException(), isNull);
    });

    for (final Size viewport in const <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1920, 1080),
    ]) {
      testWidgets('zero RenderFlex overflow at ${viewport.width.toInt()}x${viewport.height.toInt()}', (WidgetTester tester) async {
        await tester.binding.setSurfaceSize(viewport);
        addTearDown(() => tester.binding.setSurfaceSize(null));

        await tester.pumpWidget(
          MaterialApp(home: EditorPanelsScreen(engineService: engine)),
        );
        await tester.pumpAndSettle();

        final Finder tabFinder = find.byKey(const Key('editor_panel_tab_denoiseDepth'));
        await tester.ensureVisible(tabFinder);
        await tester.tap(tabFinder);
        await tester.pumpAndSettle();

        expect(find.byType(DenoiseDepthPanel), findsOneWidget);
        expect(tester.takeException(), isNull);
      });
    }
  });
}
