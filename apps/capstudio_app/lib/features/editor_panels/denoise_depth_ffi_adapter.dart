// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import '../../core/ffi/capstudio_engine_service.dart';

/// Supported M14.3 offline ONNX task domains with mobile weight caps.
enum DenoiseMattingTask {
  speechDenoise('speech_denoise', 'Speech Denoise', 50.0),
  portraitMatting('portrait_matting', 'Portrait Matting', 80.0);

  const DenoiseMattingTask(this.wireValue, this.label, this.maxMobileMib);
  final String wireValue;
  final String label;
  final double maxMobileMib;
}

/// Verified permissive ONNX preset matching Rust `DenoiseMattingRegistry`.
class DenoiseMattingPreset {
  const DenoiseMattingPreset({
    required this.modelId,
    required this.displayName,
    required this.task,
    required this.licenseSpdx,
    required this.weightMib,
    required this.estimatedRamMb,
    this.sampleRateHz,
    this.isExport = false,
    this.isObjectCutout = false,
  });

  final String modelId;
  final String displayName;
  final DenoiseMattingTask task;
  final String licenseSpdx;
  final double weightMib;
  final int estimatedRamMb;
  final int? sampleRateHz;
  final bool isExport;
  final bool isObjectCutout;
}

/// Verified Zero-GPL / Apache-2.0 / MIT default presets (`<=50 MiB` / `<=80 MiB`).
const List<DenoiseMattingPreset> kPermissiveDenoiseMattingPresets = <DenoiseMattingPreset>[
  DenoiseMattingPreset(modelId: 'deepfilternet3-48k-onnx', displayName: 'DeepFilterNet3', task: DenoiseMattingTask.speechDenoise, licenseSpdx: 'MIT', weightMib: 8.5, estimatedRamMb: 36, sampleRateHz: 48000),
  DenoiseMattingPreset(modelId: 'gtcrn-16k-int8-onnx', displayName: 'GTCRN Int8', task: DenoiseMattingTask.speechDenoise, licenseSpdx: 'MIT', weightMib: 0.6, estimatedRamMb: 12, sampleRateHz: 16000),
  DenoiseMattingPreset(modelId: 'mediapipe-selfie-seg-onnx', displayName: 'MediaPipe Selfie', task: DenoiseMattingTask.portraitMatting, licenseSpdx: 'Apache-2.0', weightMib: 0.5, estimatedRamMb: 18),
  DenoiseMattingPreset(modelId: 'modnet-portrait-fp16-onnx', displayName: 'MODNet', task: DenoiseMattingTask.portraitMatting, licenseSpdx: 'Apache-2.0', weightMib: 13.0, estimatedRamMb: 64, isExport: true),
  DenoiseMattingPreset(modelId: 'u2netp-cutout-onnx', displayName: 'U2-Netp', task: DenoiseMattingTask.portraitMatting, licenseSpdx: 'Apache-2.0', weightMib: 4.6, estimatedRamMb: 32, isObjectCutout: true),
];

/// Zero-GPL / CC-BY-NC fail-closed model firewall mirroring Rust `capstudio-ai-offline`.
class DenoiseMattingFirewall {
  const DenoiseMattingFirewall._();

  static const List<String> bannedModelPatterns = <String>[
    'bria-rmbg-2.0', 'rmbg-2.0', 'rmbg-3.0', 'robustvideomatting', 'rvm', 'rembg-default',
  ];

  static const Set<String> allowedSpdxLicenses = <String>{
    'MIT', 'Apache-2.0', 'BSD-3-Clause', 'BSD-2-Clause', 'ISC', 'CC0-1.0', 'Unlicense',
  };

  /// Returns `null` when compliant or a fail-closed rejection message otherwise.
  static String? validateCandidate({
    required String modelId,
    required String taskWireValue,
    required String licenseSpdx,
    required double weightMib,
  }) {
    final String trimmed = modelId.trim();
    if (trimmed.isEmpty) return 'model_id cannot be empty';
    final String lowered = trimmed.toLowerCase();
    for (final String banned in bannedModelPatterns) {
      if (lowered.contains(banned)) {
        return 'Zero-GPL/CC-BY-NC firewall blocked banned model `$trimmed` ($banned)';
      }
    }
    if (!allowedSpdxLicenses.contains(licenseSpdx.trim())) {
      return 'Zero-GPL/CC-BY-NC firewall blocked disallowed SPDX license `$licenseSpdx`';
    }
    final double cap = taskWireValue == DenoiseMattingTask.speechDenoise.wireValue
        ? DenoiseMattingTask.speechDenoise.maxMobileMib
        : DenoiseMattingTask.portraitMatting.maxMobileMib;
    if (!weightMib.isFinite || weightMib <= 0 || weightMib > cap) {
      return 'Model `$trimmed` weight ${weightMib.toStringAsFixed(1)} MiB exceeds ${cap.toInt()} MiB cap';
    }
    return null;
  }
}

/// Structured result from `capstudio_denoise_matting_probe_json`.
class DenoiseMattingProbeResult {
  const DenoiseMattingProbeResult({
    required this.ok,
    required this.usedNativeFfi,
    required this.registeredModelCount,
    required this.emaAlpha,
    required this.statusMessage,
    this.recommendedDenoiser,
    this.recommendedMatting,
    this.emaPixelCount = 0,
    this.emaMean = 0.0,
    this.smoothedMatte = const <int>[],
    this.allowedSpdxLicenses = const <String>[],
    this.error,
  });

  final bool ok;
  final bool usedNativeFfi;
  final int registeredModelCount;
  final double emaAlpha;
  final String statusMessage;
  final String? recommendedDenoiser;
  final String? recommendedMatting;
  final int emaPixelCount;
  final double emaMean;
  final List<int> smoothedMatte;
  final List<String> allowedSpdxLicenses;
  final String? error;
}

/// Structured result from `capstudio_depth_behind_subject_probe_json`.
class DepthBehindSubjectProbeResult {
  const DepthBehindSubjectProbeResult({
    required this.ok,
    required this.usedNativeFfi,
    required this.wgslValidated,
    required this.width,
    required this.height,
    required this.pixelCount,
    required this.foregroundPixelCount,
    required this.backgroundPixelCount,
    required this.opaqueAlphaVerified,
    required this.statusMessage,
    this.wgslEntryPoint,
    this.wgslBytes = 0,
    this.outputSha256Hex,
    this.outputRgba = const <int>[],
    this.error,
  });

  final bool ok;
  final bool usedNativeFfi;
  final bool wgslValidated;
  final int width;
  final int height;
  final int pixelCount;
  final int foregroundPixelCount;
  final int backgroundPixelCount;
  final bool opaqueAlphaVerified;
  final String statusMessage;
  final String? wgslEntryPoint;
  final int wgslBytes;
  final String? outputSha256Hex;
  final List<int> outputRgba;
  final String? error;
}

/// Live Rust C-ABI adapter for M14.3 speech denoiser, portrait matting,
/// and 3-layer depth-behind-subject WGSL compositor probes.
class DenoiseDepthFfiAdapter {
  const DenoiseDepthFfiAdapter({this.engineService});

  final CapStudioEngineService? engineService;

  bool get isNativeAvailable => engineService != null && engineService!.isNativeLoaded;

  /// Probes speech denoiser & portrait matting registry, Zero-GPL/CC-BY-NC firewall,
  /// and bounded temporal EMA matte smoothing.
  DenoiseMattingProbeResult probeDenoiseMatting({
    DenoiseMattingPreset? preset,
    double emaAlpha = 0.35,
    List<int> prevMatte = const <int>[0, 64, 192, 255],
    List<int> currMatte = const <int>[32, 128, 224, 255],
    Map<String, Object?>? customModel,
  }) {
    final DenoiseMattingPreset active = preset ?? kPermissiveDenoiseMattingPresets.first;
    final double alpha = emaAlpha.clamp(0.0, 1.0);

    if (!isNativeAvailable) {
      if (customModel != null) {
        final String? fwErr = DenoiseMattingFirewall.validateCandidate(
          modelId: (customModel['model_id'] ?? '').toString(),
          taskWireValue: (customModel['task'] ?? 'portrait_matting').toString(),
          licenseSpdx: (customModel['license_spdx'] ?? '').toString(),
          weightMib: ((customModel['weight_mib'] as num?) ?? 0).toDouble(),
        );
        if (fwErr != null) {
          return DenoiseMattingProbeResult(
            ok: false, usedNativeFfi: false, registeredModelCount: 0, emaAlpha: alpha,
            error: fwErr, statusMessage: 'Offline firewall rejected: $fwErr',
          );
        }
      }
      return DenoiseMattingProbeResult(
        ok: false, usedNativeFfi: false, registeredModelCount: 0, emaAlpha: alpha,
        error: 'Native Rust FFI bridge unavailable (offline fail-closed).',
        statusMessage: 'Offline fail-closed: Rust FFI unavailable for ${active.displayName}.',
      );
    }

    final Map<String, Object?> req = <String, Object?>{
      'include_default_models': customModel == null,
      if (customModel != null) 'custom_models': <Map<String, Object?>>[customModel],
      'sample_rate_hz_hint': active.sampleRateHz ?? 48000,
      'matting_mode_hint': <String, Object?>{'is_export': active.isExport, 'is_object_cutout': active.isObjectCutout},
      'ema_probe': <String, Object?>{
        'prev_matte': prevMatte, 'curr_matte': currMatte, 'alpha': alpha, 'include_smoothed_matte': true,
      },
    };

    try {
      final Map<String, Object?> resp = engineService!.probeDenoiseMatting(req);
      if (resp['ok'] != true) {
        final String err = (resp['error'] ?? 'Denoise/matting probe rejected').toString();
        return DenoiseMattingProbeResult(
          ok: false, usedNativeFfi: true, registeredModelCount: 0, emaAlpha: alpha,
          error: err, statusMessage: 'Rust FFI rejected: $err',
        );
      }
      final Map<String, Object?> ema = (resp['ema_result'] as Map<String, Object?>?) ?? const <String, Object?>{};
      final List<int> smoothed = ((ema['smoothed_matte'] as List<Object?>?) ?? const <Object?>[])
          .map((Object? v) => (v! as num).toInt()).toList(growable: false);
      final List<String> licenses = ((resp['allowed_spdx_licenses'] as List<Object?>?) ?? const <Object?>[])
          .map((Object? v) => v.toString()).toList(growable: false);
      final int regCount = ((resp['registered_model_count'] as num?) ?? 0).toInt();
      return DenoiseMattingProbeResult(
        ok: true, usedNativeFfi: true, registeredModelCount: regCount, emaAlpha: alpha,
        recommendedDenoiser: resp['recommended_denoiser']?.toString(),
        recommendedMatting: resp['recommended_matting']?.toString(),
        emaPixelCount: ((ema['pixel_count'] as num?) ?? 0).toInt(),
        emaMean: ((ema['mean'] as num?) ?? 0.0).toDouble(),
        smoothedMatte: smoothed, allowedSpdxLicenses: licenses,
        statusMessage: 'Rust FFI OK: $regCount Zero-GPL models · EMA α=${alpha.toStringAsFixed(2)}',
      );
    } catch (e) {
      return DenoiseMattingProbeResult(
        ok: false, usedNativeFfi: false, registeredModelCount: 0, emaAlpha: alpha,
        error: e.toString(), statusMessage: 'Rust FFI error (fail-closed): $e',
      );
    }
  }

  /// Probes 3-layer depth-behind-subject WGSL shader (`naga` validation) and
  /// deterministic CPU parity pass (`BG -> giant caption -> FG subject matte`).
  DepthBehindSubjectProbeResult probeDepthBehindSubject({
    int width = 4,
    int height = 4,
    double matteThreshold = 0.5,
    double edgeFeather = 0.12,
    double spillSuppress = 0.15,
    double captionOpacity = 0.92,
    bool captionBehindSubject = true,
    List<int>? bgRgba,
    List<int>? captionRgba,
    List<int>? fgRgba,
    List<int>? matteR8,
    bool includeOutputRgba = true,
  }) {
    if (!isNativeAvailable) {
      return DepthBehindSubjectProbeResult(
        ok: false, usedNativeFfi: false, wgslValidated: false, width: width, height: height,
        pixelCount: 0, foregroundPixelCount: 0, backgroundPixelCount: 0, opaqueAlphaVerified: false,
        error: 'Native Rust WGSL depth bridge unavailable (offline fail-closed).',
        statusMessage: 'Offline fail-closed: WGSL depth probe requires Rust FFI.',
      );
    }

    final int count = width > 0 && height > 0 ? width * height : 0;
    final List<int> bg = bgRgba ?? List<int>.generate(count * 4, (int i) => const <int>[18, 24, 38, 255][i % 4], growable: false);
    final List<int> cap = captionRgba ?? List<int>.generate(count * 4, (int i) => const <int>[255, 220, 40, 235][i % 4], growable: false);
    final List<int> fg = fgRgba ?? List<int>.generate(count * 4, (int i) => const <int>[210, 65, 90, 255][i % 4], growable: false);
    final List<int> matte = matteR8 ?? List<int>.generate(count, (int i) => captionBehindSubject && i < (count ~/ 2) ? 255 : 0, growable: false);

    final Map<String, Object?> req = <String, Object?>{
      'width': width, 'height': height,
      'uniforms': <String, Object?>{
        'matte_threshold': matteThreshold.clamp(0.0, 1.0),
        'edge_feather': edgeFeather.clamp(0.0, 0.5),
        'spill_suppress': spillSuppress.clamp(0.0, 1.0),
        'caption_opacity': captionOpacity.clamp(0.0, 1.0),
      },
      'bg_rgba': bg, 'caption_rgba': cap, 'fg_rgba': fg, 'matte_r8': matte,
      'include_output_rgba': includeOutputRgba,
    };

    try {
      final Map<String, Object?> resp = engineService!.probeDepthBehindSubject(req);
      if (resp['ok'] != true) {
        final String err = (resp['error'] ?? 'Depth WGSL probe rejected').toString();
        return DepthBehindSubjectProbeResult(
          ok: false, usedNativeFfi: true, wgslValidated: false, width: width, height: height,
          pixelCount: 0, foregroundPixelCount: 0, backgroundPixelCount: 0, opaqueAlphaVerified: false,
          error: err, statusMessage: 'Depth WGSL rejected: $err',
        );
      }
      final Map<String, Object?> stats = (resp['pixel_stats'] as Map<String, Object?>?) ?? const <String, Object?>{};
      final List<int> outRgba = ((resp['output_rgba'] as List<Object?>?) ?? const <Object?>[])
          .map((Object? v) => (v! as num).toInt()).toList(growable: false);
      final bool wgslOk = resp['wgsl_validated'] == true;
      final bool alphaOk = stats['opaque_alpha_verified'] == true;
      final int fgCount = ((stats['foreground_pixel_count'] as num?) ?? 0).toInt();
      final int bgCount = ((stats['background_pixel_count'] as num?) ?? 0).toInt();
      return DepthBehindSubjectProbeResult(
        ok: true, usedNativeFfi: true, wgslValidated: wgslOk,
        wgslEntryPoint: resp['wgsl_entry_point']?.toString(),
        wgslBytes: ((resp['wgsl_bytes'] as num?) ?? 0).toInt(),
        width: ((resp['width'] as num?) ?? width).toInt(),
        height: ((resp['height'] as num?) ?? height).toInt(),
        pixelCount: ((stats['pixel_count'] as num?) ?? count).toInt(),
        foregroundPixelCount: fgCount, backgroundPixelCount: bgCount,
        opaqueAlphaVerified: alphaOk, outputSha256Hex: stats['output_sha256_hex']?.toString(),
        outputRgba: outRgba,
        statusMessage: 'WGSL naga OK · CPU parity ${fgCount}fg/${bgCount}bg · alpha=${alphaOk ? "verified" : "failed"}',
      );
    } catch (e) {
      return DepthBehindSubjectProbeResult(
        ok: false, usedNativeFfi: false, wgslValidated: false, width: width, height: height,
        pixelCount: 0, foregroundPixelCount: 0, backgroundPixelCount: 0, opaqueAlphaVerified: false,
        error: e.toString(), statusMessage: 'Depth FFI error (fail-closed): $e',
      );
    }
  }
}
