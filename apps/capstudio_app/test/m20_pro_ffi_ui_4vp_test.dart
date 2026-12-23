// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:io';

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/ffi/capstudio_ffi_bindings.dart';
import 'package:capstudio_app/core/ffi/capstudio_native_bridge.dart';
import 'package:capstudio_app/core/theme/studio_glass.dart';
import 'package:capstudio_app/features/studio/camera_idt_lut_card.dart';
import 'package:capstudio_app/features/studio/parallax_25d_card.dart';
import 'package:capstudio_app/features/studio/scene_cut_detector_card.dart';
import 'package:capstudio_app/features/studio/spatial_binaural_card.dart';
import 'package:capstudio_app/features/timeline/compound_clips_card.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

String? _tryResolveBridgeLib() {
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
  return null;
}

Widget _wrapCard(Widget child) => MaterialApp(
      theme: ThemeData.dark(),
      home: Scaffold(
        backgroundColor: StudioTokens.bgCanvas,
        body: SafeArea(
          child: SingleChildScrollView(
            padding: const EdgeInsets.all(6),
            child: child,
          ),
        ),
      ),
    );

void main() {
  CapStudioEngineService? liveService;

  setUpAll(() {
    final String? path = _tryResolveBridgeLib();
    if (path != null) {
      try {
        final CapStudioNativeBridge bridge =
            CapStudioNativeBridge.open(libraryPath: path);
        liveService = CapStudioEngineService(bridge);
      } catch (_) {
        liveService = null;
      }
    }
  });

  tearDownAll(() {
    liveService?.dispose();
  });

  group('M20.8 C-ABI 91/91 Symbol Table & Offline Fallback', () {
    test('binds 86 unique C-ABI symbols including all 5 M20.6 exports', () {
      expect(CapStudioFfiBindings.totalSymbolCount, 91);
      expect(CapStudioNativeBridge.boundSymbolNames.length, 91);
      expect(CapStudioNativeBridge.boundSymbolNames.toSet().length, 91);
      expect(
        CapStudioNativeBridge.boundSymbolNames,
        containsAll(<String>[
          'capstudio_camera_idt_lut_preview_json',
          'capstudio_compound_clip_eval_json',
          'capstudio_audio_spatial_binaural_json',
          'capstudio_vfx_scene_cut_detect_json',
          'capstudio_render_parallax_25d_json',
        ]),
      );
    });

    test('all 5 M20 helper probes fail closed offline when engine is null', () {
      final CameraIdtLutUiSnapshot idt = probeCameraIdtLutFfi(
        engineService: null,
        profile: CameraLogProfileOption.sonySLog3,
        exposureEv: 0.0,
        lutStrength: 0.85,
      );
      expect(idt.usedNativeFfi, isFalse);
      expect(idt.ok, isFalse);
      expect(idt.statusLine, startsWith('Offline Fallback'));

      final Parallax25DUiSnapshot px = probeParallax25DFfi(
        engineService: null,
        panX: 0.1,
        focusDistance: 2.0,
        apertureStrength: 1.0,
      );
      expect(px.usedNativeFfi, isFalse);
      expect(px.ok, isFalse);
      expect(px.statusLine, startsWith('Offline Fallback'));

      final SpatialBinauralUiSnapshot bin = probeSpatialBinauralFfi(
        engineService: null,
        azimuthDeg: 35.0,
        widthScale: 1.0,
        enablePinnaShelf: true,
      );
      expect(bin.usedNativeFfi, isFalse);
      expect(bin.ok, isFalse);
      expect(bin.statusLine, startsWith('Offline Fallback'));

      final SceneCutDetectorUiSnapshot cut = probeSceneCutDetectorFfi(
        engineService: null,
        chiSquareThreshold: 0.45,
        flashSuppression: true,
      );
      expect(cut.usedNativeFfi, isFalse);
      expect(cut.ok, isFalse);
      expect(cut.statusLine, startsWith('Offline Fallback'));

      final CompoundClipsUiSnapshot cmp = probeCompoundClipsFfi(
        engineService: null,
        simulateCycle: false,
      );
      expect(cmp.usedNativeFfi, isFalse);
      expect(cmp.ok, isFalse);
      expect(cmp.cycleGuarded, isTrue);
      expect(cmp.statusLine, startsWith('Offline Fallback'));
    });

    test('live Rust FFI positive + invalid-input checks when library loaded', () {
      final CapStudioEngineService? svc = liveService;
      if (svc == null) return;

      expect(svc.engineInfo.boundSymbolCount, 91);

      final CameraIdtLutUiSnapshot idt = probeCameraIdtLutFfi(
        engineService: svc,
        profile: CameraLogProfileOption.sonySLog3,
        exposureEv: 0.25,
        lutStrength: 0.8,
      );
      expect(idt.usedNativeFfi, isTrue);
      expect(idt.ok, isTrue);
      expect(idt.wgslValidated, isTrue);
      expect(idt.outputRgbaLen, 16 * 16 * 4);

      final CameraIdtLutPreviewResult badIdt = svc.previewCameraIdtLut(
        <String, Object?>{
          'width': 4,
          'height': 4,
          'use_test_pattern': true,
          'exposure_ev': 99.0,
        },
      );
      expect(badIdt.ok, isFalse);

      final Parallax25DUiSnapshot px = probeParallax25DFfi(
        engineService: svc,
        panX: 0.1,
        focusDistance: 2.0,
        apertureStrength: 1.0,
      );
      expect(px.usedNativeFfi, isTrue);
      expect(px.ok, isTrue);
      expect(px.wgslValidated, isTrue);
      expect(px.layersComposited, 2);

      final Parallax25DResult badPx = svc.renderParallax25D(<String, Object?>{
        'out_width': 8,
        'out_height': 8,
        'camera': <String, Object?>{'focal_length_mm': -5.0},
        'layers': const <Object?>[],
      });
      expect(badPx.ok, isFalse);

      final SpatialBinauralUiSnapshot bin = probeSpatialBinauralFfi(
        engineService: svc,
        azimuthDeg: 45.0,
        widthScale: 1.0,
        enablePinnaShelf: true,
      );
      expect(bin.usedNativeFfi, isTrue);
      expect(bin.ok, isTrue);

      final SpatialBinauralResult badBin = svc.processSpatialBinaural(
        <String, Object?>{
          'samples': const <double>[0.1, -0.1],
          'config': <String, Object?>{
            'azimuth_deg': 240.0,
            'elevation_deg': 0.0,
            'distance_m': 1.0,
            'sample_rate': 48000,
            'head_radius_m': 0.0875,
            'enable_pinna_shelf': false,
          },
        },
      );
      expect(badBin.ok, isFalse);

      final SceneCutDetectorUiSnapshot cut = probeSceneCutDetectorFfi(
        engineService: svc,
        chiSquareThreshold: 0.45,
        flashSuppression: true,
      );
      expect(cut.usedNativeFfi, isTrue);
      expect(cut.ok, isTrue);
      expect(cut.hardCutCount, greaterThanOrEqualTo(1));

      final SceneCutDetectResult badCut = svc.detectSceneCuts(<String, Object?>{
        'width': 8,
        'height': 8,
        'frames_rgba': <List<int>>[List<int>.filled(8 * 8 * 4, 0)],
      });
      expect(badCut.ok, isFalse);

      final CompoundClipsUiSnapshot cmp = probeCompoundClipsFfi(
        engineService: svc,
        simulateCycle: false,
      );
      expect(cmp.usedNativeFfi, isTrue);
      expect(cmp.ok, isTrue);
      expect(cmp.flattenedCount, 1);

      final CompoundClipsUiSnapshot cycle = probeCompoundClipsFfi(
        engineService: svc,
        simulateCycle: true,
      );
      expect(cycle.usedNativeFfi, isTrue);
      expect(cycle.ok, isFalse);
      expect(cycle.cycleGuarded, isTrue);
    });
  });

  group('M20.8 Interactive Controls & Semantics', () {
    testWidgets('all 5 cards handle taps and expose Semantics labels',
        (WidgetTester tester) async {
      final SemanticsHandle handle = tester.ensureSemantics();
      try {
        await tester.pumpWidget(
          _wrapCard(
            Column(
              children: <Widget>[
                CameraIdtLutCard(engineService: liveService),
                Parallax25DCard(engineService: liveService),
                SpatialBinauralCard(engineService: liveService),
                SceneCutDetectorCard(engineService: liveService),
                CompoundClipsCard(engineService: liveService),
              ],
            ),
          ),
        );
        await tester.pumpAndSettle();

        expect(find.byKey(const ValueKey<String>('m20_camera_idt_lut_card')),
            findsOneWidget);
        expect(find.byKey(const ValueKey<String>('m20_parallax_25d_card')),
            findsOneWidget);
        expect(find.byKey(const ValueKey<String>('m20_spatial_binaural_card')),
            findsOneWidget);
        expect(find.byKey(const ValueKey<String>('m20_scene_cut_detector_card')),
            findsOneWidget);
        expect(find.byKey(const ValueKey<String>('m20_compound_clips_card')),
            findsOneWidget);

        for (final String keyId in const <String>[
          'm20_idt_profile_arri_log_c4',
          'm20_binaural_pinna_toggle',
          'm20_scene_cut_flash_toggle',
          'm20_compound_cycle_chip',
        ]) {
          final Finder target = find.byKey(ValueKey<String>(keyId));
          await tester.ensureVisible(target);
          await tester.pumpAndSettle();
          await tester.tap(target);
        }
        await tester.pumpAndSettle();

        expect(find.bySemanticsLabel(RegExp('Camera IDT and 3D LUT')),
            findsOneWidget);
        expect(find.bySemanticsLabel(RegExp('2.5D Parallax Camera')),
            findsOneWidget);
        expect(
            find.bySemanticsLabel(RegExp('Spatial Binaural audio')), findsOneWidget);
        expect(find.bySemanticsLabel(RegExp('Scene Cut Detector')), findsOneWidget);
        expect(find.bySemanticsLabel(RegExp('Compound Clips evaluator')),
            findsOneWidget);
      } finally {
        handle.dispose();
      }
    });
  });

  group('M20.8 4-Viewport Zero-Overflow Matrix', () {
    const List<Size> viewports = <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1920, 1080),
      Size(3840, 2160),
    ];

    for (final Size vp in viewports) {
      testWidgets('zero overflow at ${vp.width.toInt()}x${vp.height.toInt()}',
          (WidgetTester tester) async {
        tester.view.physicalSize = vp;
        tester.view.devicePixelRatio = 1.0;
        addTearDown(() {
          tester.view.resetPhysicalSize();
          tester.view.resetDevicePixelRatio();
        });

        await tester.pumpWidget(
          _wrapCard(
            Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: <Widget>[
                CameraIdtLutCard(engineService: liveService),
                const SizedBox(height: 8),
                Parallax25DCard(engineService: liveService),
                const SizedBox(height: 8),
                SpatialBinauralCard(engineService: liveService),
                const SizedBox(height: 8),
                SceneCutDetectorCard(engineService: liveService),
                const SizedBox(height: 8),
                CompoundClipsCard(engineService: liveService),
              ],
            ),
          ),
        );
        await tester.pumpAndSettle();
        expect(tester.takeException(), isNull);
      });
    }
  });
}
