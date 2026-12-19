// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';

/// Shot-to-shot continuity presets supported by `capstudio_color_match_oklab_json`.
enum ColorMatchPreset {
  warmToCool('warm_to_cool', 'Warm → Cool', Color(0xFFCC9262), Color(0xFF447EBC)),
  coolToWarm('cool_to_warm', 'Cool → Warm', Color(0xFF487CBA), Color(0xFFD49460)),
  studioInterview('studio_interview', 'Interview', Color(0xFF80766C), Color(0xFF56708E)),
  custom('custom', 'Custom', Color(0xFFBA8668), Color(0xFF5E8EA8));

  const ColorMatchPreset(this.id, this.label, this.srcSwatch, this.refSwatch);
  final String id;
  final String label;
  final Color srcSwatch;
  final Color refSwatch;
}

/// Snapshot returned by live Rust `capstudio_color_match_oklab_json`.
class ColorMatchPreviewSnapshot {
  const ColorMatchPreviewSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.preset,
    required this.wgslValidated,
    required this.deltaEBefore,
    required this.deltaEAfter,
    required this.reductionPct,
    required this.skinDeltaE,
    required this.skinPixelRatio,
    required this.sampleCols,
    required this.sampleRows,
    required this.srcSamples,
    required this.refSamples,
    required this.matchedSamples,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final String preset;
  final bool wgslValidated;
  final double deltaEBefore;
  final double deltaEAfter;
  final double reductionPct;
  final double skinDeltaE;
  final double skinPixelRatio;
  final int sampleCols;
  final int sampleRows;
  final List<Color> srcSamples;
  final List<Color> refSamples;
  final List<Color> matchedSamples;
  final String statusLine;
}

List<Color> _parseGrid(Object? raw) {
  if (raw is! List<Object?>) return const <Color>[];
  final List<Color> out = <Color>[];
  for (final Object? item in raw) {
    if (item is List<Object?> && item.length >= 4) {
      int ch(int i, int fb) => (item[i] is num) ? (item[i]! as num).round().clamp(0, 255) : fb;
      out.add(Color.fromARGB(ch(3, 255), ch(0, 0), ch(1, 0), ch(2, 0)));
    }
  }
  return out;
}

List<Color> _offlineGrid(Color bg) {
  const Color skin = Color(0xFFD69E80);
  return List<Color>.generate(18, (int idx) {
    final int x = idx % 6;
    final int y = idx ~/ 6;
    return (x >= 2 && x <= 3 && y == 1) ? skin : bg;
  }, growable: false);
}

ColorMatchPreviewSnapshot _errSnap(String presetId, String msg) => ColorMatchPreviewSnapshot(
      usedNativeFfi: true,
      ok: false,
      preset: presetId,
      wgslValidated: false,
      deltaEBefore: 0,
      deltaEAfter: 0,
      reductionPct: 0,
      skinDeltaE: 0,
      skinPixelRatio: 0,
      sampleCols: 0,
      sampleRows: 0,
      srcSamples: const <Color>[],
      refSamples: const <Color>[],
      matchedSamples: const <Color>[],
      statusLine: 'Error: $msg',
    );

/// Invokes live Rust `capstudio_color_match_oklab_json` or fails closed to Offline.
ColorMatchPreviewSnapshot probeColorMatchFfi({
  required CapStudioEngineService? engineService,
  required ColorMatchPreset preset,
  required double strength,
  required double lumaWeight,
  required double skinProtection,
  required double skinHueTolerance,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    final Color blended = Color.lerp(preset.srcSwatch, preset.refSwatch, strength) ?? preset.refSwatch;
    return ColorMatchPreviewSnapshot(
      usedNativeFfi: false,
      ok: false,
      preset: preset.id,
      wgslValidated: false,
      deltaEBefore: 0.14,
      deltaEAfter: 0.14 * (1.0 - strength * 0.72),
      reductionPct: strength * 72.0,
      skinDeltaE: 0.08 * (1.0 - skinProtection * 0.85),
      skinPixelRatio: 0.24,
      sampleCols: 6,
      sampleRows: 3,
      srcSamples: _offlineGrid(preset.srcSwatch),
      refSamples: _offlineGrid(preset.refSwatch),
      matchedSamples: _offlineGrid(blended),
      statusLine: 'Offline · ${preset.label} Oklab preview',
    );
  }
  try {
    final Map<String, Object?> resp = engineService.colorMatchOklab(<String, Object?>{
      'preset': preset.id,
      'strength': strength,
      'luma_weight': lumaWeight,
      'skin_protection': skinProtection,
      'skin_hue_tolerance': skinHueTolerance,
      'width': 24,
      'height': 16,
      'validate_wgsl': true,
    });
    if (resp['ok'] != true || resp['data'] is! Map<String, Object?>) {
      return _errSnap(preset.id, (resp['error'] ?? 'color match FFI rejected').toString());
    }
    final Map<String, Object?> d = resp['data']! as Map<String, Object?>;
    double numVal(String k) => (d[k] is num) ? (d[k]! as num).toDouble() : 0.0;
    final bool wgslOk = d['wgsl_validated'] == true;
    final double redPct = numVal('delta_e_reduction_pct');
    final double skinDe = numVal('skin_delta_e_after');
    return ColorMatchPreviewSnapshot(
      usedNativeFfi: true,
      ok: true,
      preset: (d['preset'] ?? preset.id).toString(),
      wgslValidated: wgslOk,
      deltaEBefore: numVal('mean_delta_e_before'),
      deltaEAfter: numVal('mean_delta_e_after'),
      reductionPct: redPct,
      skinDeltaE: skinDe,
      skinPixelRatio: numVal('skin_pixel_ratio'),
      sampleCols: (d['sample_cols'] is num) ? (d['sample_cols']! as num).toInt() : 6,
      sampleRows: (d['sample_rows'] is num) ? (d['sample_rows']! as num).toInt() : 3,
      srcSamples: _parseGrid(d['src_sample_rgba']),
      refSamples: _parseGrid(d['ref_sample_rgba']),
      matchedSamples: _parseGrid(d['matched_sample_rgba']),
      statusLine: '● Rust FFI · -${redPct.toStringAsFixed(0)}% ΔE · '
          'Skin ΔE ${skinDe.toStringAsFixed(3)} · '
          '${wgslOk ? 'WGSL Naga OK' : 'CPU'}',
    );
  } catch (err) {
    return _errSnap(preset.id, '$err');
  }
}
