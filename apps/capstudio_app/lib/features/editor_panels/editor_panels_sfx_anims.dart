// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'editor_panels_controller.dart';

/// Immutable chip metadata for an emphasis animation or quick SFX cue.
class QuickFxOption {
  /// Creates a [QuickFxOption].
  const QuickFxOption({
    required this.id,
    required this.label,
    required this.icon,
  });

  final String id;
  final String label;
  final IconData icon;
}

/// Clean-room v1.0 emphasis animation presets.
const List<QuickFxOption> kEmphasisAnimPresets = <QuickFxOption>[
  QuickFxOption(
    id: 'punch_in',
    label: 'Punch In',
    icon: Icons.zoom_in,
  ),
  QuickFxOption(
    id: 'punch_out',
    label: 'Punch Out',
    icon: Icons.zoom_out,
  ),
  QuickFxOption(
    id: 'shake',
    label: 'Shake',
    icon: Icons.vibration,
  ),
  QuickFxOption(
    id: 'blur_pulse',
    label: 'Blur Pulse',
    icon: Icons.blur_on,
  ),
];

/// Clean-room v1.0 quick SFX trigger cues.
const List<QuickFxOption> kQuickSfxCues = <QuickFxOption>[
  QuickFxOption(
    id: 'whoosh',
    label: 'Whoosh',
    icon: Icons.air,
  ),
  QuickFxOption(
    id: 'pop',
    label: 'Pop',
    icon: Icons.bubble_chart_outlined,
  ),
  QuickFxOption(
    id: 'click',
    label: 'Click',
    icon: Icons.touch_app_outlined,
  ),
  QuickFxOption(
    id: 'ding',
    label: 'Ding',
    icon: Icons.notifications_active_outlined,
  ),
  QuickFxOption(
    id: 'riser',
    label: 'Riser',
    icon: Icons.trending_up,
  ),
  QuickFxOption(
    id: 'boom',
    label: 'Boom',
    icon: Icons.graphic_eq,
  ),
];

/// Responsive card offering v1.0 emphasis animations and quick SFX triggers.
class QuickAnimationsSfxCard extends StatelessWidget {
  /// Creates a [QuickAnimationsSfxCard].
  const QuickAnimationsSfxCard({
    super.key,
    required this.controller,
    required this.isMicro,
    this.onSfxTriggered,
    this.onAnimSelected,
  });

  final EditorPanelsController controller;
  final bool isMicro;
  final ValueChanged<String>? onSfxTriggered;
  final ValueChanged<String>? onAnimSelected;

  @override
  Widget build(BuildContext context) {
    final TextTheme text = Theme.of(context).textTheme;
    return Card(
      margin: EdgeInsets.zero,
      child: Padding(
        padding: EdgeInsets.all(isMicro ? 6 : 12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            Text(
              'Animations & SFX',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: isMicro ? text.labelLarge : text.titleMedium,
            ),
            const SizedBox(height: 8),
            Text(
              'Emphasis Animations (${kEmphasisAnimPresets.length})',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: text.labelMedium,
            ),
            const SizedBox(height: 4),
            Wrap(
              spacing: 4,
              runSpacing: 4,
              children: <Widget>[
                for (final QuickFxOption preset in kEmphasisAnimPresets)
                  ChoiceChip(
                    key: Key('fx_anim_${preset.id}'),
                    avatar: isMicro ? null : Icon(preset.icon, size: 16),
                    label: Text(preset.label),
                    selected: controller.selectedEmphasisAnim == preset.id,
                    visualDensity: VisualDensity.compact,
                    onSelected: (_) {
                      controller.setSelectedEmphasisAnim(preset.id);
                      onAnimSelected?.call(preset.id);
                    },
                  ),
              ],
            ),
            const SizedBox(height: 10),
            Text(
              'Quick SFX (${kQuickSfxCues.length})',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: text.labelMedium,
            ),
            const SizedBox(height: 4),
            Wrap(
              spacing: 4,
              runSpacing: 4,
              children: <Widget>[
                for (final QuickFxOption cue in kQuickSfxCues)
                  ChoiceChip(
                    key: Key('fx_sfx_${cue.id}'),
                    avatar: isMicro ? null : Icon(cue.icon, size: 16),
                    label: Text(cue.label),
                    selected: controller.selectedSfxCue == cue.id,
                    visualDensity: VisualDensity.compact,
                    onSelected: (_) {
                      controller.setSelectedSfxCue(cue.id);
                      onSfxTriggered?.call(cue.id);
                    },
                  ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}
