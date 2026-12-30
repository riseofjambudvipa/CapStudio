// SPDX-License-Identifier: Apache-2.0
// Responsive Transitions Gallery v2, Speed Ramp & 9:16 Safe-Zone Card.

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';
import 'spring_motion_physics_section.dart';

class TransitionsGalleryV2Card extends StatefulWidget {
  const TransitionsGalleryV2Card({
    super.key,
    required this.engine,
    required this.l10n,
  });

  final CapStudioEngineService engine;
  final CapStudioL10n l10n;

  @override
  State<TransitionsGalleryV2Card> createState() =>
      _TransitionsGalleryV2CardState();
}

class _TransitionsGalleryV2CardState extends State<TransitionsGalleryV2Card> {
  ProTransitionEvalResult? _transition;
  SpeedRampEvalResult? _ramp;
  VRollSafeZoneResult? _safeZone;

  void _runTransition() {
    setState(() {
      _transition = widget.engine.evaluateProTransition(
        preset: 'spin_swirl',
        progress: 0.5,
      );
    });
  }

  void _runSpeedRamp() {
    setState(() {
      _ramp = widget.engine.evaluateSpeedRamp(
        preset: 'hero_time',
        durationMs: 4000,
      );
    });
  }

  void _runSafeZone() {
    setState(() {
      _safeZone = widget.engine.validateVRollSafeZone();
    });
  }

  @override
  Widget build(BuildContext context) {
    return Card(
      margin: const EdgeInsets.symmetric(vertical: 6),
      child: Padding(
        padding: const EdgeInsets.all(12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          mainAxisSize: MainAxisSize.min,
          children: [
            Text(
              widget.l10n.t('m30_transitions_title'),
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: Theme.of(context).textTheme.titleMedium,
            ),
            const SizedBox(height: 4),
            Text(
              widget.l10n.t('m30_transitions_sub'),
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: Theme.of(context).textTheme.bodySmall,
            ),
            const SizedBox(height: 8),
            Wrap(
              spacing: 8,
              runSpacing: 8,
              children: [
                FilledButton.tonal(
                  onPressed: _runTransition,
                  child: Text(
                    widget.l10n.t('m30_run_transition'),
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
                FilledButton.tonal(
                  onPressed: _runSpeedRamp,
                  child: Text(
                    widget.l10n.t('m30_run_speed_ramp'),
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
                FilledButton.tonal(
                  onPressed: _runSafeZone,
                  child: Text(
                    widget.l10n.t('m30_run_safe_zone'),
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
              ],
            ),
            if (_transition != null) ...[
              const SizedBox(height: 6),
              Text(
                '${_transition!.preset} • ${_transition!.uniformBytes}B • 0-LSB=${_transition!.identityVerified}',
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
              ),
            ],
            if (_ramp != null) ...[
              const SizedBox(height: 4),
              Text(
                '${_ramp!.preset} • peak ${_ramp!.peakSpeed.toStringAsFixed(2)}x • blur ${_ramp!.maxBlurRadiusPx.toStringAsFixed(1)}px',
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
              ),
            ],
            if (_safeZone != null) ...[
              const SizedBox(height: 4),
              Text(
                '9:16 Safe=${_safeZone!.safeZoneVerified} • y=${_safeZone!.clampedY.toStringAsFixed(2)}',
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
              ),
            ],
            const SizedBox(height: 10),
            SpringMotionPhysicsSection(engine: widget.engine),
          ],
        ),
      ),
    );
  }
}
