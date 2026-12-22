// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:io';
import 'dart:math' as math;

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/ffi/capstudio_ffi_bindings.dart';
import 'package:capstudio_app/core/ffi/capstudio_native_bridge.dart';
import 'package:flutter_test/flutter_test.dart';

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
    if (File(path).existsSync()) {
      return path;
    }
  }
  throw StateError('Unable to locate $libName in $candidates');
}

void main() {
  late CapStudioNativeBridge bridge;
  late CapStudioEngineService service;

  setUpAll(() {
    bridge = CapStudioNativeBridge.open(libraryPath: _resolveBridgeLib());
    service = CapStudioEngineService(bridge);
  });

  tearDownAll(() {
    service.dispose();
  });

  test('Exposes 71/71 C-ABI symbol parity including all 8 M18.5 exports', () {
    expect(CapStudioFfiBindings.totalSymbolCount, 71);
    expect(bridge.boundSymbolCount, 71);
    expect(service.engineInfo.boundSymbolCount, 71);
    expect(service.engineInfo.totalExportedSymbols, 71);
    expect(CapStudioNativeBridge.boundSymbolNames.toSet().length, 71);
    expect(
      CapStudioNativeBridge.boundSymbolNames,
      containsAll(<String>[
        'capstudio_time_remap_plan_json',
        'capstudio_hsl_power_window_json',
        'capstudio_audio_eq_deesser_json',
        'capstudio_motion_track_2d_json',
        'capstudio_vfx_stabilize_track_json',
        'capstudio_c2pa_sign_verify_json',
        'capstudio_interchange_conform_json',
        'capstudio_wasm_execute_dry_run_json',
      ]),
    );
  });

  test('All 8 M18.5 Dart bridge + service models execute live roundtrips', () {
    // 1. Time remap plan
    final TimeRemapPlanResult tr = service.timeRemapPlan(<String, Object?>{
      'curve': <String, Object?>{
        'points': <Map<String, Object?>>[
          <String, Object?>{
            'output_time': <String, int>{'num': 0, 'den': 1},
            'speed_multiplier': 1.0,
            'easing': 'Linear',
          },
          <String, Object?>{
            'output_time': <String, int>{'num': 2, 'den': 1},
            'speed_multiplier': 2.0,
            'easing': 'Linear',
          },
        ],
        'mode': 'FrameBlend',
        'preserve_audio_pitch': true,
        'allow_reverse': false,
      },
      'fps': 30.0,
      'source_duration_s': 5.0,
      'sample_count': 5,
    });
    expect(tr.ok, isTrue);
    expect(tr.mode, 'FrameBlend');
    expect(tr.sampleCount, 5);
    expect(tr.audioSegmentCount, 1);

    // 2. HSL qualifier & power window
    final HslPowerWindowResult hsl = service.hslPowerWindow(<String, Object?>{
      'width': 8,
      'height': 8,
      'use_test_pattern': true,
    });
    expect(hsl.ok, isTrue);
    expect(hsl.wgslValidated, isTrue);
    expect(hsl.outputRgbaLen, 8 * 8 * 4);

    // 3. 5-band parametric EQ & de-esser
    final List<double> pcm = List<double>.generate(
      512,
      (int i) => 0.25 * math.sin(2.0 * math.pi * 300.0 * i / 16000.0),
    );
    final AudioEqDeEsserResult eq = service.audioEqDeEsser(<String, Object?>{
      'samples': pcm,
      'eq': <String, Object?>{
        'sample_rate_hz': 16000,
        'bands': <Map<String, Object?>>[
          <String, Object?>{'enabled': true, 'kind': 'high_pass', 'freq_hz': 80.0, 'q': 0.707, 'gain_db': 0.0},
          <String, Object?>{'enabled': true, 'kind': 'peaking', 'freq_hz': 250.0, 'q': 1.2, 'gain_db': -2.0},
          <String, Object?>{'enabled': true, 'kind': 'peaking', 'freq_hz': 3000.0, 'q': 1.0, 'gain_db': 2.0},
          <String, Object?>{'enabled': true, 'kind': 'high_shelf', 'freq_hz': 5000.0, 'q': 0.707, 'gain_db': 1.0},
          <String, Object?>{'enabled': true, 'kind': 'low_pass', 'freq_hz': 7000.0, 'q': 0.707, 'gain_db': 0.0},
        ],
      },
      'deesser': <String, Object?>{
        'enabled': true,
        'center_hz': 6000.0,
        'bandwidth_q': 2.5,
        'threshold_db': -24.0,
        'max_reduction_db': 12.0,
        'attack_ms': 1.5,
        'release_ms': 60.0,
      },
    });
    expect(eq.ok, isTrue);
    expect(eq.processedSampleCount, 512);

    // 4. 2D motion tracker
    final List<int> luma = List<int>.generate(256, (int i) => (i * 37) % 255);
    final MotionTrack2dResult mt = service.motionTrack2d(<String, Object?>{
      'width': 16,
      'height': 16,
      'frames_luma': <List<int>>[luma, luma],
      'anchor_a': <String, double>{'x': 8.0, 'y': 8.0},
      'config': <String, Object?>{
        'patch_radius_px': 2,
        'search_radius_px': 4,
        'min_confidence': 0.5,
        'smoothing_alpha': 1.0,
      },
    });
    expect(mt.ok, isTrue);
    expect(mt.mode, 'single_point');
    expect(mt.frameCount, 2);

    // 5. VFX L1 video stabilizer
    final VfxStabilizeResult stab = service.vfxStabilizeTrack(<String, Object?>{
      'samples': <Map<String, Object?>>[
        <String, Object?>{'frame_index': 0, 'dx_px': 0.0, 'dy_px': 0.0, 'd_theta_rad': 0.0},
        <String, Object?>{'frame_index': 1, 'dx_px': 4.0, 'dy_px': -2.0, 'd_theta_rad': 0.0},
        <String, Object?>{'frame_index': 2, 'dx_px': -3.0, 'dy_px': 2.0, 'd_theta_rad': 0.0},
      ],
    });
    expect(stab.ok, isTrue);
    expect(stab.correctionCount, 3);
    expect(stab.recommendedZoomScale, greaterThanOrEqualTo(1.0));

    // 6. C2PA Ed25519 sign & verify
    final C2paSignVerifyResult c2pa = service.c2paSignVerify(<String, Object?>{
      'use_sample_mp4': true,
      'ai_training_opt_out': true,
    });
    expect(c2pa.ok, isTrue);
    expect(c2pa.valid, isTrue);
    expect(c2pa.signatureAlg, 'Ed25519');
    expect(c2pa.hashedBoxCount, 3);

    // 7. OTIO 0.18 conform export + roundtrip
    final InterchangeConformResult conform =
        service.interchangeConform(<String, Object?>{
      'format': 'otio',
      'roundtrip_verify': true,
      'clip': <String, Object?>{
        'name': 'A1',
        'duration_frames': 60,
        'fps': 30.0,
        'effects': <Map<String, Object?>>[
          <String, Object?>{
            'LinearTimeWarp': <String, double>{'time_scalar': 2.0},
          },
        ],
        'audio_role': <String, Object?>{
          'Dialogue': <String, int>{'lane': -1},
        },
        'nested_children': <Object?>[],
      },
    });
    expect(conform.ok, isTrue);
    expect(conform.lossless, isTrue);
    expect(conform.roundtripClipName, 'A1');

    // 8. WASM sandboxed dry-run execution
    const List<int> minimalWasm = <int>[
      0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,
      0x01, 0x05, 0x01, 0x60, 0x00, 0x01, 0x7f,
      0x03, 0x02, 0x01, 0x00,
      0x07, 0x07, 0x01, 0x03, 0x72, 0x75, 0x6e, 0x00, 0x00,
      0x0a, 0x06, 0x01, 0x04, 0x00, 0x41, 0x2a, 0x0b,
    ];
    final WasmDryRunResult wasm = service.wasmExecuteDryRun(<String, Object?>{
      'manifest': <String, Object?>{
        'id': 'com.capstudio.test',
        'name': 'Test Plugin',
        'version': '1.0.0',
        'wasm_sha256': '00',
        'entry_export': 'run',
      },
      'wasm_bytes': minimalWasm,
      'auto_fill_sha256': true,
    });
    expect(wasm.ok, isTrue);
    expect(wasm.returnValue, 42);
    expect(wasm.fuelConsumed, greaterThan(0));
  });
}
