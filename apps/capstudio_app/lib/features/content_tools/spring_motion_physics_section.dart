// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';

/// Preset options for analytical spring-physics kinetic motion graphics.
enum SpringMotionPreset {
  safeLowerThird('safe_lower_third', 'Lower Third', 100.0, 12.0, 180.0),
  kineticPop('kinetic_pop', 'Kinetic Pop', 180.0, 14.0, 180.0),
  cinematicGlide('cinematic_glide', 'Cinematic', 75.0, 16.0, 270.0);

  const SpringMotionPreset(
    this.kind,
    this.label,
    this.defaultStiffness,
    this.defaultDamping,
    this.defaultShutterDeg,
  );

  final String kind;
  final String label;
  final double defaultStiffness;
  final double defaultDamping;
  final double defaultShutterDeg;
}

/// Evaluates spring-physics kinetic graphics and shutter-angle motion blur via native FFI.
class SpringMotionPhysicsSection extends StatefulWidget {
  const SpringMotionPhysicsSection({
    super.key,
    required this.engine,
  });

  final CapStudioEngineService engine;

  @override
  State<SpringMotionPhysicsSection> createState() =>
      _SpringMotionPhysicsSectionState();
}

class _SpringMotionPhysicsSectionState
    extends State<SpringMotionPhysicsSection> {
  SpringMotionPreset _preset = SpringMotionPreset.safeLowerThird;
  double _stiffness = SpringMotionPreset.safeLowerThird.defaultStiffness;
  double _damping = SpringMotionPreset.safeLowerThird.defaultDamping;
  double _shutterAngleDeg = SpringMotionPreset.safeLowerThird.defaultShutterDeg;
  Map<String, Object?>? _result;

  void _selectPreset(SpringMotionPreset preset) {
    setState(() {
      _preset = preset;
      _stiffness = preset.defaultStiffness;
      _damping = preset.defaultDamping;
      _shutterAngleDeg = preset.defaultShutterDeg;
    });
    _evaluate();
  }

  void _evaluate() {
    setState(() {
      _result = widget.engine.evalSpringMotion(
        kind: _preset.kind,
        stiffness: _stiffness,
        damping: _damping,
        timeSec: 0.25,
        shutterAngleDeg: _shutterAngleDeg,
      );
    });
  }

  String _formatSummary(Map<String, Object?> res) {
    final bool ok = res['ok'] == true;
    final String mode = (res['mode'] ?? (ok ? 'native_ffi' : 'dry_run')).toString();
    final Object? pos = res['position'] ?? res['value'] ?? res['displacement'];
    final Object? blur = res['blur_radius_px'] ?? res['shutter_blur_px'];
    final String posPart = pos is num ? ' · pos ${pos.toStringAsFixed(2)}' : '';
    final String blurPart = blur is num ? ' · blur ${blur.toStringAsFixed(1)}px' : '';
    return '${_preset.label} · $mode$posPart$blurPart';
  }

  @override
  Widget build(BuildContext context) {
    final StudioGlassTheme glass = StudioGlassTheme.of(context);
    final Color accentInk = adaptiveAccentInk(context);
    final Color okInk = adaptiveAccentInk(context, StudioTokens.accentMint);
    final Map<String, Object?>? res = _result;
    final bool isLive = res != null && res['ok'] == true;

    return Semantics(
      container: true,
      label: 'Spring Motion Physics and Shutter Blur',
      child: StudioGlassPanel(
        key: const ValueKey<String>('spring_motion_physics_section'),
        radius: 12,
        padding: const EdgeInsets.all(10),
        blurSigma: 0,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          mainAxisSize: MainAxisSize.min,
          children: <Widget>[
            Wrap(
              alignment: WrapAlignment.spaceBetween,
              crossAxisAlignment: WrapCrossAlignment.center,
              spacing: 6,
              runSpacing: 4,
              children: <Widget>[
                Text(
                  'Spring Motion Physics',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    color: glass.textPrimary,
                    fontSize: 12,
                    fontWeight: FontWeight.w700,
                  ),
                ),
                StudioBadgePill(
                  key: const ValueKey<String>('spring_motion_mode_badge'),
                  label: isLive ? 'Live Rust FFI' : 'Spring Engine',
                  accent: isLive ? StudioTokens.accentMint : StudioTokens.accentCyan,
                ),
              ],
            ),
            const SizedBox(height: 6),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: SpringMotionPreset.values.map((SpringMotionPreset p) {
                final bool active = _preset == p;
                return Semantics(
                  button: true,
                  selected: active,
                  label: 'Spring preset ${p.label}',
                  child: FittedBox(
                    fit: BoxFit.scaleDown,
                    alignment: AlignmentDirectional.centerStart,
                    child: StudioGlassActionChip(
                      key: ValueKey<String>('spring_preset_${p.kind}'),
                      icon: Icons.animation_rounded,
                      label: p.label,
                      active: active,
                      onTap: () => _selectPreset(p),
                    ),
                  ),
                );
              }).toList(growable: false),
            ),
            const SizedBox(height: 6),
            _SpringSliderRow(
              key: const ValueKey<String>('spring_stiffness_slider'),
              label: 'Stiffness',
              valueText: _stiffness.toStringAsFixed(0),
              value: _stiffness,
              min: 40.0,
              max: 240.0,
              textColor: glass.textSecondary,
              valueColor: accentInk,
              onChanged: (double v) => setState(() => _stiffness = v),
            ),
            _SpringSliderRow(
              key: const ValueKey<String>('spring_damping_slider'),
              label: 'Damping',
              valueText: _damping.toStringAsFixed(1),
              value: _damping,
              min: 4.0,
              max: 30.0,
              textColor: glass.textSecondary,
              valueColor: accentInk,
              onChanged: (double v) => setState(() => _damping = v),
            ),
            _SpringSliderRow(
              key: const ValueKey<String>('spring_shutter_slider'),
              label: 'Shutter Angle',
              valueText: '${_shutterAngleDeg.toStringAsFixed(0)}°',
              value: _shutterAngleDeg,
              min: 45.0,
              max: 360.0,
              textColor: glass.textSecondary,
              valueColor: accentInk,
              onChanged: (double v) => setState(() => _shutterAngleDeg = v),
            ),
            const SizedBox(height: 4),
            Wrap(
              spacing: 8,
              runSpacing: 6,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: <Widget>[
                FilledButton.tonal(
                  key: const ValueKey<String>('spring_motion_eval_btn'),
                  onPressed: _evaluate,
                  child: const Text(
                    'Evaluate Spring',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
                if (res != null)
                  Text(
                    _formatSummary(res),
                    key: const ValueKey<String>('spring_motion_result_text'),
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(
                      color: isLive ? okInk : glass.textSecondary,
                      fontSize: 11,
                      fontWeight: FontWeight.w600,
                    ),
                  ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}

class _SpringSliderRow extends StatelessWidget {
  const _SpringSliderRow({
    super.key,
    required this.label,
    required this.valueText,
    required this.value,
    required this.min,
    required this.max,
    required this.textColor,
    required this.valueColor,
    required this.onChanged,
  });

  final String label;
  final String valueText;
  final double value;
  final double min;
  final double max;
  final Color textColor;
  final Color valueColor;
  final ValueChanged<double> onChanged;

  @override
  Widget build(BuildContext context) {
    return Column(
      mainAxisSize: MainAxisSize.min,
      children: <Widget>[
        Row(
          children: <Widget>[
            Expanded(
              child: Text(
                label,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  color: textColor,
                  fontSize: 11,
                  fontWeight: FontWeight.w600,
                ),
              ),
            ),
            const SizedBox(width: 6),
            Text(
              valueText,
              style: TextStyle(
                color: valueColor,
                fontSize: 10.5,
                fontWeight: FontWeight.w700,
              ),
            ),
          ],
        ),
        Semantics(
          slider: true,
          label: label,
          value: valueText,
          child: Slider(
            value: value.clamp(min, max),
            min: min,
            max: max,
            semanticFormatterCallback: (_) => valueText,
            onChanged: onChanged,
          ),
        ),
      ],
    );
  }
}
