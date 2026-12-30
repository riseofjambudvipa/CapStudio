// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';
import 'color_match_probe.dart';

export 'color_match_probe.dart';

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
              Text(
                'Oklab Color Match',
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  color: StudioGlassTheme.of(context).textPrimary,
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
                            color: active ? StudioGlassTheme.of(context).textPrimary : StudioGlassTheme.of(context).textSecondary,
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
              child: RepaintBoundary(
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
                  ? adaptiveAccentInk(context, StudioTokens.accentMint)
                  : StudioGlassTheme.of(context).textMuted,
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
                style: TextStyle(
                  color: StudioGlassTheme.of(context).textSecondary,
                  fontSize: 10,
                  fontWeight: FontWeight.w600,
                ),
              ),
            ),
            const SizedBox(width: 4),
            Text(
              val,
              style: TextStyle(
                color: adaptiveAccentInk(context),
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
      oldDelegate.matchedColors != matchedColors ||
      oldDelegate.srcColors != srcColors ||
      oldDelegate.refColors != refColors ||
      oldDelegate.cols != cols ||
      oldDelegate.rows != rows;
}
