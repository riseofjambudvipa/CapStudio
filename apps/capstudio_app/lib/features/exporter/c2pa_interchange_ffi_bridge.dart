// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:math' as math;

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/ffi/capstudio_ffi_m18_models.dart';
import 'c2pa_interchange_model.dart';

/// Live Rust FFI telemetry snapshot for C2PA 2.5 Ed25519 signing/verification
/// and OTIO 0.18 / FCPXML 1.12 conform roundtrip validation.
class C2paInterchangeFfiSnapshot {
  const C2paInterchangeFfiSnapshot({
    required this.usedNativeFfi,
    required this.c2paOk,
    required this.c2paValid,
    required this.signatureAlg,
    required this.hashedBoxCount,
    required this.signedBmffBytes,
    required this.conformOk,
    required this.conformLossless,
    required this.conformFormat,
    required this.conformOutputBytes,
    required this.conformOutput,
    this.roundtripClipName,
    required this.statusLine,
    this.error,
  });

  final bool usedNativeFfi;
  final bool c2paOk;
  final bool c2paValid;
  final String signatureAlg;
  final int hashedBoxCount;
  final int signedBmffBytes;
  final bool conformOk;
  final bool conformLossless;
  final String conformFormat;
  final int conformOutputBytes;
  final String conformOutput;
  final String? roundtripClipName;
  final String statusLine;
  final String? error;
}

/// Invokes live Rust `capstudio_c2pa_sign_verify_json` and
/// `capstudio_interchange_conform_json`, failing closed gracefully when
/// [engineService] is null or the native library is not loaded.
C2paInterchangeFfiSnapshot probeC2paAndInterchangeFfi({
  required CapStudioEngineService? engineService,
  required C2paInterchangeConfig config,
  bool tamperLastByte = false,
}) {
  final String formatKey =
      config.interchangeFormat == NleInterchangeFormat.otio ? 'otio' : 'fcpxml';
  if (engineService == null || !engineService.isNativeLoaded) {
    return C2paInterchangeFfiSnapshot(
      usedNativeFfi: false,
      c2paOk: false,
      c2paValid: false,
      signatureAlg: 'Ed25519',
      hashedBoxCount: 0,
      signedBmffBytes: 0,
      conformOk: false,
      conformLossless: false,
      conformFormat: formatKey,
      conformOutputBytes: 0,
      conformOutput: '',
      statusLine: 'Offline · Dart preview active (${formatKey.toUpperCase()})',
    );
  }

  try {
    final C2paValidationResult localVal = C2paInterchangeGenerator.validate(config);
    if (!localVal.isValid) {
      return C2paInterchangeFfiSnapshot(
        usedNativeFfi: true,
        c2paOk: false,
        c2paValid: false,
        signatureAlg: '',
        hashedBoxCount: 0,
        signedBmffBytes: 0,
        conformOk: false,
        conformLossless: false,
        conformFormat: formatKey,
        conformOutputBytes: 0,
        conformOutput: '',
        statusLine: 'Blocked: ${localVal.summary}',
        error: localVal.summary,
      );
    }

    bool c2paOk = true;
    bool c2paValid = false;
    String sigAlg = 'Unsigned';
    int boxCount = 0;
    int signedBytes = 0;
    String? c2paErr;

    if (config.c2paEnabled) {
      final String creator = config.creatorName.trim();
      final C2paSignVerifyResult c2paRes = engineService.c2paSignVerify(
        <String, Object?>{
          'use_sample_mp4': true,
          'claim_generator': 'CapStudio 0.1.0 ($creator)',
          'spec_version': '2.5',
          'ai_training_opt_out': config.containsSyntheticMedia,
          'tamper_last_byte': tamperLastByte,
        },
      );
      c2paOk = c2paRes.ok;
      c2paValid = c2paRes.valid;
      sigAlg = c2paRes.signatureAlg;
      boxCount = c2paRes.hashedBoxCount;
      signedBytes = c2paRes.signedBmffBytes;
      c2paErr = c2paRes.error;
    }

    final String clipName = config.projectTitle.trim().isEmpty
        ? 'CapStudio_Timeline'
        : config.projectTitle.trim();
    final double fps = config.timebase.rate;
    final int durationFrames = math.max(1, (config.durationSeconds * fps).round());

    final InterchangeConformResult conformRes = engineService.interchangeConform(
      <String, Object?>{
        'format': formatKey,
        'fcpxml_version': '1.12',
        'roundtrip_verify': true,
        'clip': <String, Object?>{
          'name': clipName,
          'duration_frames': durationFrames,
          'fps': fps,
          'effects': <Map<String, Object?>>[
            <String, Object?>{
              'LinearTimeWarp': <String, double>{'time_scalar': 1.0},
            },
          ],
          'audio_role': <String, Object?>{
            'Dialogue': <String, int>{'lane': -1},
          },
          'nested_children': <Object?>[],
        },
      },
    );

    final String c2paPart = !config.c2paEnabled
        ? 'C2PA Off'
        : (c2paOk && c2paValid
            ? '$sigAlg OK ($boxCount boxes)'
            : 'C2PA Tampered/Invalid');
    final String conformPart = conformRes.ok
        ? '${formatKey.toUpperCase()} ${conformRes.lossless ? 'Lossless' : 'Warn'} (${conformRes.outputBytes} B)'
        : 'Conform Error';

    return C2paInterchangeFfiSnapshot(
      usedNativeFfi: true,
      c2paOk: c2paOk,
      c2paValid: c2paValid,
      signatureAlg: sigAlg,
      hashedBoxCount: boxCount,
      signedBmffBytes: signedBytes,
      conformOk: conformRes.ok,
      conformLossless: conformRes.lossless,
      conformFormat: conformRes.format.isEmpty ? formatKey : conformRes.format,
      conformOutputBytes: conformRes.outputBytes,
      conformOutput: conformRes.output,
      roundtripClipName: conformRes.roundtripClipName,
      statusLine: '● Rust FFI · $c2paPart · $conformPart',
      error: c2paErr ?? conformRes.error,
    );
  } catch (err) {
    return C2paInterchangeFfiSnapshot(
      usedNativeFfi: true,
      c2paOk: false,
      c2paValid: false,
      signatureAlg: '',
      hashedBoxCount: 0,
      signedBmffBytes: 0,
      conformOk: false,
      conformLossless: false,
      conformFormat: formatKey,
      conformOutputBytes: 0,
      conformOutput: '',
      statusLine: 'Error: $err',
      error: err.toString(),
    );
  }
}
