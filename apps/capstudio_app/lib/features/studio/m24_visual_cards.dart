// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_glass.dart';

/// Shared helper to build responsive, overflow-free M24 Liquid Glass cards.
Widget buildM24GlassShell({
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
                    style: TextStyle(fontSize: micro ? 10 : 12, fontWeight: FontWeight.w700),
                  ),
                ),
              ),
              const SizedBox(height: 6),
              Text(
                statusLine,
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  color: usedNativeFfi ? StudioTokens.accentMint : StudioTokens.textSecondary,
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

/// Liquid Glass M24.1 Brown-Conrady Lens Distortion / Undistort card.
class LensDistortionCard extends StatefulWidget {
  const LensDistortionCard({super.key, this.engineService, this.localeCode = 'en'});
  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<LensDistortionCard> createState() => _LensDistortionCardState();
}

class _LensDistortionCardState extends State<LensDistortionCard> {
  double _k1 = -0.18;
  bool _autoCrop = true;
  String _status = 'Offline Fallback · k1=-0.18 · Auto-Crop';
  bool _native = false;

  void _run() {
    final CapStudioEngineService? svc = widget.engineService;
    if (svc == null || !svc.isNativeLoaded) {
      setState(() {
        _native = false;
        _status = 'Offline Fallback · k1=${_k1.toStringAsFixed(2)} · ${_autoCrop ? 'Auto-Crop' : 'Manual'}';
      });
      return;
    }
    final LensDistortionFfiResult r = svc.applyLensDistortion(<String, Object?>{
      'k1': _k1,
      'auto_crop_black_borders': _autoCrop,
    });
    setState(() {
      _native = true;
      _status = r.ok
          ? '● Rust FFI · zoom ${r.effectiveZoom.toStringAsFixed(2)}x · OOB ${r.outOfBoundsPixels}'
          : 'Error: ${r.error ?? 'Lens FFI failed'}';
    });
  }

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n t = CapStudioL10n(widget.localeCode);
    return buildM24GlassShell(
      cardKey: const ValueKey<String>('m24_lens_distortion_card'),
      semanticsLabel: t.t('m24_lens_title'),
      title: t.t('m24_lens_title'),
      subtitle: t.t('m24_lens_subtitle'),
      actionLabel: t.t('m24_lens_action'),
      statusLine: _status,
      usedNativeFfi: _native,
      onRun: _run,
      controls: <Widget>[
        Slider(
          value: _k1,
          min: -0.5,
          max: 0.5,
          onChanged: (double v) => setState(() => _k1 = v),
        ),
        Material(type: MaterialType.transparency, child: SwitchListTile.adaptive(
          dense: true,
          contentPadding: EdgeInsets.zero,
          title: const Text('Auto-Crop', maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(fontSize: 11)),
          value: _autoCrop,
          onChanged: (bool v) => setState(() => _autoCrop = v),
        )),
      ],
    );
  }
}

/// Liquid Glass M24.2 Fast O(N) Guided Image Filter Matte Refiner card.
class GuidedMatteRefineCard extends StatefulWidget {
  const GuidedMatteRefineCard({super.key, this.engineService, this.localeCode = 'en'});
  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<GuidedMatteRefineCard> createState() => _GuidedMatteRefineCardState();
}

class _GuidedMatteRefineCardState extends State<GuidedMatteRefineCard> {
  double _radius = 4.0;
  String _status = 'Offline Fallback · r=4 · RGB';
  bool _native = false;

  void _run() {
    final CapStudioEngineService? svc = widget.engineService;
    if (svc == null || !svc.isNativeLoaded) {
      setState(() {
        _native = false;
        _status = 'Offline Fallback · r=${_radius.round()} · RGB';
      });
      return;
    }
    final GuidedMatteFfiResult r = svc.refineGuidedMatte(<String, Object?>{
      'radius': _radius.round(),
      'guidance_mode': 'rgb',
    });
    setState(() {
      _native = true;
      _status = r.ok
          ? '● Rust FFI · Δα ${r.meanAbsDelta.toStringAsFixed(3)} · edge ${(r.softEdgeRatio * 100).toStringAsFixed(1)}%'
          : 'Error: ${r.error ?? 'Guided Matte FFI failed'}';
    });
  }

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n t = CapStudioL10n(widget.localeCode);
    return buildM24GlassShell(
      cardKey: const ValueKey<String>('m24_guided_matte_card'),
      semanticsLabel: t.t('m24_matte_title'),
      title: t.t('m24_matte_title'),
      subtitle: t.t('m24_matte_subtitle'),
      actionLabel: t.t('m24_matte_action'),
      statusLine: _status,
      usedNativeFfi: _native,
      onRun: _run,
      controls: <Widget>[
        Slider(
          value: _radius,
          min: 1.0,
          max: 16.0,
          divisions: 15,
          onChanged: (double v) => setState(() => _radius = v),
        ),
      ],
    );
  }
}
