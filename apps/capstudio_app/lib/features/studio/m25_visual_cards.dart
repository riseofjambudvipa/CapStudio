// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_glass.dart';

/// Shared helper to build responsive, overflow-free M25 Liquid Glass cards.
Widget buildM25GlassShell({
  required Key cardKey,
  required String semanticsLabel,
  required String title,
  required String subtitle,
  required String actionLabel,
  required String statusLine,
  required bool usedNativeFfi,
  required VoidCallback onRun,
  required List<Widget> controls,
}) {
  return Semantics(
    container: true,
    label: semanticsLabel,
    child: StudioGlassPanel(
      key: cardKey,
      padding: const EdgeInsets.all(10),
      child: LayoutBuilder(
        builder: (BuildContext context, BoxConstraints constraints) {
          final bool micro = constraints.maxWidth < 180;
          return Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            mainAxisSize: MainAxisSize.min,
            children: <Widget>[
              Text(
                title,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  color: StudioTokens.textPrimary,
                  fontSize: micro ? 11 : 13,
                  fontWeight: FontWeight.w700,
                ),
              ),
              if (!micro) ...<Widget>[
                const SizedBox(height: 2),
                Text(
                  subtitle,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: const TextStyle(
                    color: StudioTokens.textSecondary,
                    fontSize: 10.5,
                  ),
                ),
              ],
              const SizedBox(height: 6),
              ...controls,
              const SizedBox(height: 6),
              SizedBox(
                width: double.infinity,
                child: FilledButton(
                  onPressed: onRun,
                  style: FilledButton.styleFrom(
                    backgroundColor: StudioTokens.accentCyan,
                    foregroundColor: Colors.black,
                    padding: EdgeInsets.symmetric(
                      horizontal: micro ? 6 : 12,
                      vertical: micro ? 6 : 8,
                    ),
                  ),
                  child: Text(
                    actionLabel,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(
                      fontSize: micro ? 10 : 12,
                      fontWeight: FontWeight.w700,
                    ),
                  ),
                ),
              ),
              const SizedBox(height: 6),
              Text(
                statusLine,
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  color: usedNativeFfi
                      ? StudioTokens.accentMint
                      : StudioTokens.textSecondary,
                  fontSize: micro ? 9.5 : 10.5,
                  fontWeight: FontWeight.w600,
                ),
              ),
            ],
          );
        },
      ),
    ),
  );
}

/// Liquid Glass M25.1 Periodic Cubic Spline Hue/Sat/Lum Grading Curves card.
class HueCurvesGradeCard extends StatefulWidget {
  const HueCurvesGradeCard({super.key, this.engineService, this.localeCode = 'en'});
  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<HueCurvesGradeCard> createState() => _HueCurvesGradeCardState();
}

class _HueCurvesGradeCardState extends State<HueCurvesGradeCard> {
  double _hueShift = 0.08;
  double _satMult = 1.25;
  String _status = 'Offline Fallback · ΔH +0.08 · Sat 1.25x';
  bool _native = false;

  void _run() {
    final CapStudioEngineService? svc = widget.engineService;
    if (svc == null || !svc.isNativeLoaded) {
      setState(() {
        _native = false;
        _status =
            'Offline Fallback · ΔH ${_hueShift.toStringAsFixed(2)} · Sat ${_satMult.toStringAsFixed(2)}x';
      });
      return;
    }
    final HueCurvesGradeFfiResult r = svc.applyHueCurvesGrade(<String, Object?>{
      'hue_shift_turns': _hueShift,
      'sat_multiplier': _satMult,
    });
    setState(() {
      _native = true;
      _status = r.ok
          ? '● Rust FFI · WGSL OK · LUT Δ${r.cpuLutMaxDiffLsb} LSB · max Δ${r.maxChannelDeltaLsb}'
          : 'Error: ${r.error ?? 'Hue Curves FFI failed'}';
    });
  }

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n t = CapStudioL10n(widget.localeCode);
    return buildM25GlassShell(
      cardKey: const ValueKey<String>('m25_hue_curves_card'),
      semanticsLabel: t.t('m25_hue_title'),
      title: t.t('m25_hue_title'),
      subtitle: t.t('m25_hue_subtitle'),
      actionLabel: t.t('m25_hue_action'),
      statusLine: _status,
      usedNativeFfi: _native,
      onRun: _run,
      controls: <Widget>[
        Slider(
          value: _hueShift,
          min: -0.5,
          max: 0.5,
          onChanged: (double v) => setState(() => _hueShift = v),
        ),
        Slider(
          value: _satMult,
          min: 0.0,
          max: 2.5,
          onChanged: (double v) => setState(() => _satMult = v),
        ),
      ],
    );
  }
}

/// Liquid Glass M25.2 Roto Cubic Bézier Spline & Feathered Mask Rasterizer card.
class RotoBezierMaskCard extends StatefulWidget {
  const RotoBezierMaskCard({super.key, this.engineService, this.localeCode = 'en'});
  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<RotoBezierMaskCard> createState() => _RotoBezierMaskCardState();
}

class _RotoBezierMaskCardState extends State<RotoBezierMaskCard> {
  double _featherPx = 2.0;
  bool _evenOdd = false;
  String _status = 'Offline Fallback · Feather 2.0px · NonZero';
  bool _native = false;

  void _run() {
    final CapStudioEngineService? svc = widget.engineService;
    if (svc == null || !svc.isNativeLoaded) {
      setState(() {
        _native = false;
        _status =
            'Offline Fallback · Feather ${_featherPx.toStringAsFixed(1)}px · ${_evenOdd ? 'EvenOdd' : 'NonZero'}';
      });
      return;
    }
    final RotoBezierMaskFfiResult r = svc.rasterizeRotoBezierMask(<String, Object?>{
      'inner_feather_px': _featherPx,
      'outer_feather_px': _featherPx,
      'fill_rule': _evenOdd ? 'even_odd' : 'non_zero',
    });
    setState(() {
      _native = true;
      _status = r.ok
          ? '● Rust FFI · cov ${(r.coverageRatio * 100).toStringAsFixed(1)}% · ${r.featheredPixelCount} soft px'
          : 'Error: ${r.error ?? 'Roto Bézier FFI failed'}';
    });
  }

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n t = CapStudioL10n(widget.localeCode);
    return buildM25GlassShell(
      cardKey: const ValueKey<String>('m25_roto_bezier_card'),
      semanticsLabel: t.t('m25_roto_title'),
      title: t.t('m25_roto_title'),
      subtitle: t.t('m25_roto_subtitle'),
      actionLabel: t.t('m25_roto_action'),
      statusLine: _status,
      usedNativeFfi: _native,
      onRun: _run,
      controls: <Widget>[
        Slider(
          value: _featherPx,
          min: 0.0,
          max: 12.0,
          divisions: 24,
          onChanged: (double v) => setState(() => _featherPx = v),
        ),
        Material(
          type: MaterialType.transparency,
          child: SwitchListTile.adaptive(
            dense: true,
            contentPadding: EdgeInsets.zero,
            title: const Text(
              'EvenOdd',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(fontSize: 11),
            ),
            value: _evenOdd,
            onChanged: (bool v) => setState(() => _evenOdd = v),
          ),
        ),
      ],
    );
  }
}
