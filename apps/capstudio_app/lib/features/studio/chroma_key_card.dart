// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';

/// Chroma Key presets supported by `capstudio_chroma_key_preview_json`.
enum ChromaKeyPreset {
  green('green', 'Green Screen', Color(0xFF00D647), <double>[0.0, 0.85, 0.25]),
  blue('blue', 'Blue Screen', Color(0xFF1A73E8), <double>[0.05, 0.25, 0.90]),
  custom('custom', 'Custom Cyan', Color(0xFF00B8D4), <double>[0.02, 0.72, 0.82]);
  const ChromaKeyPreset(this.id, this.label, this.swatch, this.keyRgb);
  final String id;
  final String label;
  final Color swatch;
  final List<double> keyRgb;
}

/// Snapshot returned by live Rust `capstudio_chroma_key_preview_json`.
class ChromaKeyPreviewSnapshot {
  const ChromaKeyPreviewSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.preset,
    required this.wgslValidated,
    required this.keyedRatio,
    required this.foregroundRatio,
    required this.despillPct,
    required this.sampleCols,
    required this.sampleRows,
    required this.sampleColors,
    required this.statusLine,
  });
  final bool usedNativeFfi;
  final bool ok;
  final String preset;
  final bool wgslValidated;
  final double keyedRatio;
  final double foregroundRatio;
  final double despillPct;
  final int sampleCols;
  final int sampleRows;
  final List<Color> sampleColors;
  final String statusLine;
}

List<Color> _parseSampleColors(Object? raw) {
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

List<Color> _offlineSampleGrid(ChromaKeyPreset preset) {
  const Color bg = Color(0xFF3E5C8A);
  const Color fg = Color(0xFFD9956A);
  return List<Color>.generate(32, (int idx) {
    final int x = idx % 8;
    final int y = idx ~/ 8;
    if (x >= 2 && x <= 5 && y >= 1 && y <= 2) return fg;
    return x == 0 ? preset.swatch.withValues(alpha: 0.4) : bg;
  }, growable: false);
}

ChromaKeyPreviewSnapshot _errSnap(String presetId, String msg) => ChromaKeyPreviewSnapshot(
      usedNativeFfi: true,
      ok: false,
      preset: presetId,
      wgslValidated: false,
      keyedRatio: 0,
      foregroundRatio: 0,
      despillPct: 0,
      sampleCols: 0,
      sampleRows: 0,
      sampleColors: const <Color>[],
      statusLine: 'Error: $msg',
    );

/// Invokes live Rust `capstudio_chroma_key_preview_json` or fails closed to Offline.
ChromaKeyPreviewSnapshot probeChromaKeyFfi({
  required CapStudioEngineService? engineService,
  required ChromaKeyPreset preset,
  required double similarity,
  required double smoothness,
  required double despillStrength,
  required double lightWrapStrength,
  required double edgeGamma,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    return ChromaKeyPreviewSnapshot(
      usedNativeFfi: false,
      ok: false,
      preset: preset.id,
      wgslValidated: false,
      keyedRatio: 0.52,
      foregroundRatio: 0.48,
      despillPct: despillStrength * 85.0,
      sampleCols: 8,
      sampleRows: 4,
      sampleColors: _offlineSampleGrid(preset),
      statusLine: 'Offline · ${preset.label} preview',
    );
  }
  try {
    final Map<String, Object?> req = <String, Object?>{
      'preset': preset.id,
      'width': 24,
      'height': 16,
      'similarity': similarity,
      'smoothness': smoothness,
      'despill_strength': despillStrength,
      'light_wrap_strength': lightWrapStrength,
      'edge_gamma': edgeGamma,
      'validate_wgsl': true,
      if (preset == ChromaKeyPreset.custom) 'key_rgb': preset.keyRgb,
    };
    final Map<String, Object?> raw = engineService.chromaKeyPreview(req);
    final Map<String, Object?>? data = raw['data'] is Map<Object?, Object?>
        ? (raw['data']! as Map<Object?, Object?>).cast<String, Object?>()
        : null;
    if (raw['ok'] != true || data == null) {
      return _errSnap(preset.id, '${raw['error'] ?? 'Chroma key FFI failed'}');
    }
    final bool wgslOk = data['wgsl_validated'] == true;
    final double keyed = (data['keyed_transparent_ratio'] as num?)?.toDouble() ?? 0;
    final double fg = (data['foreground_preserved_ratio'] as num?)?.toDouble() ?? 0;
    final double despill = (data['edge_spill_reduction_pct'] as num?)?.toDouble() ?? 0;
    return ChromaKeyPreviewSnapshot(
      usedNativeFfi: true,
      ok: true,
      preset: (data['preset'] as String?) ?? preset.id,
      wgslValidated: wgslOk,
      keyedRatio: keyed,
      foregroundRatio: fg,
      despillPct: despill,
      sampleCols: (data['sample_cols'] as num?)?.round() ?? 8,
      sampleRows: (data['sample_rows'] as num?)?.round() ?? 4,
      sampleColors: _parseSampleColors(data['sample_pixels_rgba']),
      statusLine:
          '● Rust FFI · ${wgslOk ? 'WGSL Naga OK' : 'CPU'} · Key ${(keyed * 100).round()}% · Despill ${despill.round()}%',
    );
  } catch (e) {
    return _errSnap(preset.id, '$e');
  }
}

/// Paints the live 8×4 composited preview matrix returned by Rust FFI.
class ChromaKeyPreviewPainter extends CustomPainter {
  const ChromaKeyPreviewPainter({
    required this.cols,
    required this.rows,
    required this.colors,
  });
  final int cols;
  final int rows;
  final List<Color> colors;
  @override
  void paint(Canvas canvas, Size size) {
    canvas.drawRect(Offset.zero & size, Paint()..color = const Color(0xFF0A0D14));
    if (cols <= 0 || rows <= 0 || colors.isEmpty) return;
    final double cellW = size.width / cols;
    final double cellH = size.height / rows;
    final Paint cellPaint = Paint();
    for (int y = 0; y < rows; y++) {
      for (int x = 0; x < cols; x++) {
        final int idx = y * cols + x;
        if (idx >= colors.length) break;
        cellPaint.color = colors[idx];
        canvas.drawRect(Rect.fromLTWH(x * cellW, y * cellH, cellW + 0.5, cellH + 0.5), cellPaint);
      }
    }
    canvas.drawRect(
      Offset.zero & size,
      Paint()
        ..color = Colors.white.withValues(alpha: 0.08)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 0.6,
    );
  }
  @override
  bool shouldRepaint(covariant ChromaKeyPreviewPainter old) =>
      old.cols != cols || old.rows != rows || old.colors != colors;
}

/// Responsive Liquid Glass Green/Blue-Screen Chroma Key + Despill + Light-Wrap card.
class ChromaKeyCard extends StatefulWidget {
  const ChromaKeyCard({super.key, this.engineService});

  final CapStudioEngineService? engineService;

  @override
  State<ChromaKeyCard> createState() => _ChromaKeyCardState();
}

class _ChromaKeyCardState extends State<ChromaKeyCard> {
  ChromaKeyPreset _preset = ChromaKeyPreset.green;
  double _similarity = 0.36;
  double _smoothness = 0.14;
  double _despill = 0.78;
  double _lightWrap = 0.25;
  double _edgeGamma = 1.05;
  late ChromaKeyPreviewSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  @override
  void didUpdateWidget(covariant ChromaKeyCard oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.engineService != widget.engineService) _snap = _compute();
  }

  ChromaKeyPreviewSnapshot _compute() => probeChromaKeyFfi(
        engineService: widget.engineService,
        preset: _preset,
        similarity: _similarity,
        smoothness: _smoothness,
        despillStrength: _despill,
        lightWrapStrength: _lightWrap,
        edgeGamma: _edgeGamma,
      );

  void _selectPreset(ChromaKeyPreset preset) => setState(() {
        _preset = preset;
        final bool isBlue = preset == ChromaKeyPreset.blue;
        _similarity = isBlue ? 0.34 : 0.36;
        _smoothness = 0.14;
        _despill = isBlue ? 0.72 : 0.78;
        _lightWrap = isBlue ? 0.22 : 0.25;
        _edgeGamma = isBlue ? 1.0 : 1.05;
        _snap = _compute();
      });

  void _update(VoidCallback mutate) => setState(() {
        mutate();
        _snap = _compute();
      });

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (BuildContext context, BoxConstraints box) {
        final bool micro = box.maxWidth < 200;
        final StudioGlassTheme glass = StudioGlassTheme.of(context);
        final Color statusColor = !_snap.usedNativeFfi
            ? glass.textMuted
            : adaptiveAccentInk(
                context,
                _snap.ok ? StudioTokens.accentMint : StudioTokens.accentAmber,
              );

        return StudioGlassPanel(
          key: const ValueKey<String>('m17_chroma_key_card'),
          radius: 14,
          blurSigma: 0,
          padding: EdgeInsets.all(micro ? 8 : 10),
          borderColor: glass.borderGlass,
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: <Widget>[
              Wrap(
                spacing: 6,
                runSpacing: 4,
                crossAxisAlignment: WrapCrossAlignment.center,
                children: <Widget>[
                  Icon(Icons.auto_fix_high_rounded, size: 15, color: _preset.swatch),
                  Text(
                    'Chroma Key · Despill',
                    style: TextStyle(
                      color: glass.textPrimary,
                      fontSize: 12,
                      fontWeight: FontWeight.w700,
                    ),
                  ),
                  if (_snap.wgslValidated) _pill('WGSL Naga OK', StudioTokens.accentCyan),
                ],
              ),
              const SizedBox(height: 8),
              Wrap(
                spacing: 6,
                runSpacing: 6,
                children: ChromaKeyPreset.values.map((ChromaKeyPreset p) {
                  final bool active = p == _preset;
                  return InkWell(
                    key: ValueKey<String>('m17_chroma_preset_${p.id}'),
                    onTap: () => _selectPreset(p),
                    borderRadius: BorderRadius.circular(10),
                    child: Container(
                      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 5),
                      decoration: BoxDecoration(
                        color: active ? p.swatch.withValues(alpha: 0.22) : glass.elevatedSurface,
                        borderRadius: BorderRadius.circular(10),
                        border: Border.all(color: active ? p.swatch : glass.borderGlass),
                      ),
                      child: Row(
                        mainAxisSize: MainAxisSize.min,
                        children: <Widget>[
                          Container(
                            width: 8,
                            height: 8,
                            decoration: BoxDecoration(color: p.swatch, shape: BoxShape.circle),
                          ),
                          const SizedBox(width: 5),
                          Flexible(
                            child: Text(
                              micro ? p.id.toUpperCase() : p.label,
                              maxLines: 1,
                              overflow: TextOverflow.ellipsis,
                              style: TextStyle(
                                color: glass.textPrimary,
                                fontSize: 10.5,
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
                borderRadius: BorderRadius.circular(8),
                child: SizedBox(
                  key: const ValueKey<String>('m17_chroma_preview_canvas'),
                  height: micro ? 36 : 56,
                  width: double.infinity,
                  child: RepaintBoundary(
                    child: CustomPaint(
                      painter: ChromaKeyPreviewPainter(
                        cols: _snap.sampleCols,
                        rows: _snap.sampleRows,
                        colors: _snap.sampleColors,
                      ),
                    ),
                  ),
                ),
              ),
              const SizedBox(height: 6),
              Wrap(
                spacing: 6,
                runSpacing: 4,
                children: <Widget>[
                  _pill('Keyed ${(_snap.keyedRatio * 100).round()}%', StudioTokens.accentMint),
                  _pill('Subject ${(_snap.foregroundRatio * 100).round()}%', StudioTokens.accentIndigo),
                  _pill('Despill ${_snap.despillPct.round()}%', StudioTokens.accentCyan),
                ],
              ),
              const SizedBox(height: 6),
              _sliderRow(const ValueKey<String>('m17_chroma_similarity_slider'), 'Similarity',
                  _similarity, 0.05, 0.85, micro, (double v) => _update(() => _similarity = v)),
              _sliderRow(const ValueKey<String>('m17_chroma_smoothness_slider'), 'Smoothness',
                  _smoothness, 0.02, 0.50, micro, (double v) => _update(() => _smoothness = v)),
              _sliderRow(const ValueKey<String>('m17_chroma_despill_slider'), 'Despill',
                  _despill, 0.0, 1.0, micro, (double v) => _update(() => _despill = v)),
              _sliderRow(const ValueKey<String>('m17_chroma_lightwrap_slider'), 'Light Wrap',
                  _lightWrap, 0.0, 1.0, micro, (double v) => _update(() => _lightWrap = v)),
              _sliderRow(const ValueKey<String>('m17_chroma_gamma_slider'), 'Edge Gamma',
                  _edgeGamma, 0.5, 2.5, micro, (double v) => _update(() => _edgeGamma = v)),
              const SizedBox(height: 4),
              Text(
                _snap.statusLine,
                key: const ValueKey<String>('m17_chroma_ffi_status'),
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(color: statusColor, fontSize: 10, fontWeight: FontWeight.w600),
              ),
            ],
          ),
        );
      },
    );
  }

  Widget _pill(String text, Color accent) => Container(
        padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
        decoration: BoxDecoration(
          color: accent.withValues(alpha: 0.16),
          borderRadius: BorderRadius.circular(8),
          border: Border.all(color: accent.withValues(alpha: 0.45)),
        ),
        child: Text(
          text,
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: TextStyle(color: adaptiveAccentInk(context, accent), fontSize: 9.5, fontWeight: FontWeight.w600),
        ),
      );

  Widget _sliderRow(
    Key key,
    String label,
    double value,
    double min,
    double max,
    bool micro,
    ValueChanged<double> onChanged,
  ) {
    final StudioGlassTheme glass = StudioGlassTheme.of(context);
    final String fmtVal = value.toStringAsFixed(2);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Row(
          mainAxisAlignment: MainAxisAlignment.spaceBetween,
          children: <Widget>[
            Flexible(
              child: Text(label,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(color: glass.textMuted, fontSize: 10)),
            ),
            Text(
              fmtVal,
              style: TextStyle(
                color: glass.textPrimary,
                fontSize: 10,
                fontWeight: FontWeight.w600,
              ),
            ),
          ],
        ),
        SizedBox(
          height: micro ? 22 : 26,
          child: SliderTheme(
            data: SliderTheme.of(context).copyWith(
              trackHeight: 2.5,
              thumbShape: const RoundSliderThumbShape(enabledThumbRadius: 5.5),
              overlayShape: const RoundSliderOverlayShape(overlayRadius: 10),
            ),
            child: Semantics(
              slider: true,
              label: label,
              value: fmtVal,
              child: Slider(
                key: key,
                value: value.clamp(min, max),
                min: min,
                max: max,
                activeColor: _preset.swatch,
                inactiveColor: glass.borderGlass,
                semanticFormatterCallback: (double v) => v.toStringAsFixed(2),
                onChanged: onChanged,
              ),
            ),
          ),
        ),
      ],
    );
  }
}
