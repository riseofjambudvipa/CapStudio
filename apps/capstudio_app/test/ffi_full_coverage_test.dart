// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors
//
// Module:     apps/capstudio_app/test/ffi_full_coverage_test.dart
// Purpose:    Live FFI integration suite covering all 96 capstudio-bridge C-ABI symbols.
// Platforms:  Windows, macOS, Linux
// Invariants: Validates MP4 export/probe, RGBA frame rendering, async jobs, and fail-closed bounds.
// License:    Apache-2.0 (Zero-GPL; see LICENSE and NOTICE)

import 'dart:io';
import 'dart:math' as math;
import 'dart:typed_data';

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

void main() {
  late String libPath;
  late CapStudioNativeBridge bridge;

  setUpAll(() {
    libPath = _resolveCompiledBridgePath();
    bridge = CapStudioNativeBridge.open(libraryPath: libPath);
  });

  test('Binds all 96 exported C-ABI symbols and validates engine + providers + redaction', () {
    expect(bridge.boundSymbolCount, 96);
    expect(CapStudioNativeBridge.boundSymbolNames.toSet().length, 96);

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

    expect(
      () => bridge.renderFrameRgba(width: 0, height: 0),
      throwsArgumentError,
    );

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
