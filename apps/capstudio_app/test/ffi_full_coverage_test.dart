// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:io';
import 'dart:math' as math;
import 'dart:typed_data';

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

/// Writes a valid 16-bit mono PCM WAV file containing a 440 Hz sine tone.
File _writeTestSineWav(Directory dir, String name) {
  const int sampleRate = 16000;
  const int numSamples = 4000;
  const int channels = 1;
  const int bitsPerSample = 16;
  const int byteRate = sampleRate * channels * (bitsPerSample ~/ 8);
  const int blockAlign = channels * (bitsPerSample ~/ 8);
  const int dataSize = numSamples * blockAlign;
  final ByteData header = ByteData(44 + dataSize);

  void writeAscii(int offset, String text) {
    for (int i = 0; i < text.length; i++) {
      header.setUint8(offset + i, text.codeUnitAt(i));
    }
  }

  writeAscii(0, 'RIFF');
  header.setUint32(4, 36 + dataSize, Endian.little);
  writeAscii(8, 'WAVE');
  writeAscii(12, 'fmt ');
  header.setUint32(16, 16, Endian.little);
  header.setUint16(20, 1, Endian.little); // PCM
  header.setUint16(22, channels, Endian.little);
  header.setUint32(24, sampleRate, Endian.little);
  header.setUint32(28, byteRate, Endian.little);
  header.setUint16(32, blockAlign, Endian.little);
  header.setUint16(34, bitsPerSample, Endian.little);
  writeAscii(36, 'data');
  header.setUint32(40, dataSize, Endian.little);

  for (int i = 0; i < numSamples; i++) {
    final double t = i / sampleRate;
    final int sample = (math.sin(2.0 * math.pi * 440.0 * t) * 24000.0).round();
    header.setInt16(44 + i * 2, sample.clamp(-32768, 32767), Endian.little);
  }

  final File wavFile = File('${dir.path}/$name');
  wavFile.writeAsBytesSync(header.buffer.asUint8List());
  return wavFile;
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

  test('Binds all 71 exported C-ABI symbols and validates engine + providers + redaction', () {
    expect(bridge.boundSymbolCount, 71);
    expect(CapStudioNativeBridge.boundSymbolNames.toSet().length, 71);

    final CapStudioEngineSession session = bridge.createSession();
    expect(session.isDisposed, isFalse);
    final Map<String, Object?> snap = session.snapshot();
    expect(snap['ok'], isTrue);
    expect(snap['rev'], 0);
    session.dispose();
    expect(session.isDisposed, isTrue);
    session.dispose(); // idempotent double-free guard

    final Map<String, Object?> providers = bridge.listProviders();
    expect(providers['ok'], isTrue);
    final List<Object?> list = providers['providers']! as List<Object?>;
    expect(list.length, greaterThanOrEqualTo(2));

    final String scrubbed = bridge.redactText(
      'Token Bearer sk_secret_12345 for dev@capstudio.app',
    );
    expect(scrubbed, isNot(contains('sk_secret_12345')));
    expect(scrubbed, isNot(contains('dev@capstudio.app')));
  });

  test('Sample MP4 export + probe roundtrip via real Rust muxer and shiguredo_mp4', () {
    final Directory tmpDir = Directory.systemTemp.createTempSync('capstudio_mp4_');
    addTearDown(() => tmpDir.deleteSync(recursive: true));
    final String outPath = '${tmpDir.path}/sample_roundtrip.mp4';

    final SampleMp4ExportResult exported = bridge.exportSampleMp4(
      outPath,
      params: const <String, Object?>{
        'width': 160,
        'height': 90,
        'fps': 30,
        'frame_count': 4,
        'include_audio': true,
        'verify_parity': true,
      },
    );
    expect(exported.ok, isTrue, reason: exported.error);
    expect(exported.width, 160);
    expect(exported.height, 90);
    expect(exported.frameCount, 4);
    expect(exported.codec, 'av01');
    expect(exported.audioCodec, 'Opus');
    expect(exported.fileSizeBytes, greaterThan(0));
    expect(exported.parityVerified, isTrue);
    expect(File(outPath).existsSync(), isTrue);

    final MediaProbeResult probed = bridge.probeMp4(outPath);
    expect(probed.ok, isTrue, reason: probed.error);
    expect(probed.fileSizeBytes, exported.fileSizeBytes);
    expect(probed.frameCount, 4);
    expect(probed.hasFtyp, isTrue);
    expect(probed.hasMoov, isTrue);
    expect(probed.hasMdat, isTrue);
    expect(probed.boxes, isNotEmpty);
    expect(probed.tracks, isNotEmpty);
  });

  test('RGBA preview frame render + waveform peaks extraction', () {
    final RenderedRgbaFrame frame = bridge.renderFrameRgba(
      width: 64,
      height: 36,
      timestampMs: 500,
    );
    expect(frame.ok, isTrue);
    expect(frame.bytesWritten, 64 * 36 * 4);
    expect(frame.bytes.length, 64 * 36 * 4);
    expect(frame.bytes.any((int b) => b != 0), isTrue);

    final Directory tmpDir = Directory.systemTemp.createTempSync('capstudio_wav_');
    addTearDown(() => tmpDir.deleteSync(recursive: true));
    final File wavFile = _writeTestSineWav(tmpDir, 'tone_440hz.wav');

    final WaveformPeaksResult waveform = bridge.extractWaveformPeaks(
      wavFile.path,
      bucketCount: 16,
    );
    expect(waveform.ok, isTrue, reason: waveform.error);
    expect(waveform.sampleRate, 16000);
    expect(waveform.channels, 1);
    expect(waveform.bucketCount, 16);
    expect(waveform.peaks.length, 16);
    expect(waveform.levels.length, greaterThanOrEqualTo(2));
    expect(waveform.peaks.first.rms, greaterThan(0.1));
  });

  test('Async export job start, poll to completion, and cancel lifecycle', () async {
    final Directory tmpDir = Directory.systemTemp.createTempSync('capstudio_job_');
    addTearDown(() => tmpDir.deleteSync(recursive: true));

    final String completePath = '${tmpDir.path}/async_complete.mp4';
    final ExportJobStatus started = bridge.startExportJob(<String, Object?>{
      'output_path': completePath,
      'width': 128,
      'height': 72,
      'fps': 30,
      'frame_count': 3,
      'include_audio': true,
      'verify_parity': false,
    });
    expect(started.ok, isTrue, reason: started.error);
    expect(started.jobId, greaterThan(0));

    ExportJobStatus latest = bridge.pollExportJob(started.jobId);
    for (int i = 0; i < 60 && !latest.state.isTerminal; i++) {
      await Future<void>.delayed(const Duration(milliseconds: 25));
      latest = bridge.pollExportJob(started.jobId);
    }
    expect(latest.ok, isTrue);
    expect(latest.state, ExportJobState.completed);
    expect(latest.progressPct, 100);
    expect(latest.fileSizeBytes, greaterThan(0));
    expect(File(completePath).existsSync(), isTrue);

    final String cancelPath = '${tmpDir.path}/async_cancel.mp4';
    final ExportJobStatus cancelJob = bridge.startExportJob(<String, Object?>{
      'output_path': cancelPath,
      'width': 320,
      'height': 180,
      'fps': 30,
      'frame_count': 60,
      'include_audio': false,
      'verify_parity': true,
    });
    expect(cancelJob.ok, isTrue);

    final ExportJobStatus cancelled = bridge.cancelExportJob(cancelJob.jobId);
    expect(cancelled.ok, isTrue);
    expect(cancelled.jobId, cancelJob.jobId);
    expect(
      cancelled.cancelRequested || cancelled.state.isTerminal,
      isTrue,
    );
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
    expect(service.engineInfo.boundSymbolCount, 71);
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

  test('Negative and error-handling cases fail closed without crashing or leaking', () {
    final MediaProbeResult missingMp4 = bridge.probeMp4(
      '/tmp/capstudio_definitely_missing_99999.mp4',
    );
    expect(missingMp4.ok, isFalse);
    expect(missingMp4.error, isNotNull);

    final MediaProbeResult traversalMp4 = bridge.probeMp4('/tmp/../escape.mp4');
    expect(traversalMp4.ok, isFalse);
    expect(traversalMp4.error, contains('traversal'));

    final WaveformPeaksResult missingAudio = bridge.extractWaveformPeaks(
      '/tmp/capstudio_missing_audio_99999.wav',
    );
    expect(missingAudio.ok, isFalse);
    expect(missingAudio.error, isNotNull);

    final RenderedRgbaFrame badDims = bridge.renderFrameRgba(
      width: 0,
      height: 0,
    );
    expect(badDims.ok, isFalse);
    expect(badDims.errorCode, -2);

    final SurfaceLifecycleStatus badResize = bridge.resizeSurface(
      surfaceId: 999999999,
      width: 64,
      height: 64,
    );
    expect(badResize.ok, isFalse);
    expect(badResize.error, isNotNull);

    final SurfaceLifecycleStatus badRelease = bridge.releaseSurface(999999999);
    expect(badRelease.ok, isFalse);

    final ExportJobStatus unknownJob = bridge.pollExportJob(999999999);
    expect(unknownJob.ok, isFalse);

    final CubeLutValidationResult badLut = bridge.validateCubeLut('NOT A VALID LUT');
    expect(badLut.ok, isFalse);
    expect(badLut.error, isNotNull);
  });
}
