// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:io';
import 'dart:math' as math;

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/ffi/capstudio_native_bridge.dart';
import 'package:flutter_test/flutter_test.dart';

String _resolveCompiledBridgePath() {
  final String? envOverride = Platform.environment['CAPSTUDIO_BRIDGE_LIB'];
  if (envOverride != null && File(envOverride).existsSync()) {
    return envOverride;
  }
  final String cargoTarget =
      Platform.environment['CARGO_TARGET_DIR'] ?? '/tmp/cargo_target';
  final List<String> candidates = <String>[
    '$cargoTarget/release/libcapstudio_bridge.so',
    '$cargoTarget/debug/libcapstudio_bridge.so',
  ];
  for (final String candidate in candidates) {
    if (File(candidate).existsSync()) {
      return candidate;
    }
  }
  throw StateError(
    'Compiled libcapstudio_bridge.so not found in $candidates; run cargo build -p capstudio-bridge first.',
  );
}

const String _validCubeLut2x2x2 = '''
TITLE "Cinema Warm"
LUT_3D_SIZE 2
0.0 0.0 0.0
1.0 0.0 0.0
0.0 1.0 0.0
1.0 1.0 0.0
0.0 0.0 1.0
1.0 0.0 1.0
0.0 1.0 1.0
1.0 1.0 1.0
''';

void main() {
  late String libPath;
  late CapStudioNativeBridge bridge;

  setUpAll(() {
    libPath = _resolveCompiledBridgePath();
    bridge = CapStudioNativeBridge.open(libraryPath: libPath);
  });

  test('Pro NLE C-ABI bindings: GPU transitions, Cube LUT, keyframes, audio mastering, auto-reframe', () {
    final List<GpuTransitionDescriptor> transitions = bridge.listGpuTransitions();
    expect(transitions.length, 4);
    expect(
      transitions.map((GpuTransitionDescriptor t) => t.shaderId),
      containsAll(<String>['transition_crossfade', 'transition_directional_wipe', 'transition_zoom_blur', 'transition_whip_pan']),
    );
    expect(transitions.every((GpuTransitionDescriptor t) => t.wgslBytes > 0), isTrue);

    final CubeLutValidationResult lut = bridge.validateCubeLut(_validCubeLut2x2x2);
    expect(lut.ok, isTrue, reason: lut.error);
    expect(lut.title, 'Cinema Warm');
    expect(lut.gridSize, 2);
    expect(lut.entryCount, 8);
    expect(lut.vramBytesRgba16f, greaterThan(0));
    expect(lut.fitsMobileVramBudget, isTrue);

    final Map<String, Object?> curve = bridge.evalKeyframeCurve(<String, Object?>{
      'keyframes': <Map<String, Object?>>[
        <String, Object?>{
          'time': <String, Object?>{'num': 0, 'den': 1},
          'value': 0.0,
          'easing': <String, Object?>{
            'Spring': <String, Object?>{
              'stiffness': 180.0,
              'damping': 12.0,
              'mass': 1.0,
              'initial_velocity': 0.0,
            },
          },
        },
        <String, Object?>{
          'time': <String, Object?>{'num': 2, 'den': 1},
          'value': 1.0,
          'easing': 'Hold',
        },
      ],
      'sample_times': <Map<String, Object?>>[
        <String, Object?>{'num': 0, 'den': 1},
        <String, Object?>{'num': 1, 'den': 2},
      ],
    });
    expect(curve['ok'], isTrue);
    expect(curve['keyframe_count'], 2);

    final Map<String, Object?> audio = bridge.masterAudioPreview(<String, Object?>{
      'target': 'YouTubeTikTokReels',
      'sample_rate': 48000,
      'channels': 2,
    });
    expect(audio['ok'], isTrue);
    expect(audio['target_lufs'], -14.0);

    final Map<String, Object?> reframe = bridge.autoReframePreview(<String, Object?>{
      'config': <String, Object?>{
        'frame_width': 1920,
        'frame_height': 1080,
        'min_cutoff_hz': 0.8,
        'beta': 0.005,
        'd_cutoff_hz': 1.0,
        'deadzone_px': 14.0,
        'shot_snap_ratio': 0.35,
        'min_confidence': 0.25,
      },
      'dt_seconds': 0.0333333,
      'frames': <Map<String, Object?>>[
        <String, Object?>{
          'detection': <String, Object?>{
            'x': 200.0,
            'y': 200.0,
            'width': 200.0,
            'height': 300.0,
            'confidence': 0.95,
          },
        },
      ],
    });
    expect(reframe['ok'], isTrue);
    expect(reframe['crop_width'], 608);
    expect(reframe['crop_height'], 1080);
  });

  test('Surface lifecycle register, resize, present RGBA, and release', () {
    final SurfaceLifecycleStatus reg = bridge.registerSurface(
      flutterTextureId: 42,
      width: 32,
      height: 18,
      pixelFormat: SurfacePixelFormat.rgba8UnormSrgb,
    );
    expect(reg.ok, isTrue, reason: reg.error);
    expect(reg.surfaceId, greaterThan(0));
    expect(reg.state, 'Active');

    final SurfaceLifecycleStatus resized = bridge.resizeSurface(
      surfaceId: reg.surfaceId,
      width: 64,
      height: 36,
    );
    expect(resized.ok, isTrue);
    expect(resized.width, 64);
    expect(resized.height, 36);

    final RenderedRgbaFrame frame = bridge.renderFrameRgba(
      width: 64,
      height: 36,
      timestampMs: 120,
    );
    expect(frame.ok, isTrue);

    final SurfaceLifecycleStatus presented = bridge.presentSurfaceRgba(
      surfaceId: reg.surfaceId,
      rgbaBytes: frame.bytes,
      timestampMs: 120,
    );
    expect(presented.ok, isTrue);
    expect(presented.framesPresented, 1);

    final SurfaceLifecycleStatus released = bridge.releaseSurface(reg.surfaceId);
    expect(released.ok, isTrue);
    expect(released.state, 'Destroyed');
  });

  test('CapStudioEngineService ChangeNotifier facade orchestrates live FFI calls', () async {
    final CapStudioEngineService service = CapStudioEngineService();
    addTearDown(service.dispose);

    int notifications = 0;
    service.addListener(() => notifications++);

    expect(service.isNativeLoaded, isFalse);
    expect(service.initialize(libraryPath: libPath), isTrue);
    expect(service.isNativeLoaded, isTrue);
    expect(service.engineInfo.boundSymbolCount, 76);
    expect(service.engineInfo.providerCount, greaterThanOrEqualTo(2));

    final CapStudioEngineSession project = service.createProject(
      initialVideoTrackId: 'v1',
    );
    expect(project.snapshot()['track_count'], 1);

    final RenderedRgbaFrame frame = await service.renderPreviewFrameRgba(
      width: 32,
      height: 18,
      timestampMs: 250,
    );
    expect(frame.ok, isTrue);

    final List<GpuTransitionDescriptor> transitions = service.listGpuTransitions();
    expect(transitions.length, 4);

    final CubeLutValidationResult lut = service.applyLutPreview(_validCubeLut2x2x2);
    expect(lut.ok, isTrue);
    expect(service.activeLutTitle, 'Cinema Warm');

    final SurfaceLifecycleStatus surf = service.registerSurface(
      flutterTextureId: 77,
      width: 32,
      height: 18,
    );
    expect(surf.ok, isTrue);
    expect(service.activeSurfaceId, surf.surfaceId);
    expect(service.releaseSurface(surf.surfaceId).ok, isTrue);
    expect(service.activeSurfaceId, isNull);
    expect(notifications, greaterThanOrEqualTo(4));

    // M19.5 Pro Engines (4 new symbols).
    final FilmEmulationPreviewResult film = service.previewFilmEmulation(
      const <String, Object?>{'width': 8, 'height': 8, 'use_test_pattern': true},
    );
    expect(film.ok, isTrue, reason: film.error);
    expect(film.wgslValidated, isTrue);
    expect(film.outputRgbaLen, 8 * 8 * 4);

    final AssistOverlayResult assist = service.renderAssistOverlay(
      const <String, Object?>{'width': 8, 'height': 8, 'use_test_pattern': true, 'mode': 'false_color'},
    );
    expect(assist.ok, isTrue, reason: assist.error);
    expect(assist.mode, 'false_color');
    expect(assist.outputRgbaLen, 8 * 8 * 4);

    final List<double> pcm = List<double>.generate(256, (int i) => 0.3 * math.sin(2.0 * math.pi * 440.0 * i / 48000.0));
    final MultibandDynamicsResult mb = service.processMultibandDynamics(<String, Object?>{'samples': pcm});
    expect(mb.ok, isTrue, reason: mb.error);
    expect(mb.frames, 256);
    expect(mb.processedSampleCount, 256);

    final SmartCachePlanResult cache = service.planSmartRenderCache(const <String, Object?>{
      'existing': <Map<String, Object?>>[],
      'desired': <Map<String, Object?>>[
        <String, Object?>{'segment_id': 's1', 'start_frame': 0, 'end_frame': 30, 'content_fingerprint': 'h1', 'estimated_bytes': 100, 'priority': 1},
      ],
      'max_budget_bytes': 1024,
    });
    expect(cache.ok, isTrue, reason: cache.error);
    expect(cache.dirtySegments, <String>['s1']);
  });
}
