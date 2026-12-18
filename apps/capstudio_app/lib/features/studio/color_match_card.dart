// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';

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

/// Liquid Glass Shot-to-Shot Oklab Continuity Color Match inspector card (M17.9).
class ColorMatchCard extends StatefulWidget {
  const ColorMatchCard({super.key, this.engineService});
  final CapStudioEngineService? engineService;

  @override
  State<ColorMatchCard> createState() => _ColorMatchCardState();
}

class _ColorMatchCardState extends State<ColorMatchCard> {
  ColorMatchPreset _preset = ColorMatchPreset.warmToCool;
  double _strength = 0.85;
  double _lumaWeight = 0.75;
  double _skinProtection = 0.85;
  double _skinTolerance = 0.28;
  late ColorMatchPreviewSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _refresh();
  }

  void _refresh() {
    _snap = probeColorMatchFfi(
      engineService: widget.engineService,
      preset: _preset,
      strength: _strength,
      lumaWeight: _lumaWeight,
      skinProtection: _skinProtection,
      skinHueTolerance: _skinTolerance,
    );
  }

  @override
  Widget build(BuildContext context) {
    return StudioGlassPanel(
      key: const ValueKey<String>('m17_color_match_card'),
      radius: 14,
      padding: const EdgeInsets.all(10),
      blurSigma: 0,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          Wrap(
            alignment: WrapAlignment.spaceBetween,
            crossAxisAlignment: WrapCrossAlignment.center,
            spacing: 6,
            runSpacing: 4,
            children: <Widget>[
              const Text(
                'Oklab Color Match',
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  color: StudioTokens.textPrimary,
                  fontSize: 11.5,
                  fontWeight: FontWeight.w700,
                ),
              ),
              StudioBadgePill(
                label: _snap.wgslValidated ? 'I-Line WGSL OK' : 'Oklab Ready',
                accent: _snap.wgslValidated ? StudioTokens.accentMint : StudioTokens.accentCyan,
                icon: Icons.tonality_rounded,
              ),
            ],
          ),
          const SizedBox(height: 8),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: ColorMatchPreset.values.map((ColorMatchPreset p) {
              final bool active = p == _preset;
              return InkWell(
                key: ValueKey<String>('m17_cm_preset_${p.id}'),
                onTap: () => setState(() {
                  _preset = p;
                  _refresh();
                }),
                borderRadius: BorderRadius.circular(10),
                child: Container(
                  padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 5),
                  decoration: BoxDecoration(
                    color: active
                        ? StudioTokens.accentCyan.withValues(alpha: 0.16)
                        : Colors.white.withValues(alpha: 0.04),
                    borderRadius: BorderRadius.circular(10),
                    border: Border.all(
                      color: active ? StudioTokens.accentCyan : StudioTokens.borderGlass,
                    ),
                  ),
                  child: Row(
                    mainAxisSize: MainAxisSize.min,
                    children: <Widget>[
                      Container(
                        width: 10,
                        height: 10,
                        decoration: BoxDecoration(
                          shape: BoxShape.circle,
                          gradient: LinearGradient(colors: <Color>[p.srcSwatch, p.refSwatch]),
                        ),
                      ),
                      const SizedBox(width: 5),
                      Flexible(
                        child: Text(
                          p.label,
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: TextStyle(
                            color: active ? StudioTokens.textPrimary : StudioTokens.textSecondary,
                            fontSize: 10,
                            fontWeight: FontWeight.w600,
                          ),
                        ),
                      ),
                    ],
                  ),
                ),
              );
            }).toList(growable: false),
          ),
          const SizedBox(height: 8),
          ClipRRect(
            borderRadius: BorderRadius.circular(10),
            child: SizedBox(
              height: 54,
              child: CustomPaint(
                key: const ValueKey<String>('m17_color_match_preview_canvas'),
                painter: _ColorMatchTriptychPainter(
                  cols: _snap.sampleCols,
                  rows: _snap.sampleRows,
                  srcColors: _snap.srcSamples,
                  refColors: _snap.refSamples,
                  matchedColors: _snap.matchedSamples,
                ),
                size: Size.infinite,
              ),
            ),
          ),
          const SizedBox(height: 6),
          Wrap(
            spacing: 6,
            runSpacing: 4,
            children: <Widget>[
              StudioBadgePill(
                label: 'ΔE -${_snap.reductionPct.toStringAsFixed(0)}%',
                accent: StudioTokens.accentMint,
              ),
              StudioBadgePill(
                label: 'Skin ΔE ${_snap.skinDeltaE.toStringAsFixed(3)}',
                accent: StudioTokens.accentAmber,
              ),
            ],
          ),
          const SizedBox(height: 6),
          _slider(
            'Match Strength',
            '${(_strength * 100).round()}%',
            const ValueKey<String>('m17_cm_strength_slider'),
            _strength,
            0.0,
            1.0,
            (double v) => setState(() {
              _strength = v;
              _refresh();
            }),
          ),
          _slider(
            'Luma Weight',
            '${(_lumaWeight * 100).round()}%',
            const ValueKey<String>('m17_cm_luma_slider'),
            _lumaWeight,
            0.0,
            1.0,
            (double v) => setState(() {
              _lumaWeight = v;
              _refresh();
            }),
          ),
          _slider(
            'I-Line Skin Protect',
            '${(_skinProtection * 100).round()}%',
            const ValueKey<String>('m17_cm_skin_slider'),
            _skinProtection,
            0.0,
            1.0,
            (double v) => setState(() {
              _skinProtection = v;
              _refresh();
            }),
          ),
          _slider(
            'Hue Tolerance',
            '${_skinTolerance.toStringAsFixed(2)} rad',
            const ValueKey<String>('m17_cm_tol_slider'),
            _skinTolerance,
            0.05,
            0.60,
            (double v) => setState(() {
              _skinTolerance = v;
              _refresh();
            }),
          ),
          const SizedBox(height: 4),
          Text(
            _snap.statusLine,
            key: const ValueKey<String>('m17_cm_ffi_status'),
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(
              color: _snap.usedNativeFfi && _snap.ok
                  ? StudioTokens.accentMint
                  : StudioTokens.textMuted,
              fontSize: 9.5,
              fontWeight: FontWeight.w600,
            ),
          ),
        ],
      ),
    );
  }

  Widget _slider(
    String label,
    String val,
    Key key,
    double value,
    double min,
    double max,
    ValueChanged<double> onChanged,
  ) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Row(
          children: <Widget>[
            Expanded(
              child: Text(
                label,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: const TextStyle(
                  color: StudioTokens.textSecondary,
                  fontSize: 10,
                  fontWeight: FontWeight.w600,
                ),
              ),
            ),
            const SizedBox(width: 4),
            Text(
              val,
              style: const TextStyle(
                color: StudioTokens.accentCyan,
                fontSize: 10,
                fontWeight: FontWeight.w700,
              ),
            ),
          ],
        ),
        SliderTheme(
          data: SliderTheme.of(context).copyWith(
            trackHeight: 2.5,
            thumbShape: const RoundSliderThumbShape(enabledThumbRadius: 5),
            overlayShape: const RoundSliderOverlayShape(overlayRadius: 10),
            activeTrackColor: StudioTokens.accentCyan,
            inactiveTrackColor: Colors.white.withValues(alpha: 0.12),
            thumbColor: StudioTokens.textPrimary,
          ),
          child: Slider(key: key, value: value, min: min, max: max, onChanged: onChanged),
        ),
      ],
    );
  }
}

class _ColorMatchTriptychPainter extends CustomPainter {
  const _ColorMatchTriptychPainter({
    required this.cols,
    required this.rows,
    required this.srcColors,
    required this.refColors,
    required this.matchedColors,
  });

  final int cols;
  final int rows;
  final List<Color> srcColors;
  final List<Color> refColors;
  final List<Color> matchedColors;

  void _paintGrid(Canvas canvas, Rect rect, List<Color> colors) {
    if (cols <= 0 || rows <= 0 || colors.length < cols * rows) return;
    final double cw = rect.width / cols;
    final double ch = rect.height / rows;
    final Paint paint = Paint();
    for (int y = 0; y < rows; y++) {
      for (int x = 0; x < cols; x++) {
        paint.color = colors[y * cols + x];
        canvas.drawRect(
          Rect.fromLTWH(rect.left + x * cw, rect.top + y * ch, cw + 0.5, ch + 0.5),
          paint,
        );
      }
    }
  }

  @override
  void paint(Canvas canvas, Size size) {
    final double third = size.width / 3.0;
    _paintGrid(canvas, Rect.fromLTWH(0, 0, third - 1, size.height), srcColors);
    _paintGrid(canvas, Rect.fromLTWH(third + 0.5, 0, third - 1, size.height), refColors);
    _paintGrid(canvas, Rect.fromLTWH(third * 2 + 1, 0, third - 1, size.height), matchedColors);

    final Paint div = Paint()
      ..color = Colors.white.withValues(alpha: 0.35)
      ..strokeWidth = 1.0;
    canvas.drawLine(Offset(third, 0), Offset(third, size.height), div);
    canvas.drawLine(Offset(third * 2, 0), Offset(third * 2, size.height), div);
  }

  @override
  bool shouldRepaint(covariant _ColorMatchTriptychPainter oldDelegate) =>
      oldDelegate.matchedColors != matchedColors || oldDelegate.srcColors != srcColors;
}
