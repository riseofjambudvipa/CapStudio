// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../../core/ffi/capstudio_engine_service.dart';
import '../../../core/l10n/capstudio_l10n.dart';
import '../../../core/theme/studio_glass.dart';

/// Shared helper to build responsive, overflow-free M26 Liquid Glass cards.
Widget buildM26GlassShell({
  required Key cardKey,
  required Key actionKey,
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
                maxLines: 2,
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
                  maxLines: 2,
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
                  key: actionKey,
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

/// Liquid Glass M26.1 Color Wheels & White Balance card (Bradford/CAT16 + LGG/Log).
class M26ColorWheelsCard extends StatefulWidget {
  const M26ColorWheelsCard({super.key, this.engineService, this.localeCode = 'en'});
  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<M26ColorWheelsCard> createState() => _M26ColorWheelsCardState();
}

class _M26ColorWheelsCardState extends State<M26ColorWheelsCard> {
  double _tempK = 6500.0;
  double _tintDuv = 0.0;
  bool _useCat16 = false;
  String _status = 'Offline Fallback · 6500K · Bradford · LGG 0.00';
  bool _native = false;

  void _run() {
    final String adapt = _useCat16 ? 'cat16' : 'bradford';
    final Map<String, Object?> req = <String, Object?>{
      'width': 64,
      'height': 64,
      'temperature_k': _tempK,
      'tint_duv': _tintDuv,
      'adaptation': adapt,
      'contrast': 1.0,
      'pivot': 0.18,
      'saturation': 1.0,
      'lift_y': 0.0,
      'gamma_y': 0.0,
      'gain_y': 0.0,
      'offset_y': 0.0,
      'log_shadow_y': 0.0,
      'log_midtone_y': 0.0,
      'log_highlight_y': 0.0,
    };
    final CapStudioEngineService? svc = widget.engineService;
    final ColorWheelsGradeResult r = svc == null
        ? ColorWheelsGradeResult.fallback(req)
        : svc.applyColorWheelsGrade(req);
    setState(() {
      _native = !r.isFallback && r.ok;
      _status = r.ok
          ? '${_native ? '● Rust FFI' : 'Offline Fallback'} · ${r.temperatureK.round()}K · ${r.adaptation.toUpperCase()} · ${r.pixelsProcessed} px'
          : 'Error: ${r.error ?? 'Color Wheels FFI failed'}';
    });
  }

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n t = CapStudioL10n(widget.localeCode);
    return buildM26GlassShell(
      cardKey: const ValueKey<String>('m26_color_wheels_card'),
      actionKey: const ValueKey<String>('m26_color_wheels_action'),
      semanticsLabel: t.t('m26_wheels_title'),
      title: t.t('m26_wheels_title'),
      subtitle: t.t('m26_wheels_subtitle'),
      actionLabel: t.t('m26_wheels_action'),
      statusLine: _status,
      usedNativeFfi: _native,
      onRun: _run,
      controls: <Widget>[
        Slider(
          value: _tempK,
          min: 2000.0,
          max: 12000.0,
          onChanged: (double v) => setState(() => _tempK = v),
        ),
        Slider(
          value: _tintDuv,
          min: -0.05,
          max: 0.05,
          onChanged: (double v) => setState(() => _tintDuv = v),
        ),
        Material(
          type: MaterialType.transparency,
          child: SwitchListTile.adaptive(
            dense: true,
            contentPadding: EdgeInsets.zero,
            title: const Text(
              'CAT16',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(fontSize: 11),
            ),
            value: _useCat16,
            onChanged: (bool v) => setState(() => _useCat16 = v),
          ),
        ),
      ],
    );
  }
}

/// Liquid Glass M26.2 Telea FMM Object Inpainting card.
class M26TeleaInpaintCard extends StatefulWidget {
  const M26TeleaInpaintCard({super.key, this.engineService, this.localeCode = 'en'});
  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<M26TeleaInpaintCard> createState() => _M26TeleaInpaintCardState();
}

class _M26TeleaInpaintCardState extends State<M26TeleaInpaintCard> {
  double _radius = 3.0;
  double _dilatePx = 1.0;
  String _status = 'Offline Fallback · r=3px · dilate=1px';
  bool _native = false;

  void _run() {
    final Map<String, Object?> req = <String, Object?>{
      'width': 64,
      'height': 64,
      'epsilon_radius': _radius.round(),
      'mask_dilate_px': _dilatePx.round(),
      'mask_threshold': 0.5,
    };
    final CapStudioEngineService? svc = widget.engineService;
    final TeleaInpaintResult r = svc == null
        ? TeleaInpaintResult.fallback(req)
        : svc.runTeleaInpaint(req);
    setState(() {
      _native = !r.isFallback && r.ok;
      _status = r.ok
          ? '${_native ? '● Rust FFI' : 'Offline Fallback'} · ${r.maskedPixels} masked · ROI ${r.roiPixels} px'
          : 'Error: ${r.error ?? 'Telea Inpaint FFI failed'}';
    });
  }

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n t = CapStudioL10n(widget.localeCode);
    return buildM26GlassShell(
      cardKey: const ValueKey<String>('m26_telea_inpaint_card'),
      actionKey: const ValueKey<String>('m26_telea_inpaint_action'),
      semanticsLabel: t.t('m26_telea_title'),
      title: t.t('m26_telea_title'),
      subtitle: t.t('m26_telea_subtitle'),
      actionLabel: t.t('m26_telea_action'),
      statusLine: _status,
      usedNativeFfi: _native,
      onRun: _run,
      controls: <Widget>[
        Slider(
          value: _radius,
          min: 1.0,
          max: 8.0,
          divisions: 7,
          onChanged: (double v) => setState(() => _radius = v),
        ),
        Slider(
          value: _dilatePx,
          min: 0.0,
          max: 5.0,
          divisions: 5,
          onChanged: (double v) => setState(() => _dilatePx = v),
        ),
      ],
    );
  }
}
