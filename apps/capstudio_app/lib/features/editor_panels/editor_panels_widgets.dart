// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'editor_panels_broll_widgets.dart';
import 'editor_panels_controller.dart';

export 'editor_panels_broll_widgets.dart';

/// Gallery card for 12 inter-scene transition presets and duration slider.
class TransitionsGalleryCard extends StatelessWidget {
  /// Creates a [TransitionsGalleryCard].
  const TransitionsGalleryCard({
    super.key,
    required this.controller,
    required this.isMicro,
  });
  final EditorPanelsController controller;
  final bool isMicro;
  @override
  Widget build(BuildContext context) {
    final TextTheme text = Theme.of(context).textTheme;
    final TransitionPreset active = controller.selectedTransition;
    return Card(
      margin: EdgeInsets.zero,
      child: Padding(
        padding: EdgeInsets.all(isMicro ? 6 : 12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            Text(
              'Transitions (${kTransitionPresets.length})',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: isMicro ? text.labelLarge : text.titleMedium,
            ),
            const SizedBox(height: 4),
            Text(
              '${active.name} · ${controller.transitionDurationMs} ms',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: text.bodySmall,
            ),
            Semantics(
              slider: true,
              label: 'Transition duration',
              value: '${controller.transitionDurationMs} ms',
              child: Slider(
                key: const Key('transition_duration_slider'),
                value: controller.transitionDurationMs.toDouble(),
                min: EditorPanelsController.minTransitionDurationMs.toDouble(),
                max: EditorPanelsController.maxTransitionDurationMs.toDouble(),
                divisions: 40,
                semanticFormatterCallback: (double v) => '${v.round()} ms',
                onChanged: active.id == 'none'
                    ? null
                    : (double v) => controller.setTransitionDurationMs(v.round()),
              ),
            ),
            Wrap(
              spacing: 4,
              runSpacing: 4,
              children: <Widget>[
                for (final TransitionPreset preset in kTransitionPresets)
                  ChoiceChip(
                    key: Key('transition_preset_${preset.id}'),
                    avatar: isMicro ? null : Icon(preset.icon, size: 16),
                    label: Text(preset.name),
                    selected: controller.selectedTransitionId == preset.id,
                    visualDensity: VisualDensity.compact,
                    onSelected: (_) => controller.selectTransition(preset.id),
                  ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}

/// Gallery card for 8 camera zoom presets (Ken Burns, Punch-In, Whip-Zoom).
class CameraZoomGalleryCard extends StatelessWidget {
  /// Creates a [CameraZoomGalleryCard].
  const CameraZoomGalleryCard({
    super.key,
    required this.controller,
    required this.isMicro,
  });
  final EditorPanelsController controller;
  final bool isMicro;
  @override
  Widget build(BuildContext context) {
    final TextTheme text = Theme.of(context).textTheme;
    final CameraZoomPreset active = controller.selectedZoom;
    return Card(
      margin: EdgeInsets.zero,
      child: Padding(
        padding: EdgeInsets.all(isMicro ? 6 : 12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            Text(
              'Camera Zoom (${kCameraZoomPresets.length})',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: isMicro ? text.labelLarge : text.titleMedium,
            ),
            const SizedBox(height: 4),
            Text(
              '${active.name} · ${active.scale.toStringAsFixed(2)}x (${active.category})',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: text.bodySmall,
            ),
            const SizedBox(height: 8),
            Wrap(
              spacing: 4,
              runSpacing: 4,
              children: <Widget>[
                for (final CameraZoomPreset preset in kCameraZoomPresets)
                  ChoiceChip(
                    key: Key('zoom_preset_${preset.id}'),
                    avatar: isMicro ? null : Icon(preset.icon, size: 16),
                    label: Text(preset.name),
                    selected: controller.selectedZoomId == preset.id,
                    visualDensity: VisualDensity.compact,
                    onSelected: (_) => controller.selectZoom(preset.id),
                  ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}

/// Hook Title overlay editor card with text, badge, duration, and safe-zone controls.
class HookTitleEditorCard extends StatelessWidget {
  /// Creates a [HookTitleEditorCard].
  const HookTitleEditorCard({
    super.key,
    required this.controller,
    required this.textController,
    required this.badgeController,
    required this.isMicro,
  });

  final EditorPanelsController controller;
  final TextEditingController textController;
  final TextEditingController badgeController;
  final bool isMicro;

  @override
  Widget build(BuildContext context) {
    final ColorScheme colors = Theme.of(context).colorScheme;
    final TextTheme text = Theme.of(context).textTheme;
    final HookTitleSettings hook = controller.hookTitle;

    return Card(
      margin: EdgeInsets.zero,
      child: Padding(
        padding: EdgeInsets.all(isMicro ? 6 : 12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            Wrap(
              spacing: 6,
              runSpacing: 4,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: <Widget>[
                Text(
                  'Hook Title',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: isMicro ? text.labelLarge : text.titleMedium,
                ),
                Switch(
                  key: const Key('hook_enabled_switch'),
                  value: hook.isEnabled,
                  onChanged: controller.setHookEnabled,
                ),
                OutlinedButton(
                  key: const Key('hook_reset_button'),
                  style: compactPanelButtonStyle(isMicro),
                  onPressed: () {
                    controller.resetHookTitle();
                    textController.text = controller.hookTitle.text;
                    badgeController.text = controller.hookTitle.badge;
                  },
                  child: const Text('Reset'),
                ),
              ],
            ),
            const SizedBox(height: 8),
            TextField(
              key: const Key('hook_text_field'),
              controller: textController,
              onChanged: controller.setHookText,
              decoration: InputDecoration(
                isDense: true,
                border: const OutlineInputBorder(),
                labelText: 'Headline',
                contentPadding: EdgeInsets.symmetric(
                  horizontal: isMicro ? 6 : 10,
                  vertical: isMicro ? 6 : 10,
                ),
              ),
            ),
            const SizedBox(height: 8),
            TextField(
              key: const Key('hook_badge_field'),
              controller: badgeController,
              onChanged: controller.setHookBadge,
              decoration: InputDecoration(
                isDense: true,
                border: const OutlineInputBorder(),
                labelText: 'Badge',
                contentPadding: EdgeInsets.symmetric(
                  horizontal: isMicro ? 6 : 10,
                  vertical: isMicro ? 6 : 10,
                ),
              ),
            ),
            const SizedBox(height: 8),
            Text(
              'Duration: ${(hook.durationMs / 1000).toStringAsFixed(1)}s (${hook.durationMs} ms)',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: text.bodySmall,
            ),
            Semantics(
              slider: true,
              label: 'Hook title duration',
              value: '${(hook.durationMs / 1000).toStringAsFixed(1)}s',
              child: Slider(
                key: const Key('hook_duration_slider'),
                value: hook.durationMs.toDouble(),
                min: EditorPanelsController.minHookDurationMs.toDouble(),
                max: EditorPanelsController.maxHookDurationMs.toDouble(),
                divisions: 29,
                semanticFormatterCallback: (double v) => '${(v / 1000).toStringAsFixed(1)}s',
                onChanged: (double v) => controller.setHookDurationMs(v.round()),
              ),
            ),
            Text('Safe Zone', style: text.labelMedium),
            const SizedBox(height: 4),
            Wrap(
              spacing: 4,
              runSpacing: 4,
              children: <Widget>[
                for (final HookSafeZone zone in HookSafeZone.values)
                  ChoiceChip(
                    key: Key('hook_zone_${zone.name}'),
                    label: Text(zone.label),
                    selected: hook.safeZone == zone,
                    visualDensity: VisualDensity.compact,
                    onSelected: (_) => controller.setHookSafeZone(zone),
                  ),
              ],
            ),
            const SizedBox(height: 8),
            Container(
              key: const Key('hook_preview_box'),
              padding: const EdgeInsets.all(8),
              decoration: BoxDecoration(
                color: colors.surfaceContainerHighest,
                borderRadius: BorderRadius.circular(8),
              ),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: <Widget>[
                  if (hook.badge.isNotEmpty)
                    Text(
                      hook.badge,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: text.labelSmall?.copyWith(color: colors.primary),
                    ),
                  Text(
                    hook.isEnabled ? hook.text : '(Hook Hidden)',
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                    style: isMicro ? text.labelMedium : text.titleSmall,
                  ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}

/// WGSL color grading and shader post-processing controls card.
class WgslEffectsCard extends StatelessWidget {
  /// Creates a [WgslEffectsCard].
  const WgslEffectsCard({
    super.key,
    required this.controller,
    required this.isMicro,
  });

  final EditorPanelsController controller;
  final bool isMicro;

  @override
  Widget build(BuildContext context) {
    final TextTheme text = Theme.of(context).textTheme;
    final WgslColorEffects fx = controller.wgslEffects;

    return Card(
      margin: EdgeInsets.zero,
      child: Padding(
        padding: EdgeInsets.all(isMicro ? 6 : 12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            Wrap(
              spacing: 6,
              runSpacing: 4,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: <Widget>[
                Text(
                  'WGSL Color & FX',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: isMicro ? text.labelLarge : text.titleMedium,
                ),
                OutlinedButton(
                  key: const Key('wgsl_reset_button'),
                  style: compactPanelButtonStyle(isMicro),
                  onPressed: fx.isDefault ? null : controller.resetWgslEffects,
                  child: const Text('Reset'),
                ),
              ],
            ),
            const SizedBox(height: 8),
            Text('LUT Preset', style: text.labelMedium),
            const SizedBox(height: 4),
            Wrap(
              spacing: 4,
              runSpacing: 4,
              children: <Widget>[
                for (final String lut in kWgslLutPresets)
                  ChoiceChip(
                    key: Key('wgsl_lut_$lut'),
                    label: Text(lut),
                    selected: fx.lutPreset == lut,
                    visualDensity: VisualDensity.compact,
                    onSelected: (_) => controller.setLutPreset(lut),
                  ),
              ],
            ),
            const SizedBox(height: 8),
            _ShaderSliderRow(
              sliderKey: const Key('wgsl_slider_exposure'),
              label: 'Exposure',
              valueLabel: fx.exposure.toStringAsFixed(2),
              value: fx.exposure,
              min: -2.0,
              max: 2.0,
              onChanged: controller.setExposure,
            ),
            _ShaderSliderRow(
              sliderKey: const Key('wgsl_slider_contrast'),
              label: 'Contrast',
              valueLabel: fx.contrast.toStringAsFixed(2),
              value: fx.contrast,
              min: 0.0,
              max: 2.0,
              onChanged: controller.setContrast,
            ),
            _ShaderSliderRow(
              sliderKey: const Key('wgsl_slider_saturation'),
              label: 'Saturation',
              valueLabel: fx.saturation.toStringAsFixed(2),
              value: fx.saturation,
              min: 0.0,
              max: 2.0,
              onChanged: controller.setSaturation,
            ),
            _ShaderSliderRow(
              sliderKey: const Key('wgsl_slider_vignette'),
              label: 'Vignette',
              valueLabel: '${(fx.vignette * 100).round()}%',
              value: fx.vignette,
              min: 0.0,
              max: 1.0,
              onChanged: controller.setVignette,
            ),
            _ShaderSliderRow(
              sliderKey: const Key('wgsl_slider_grain'),
              label: 'Grain',
              valueLabel: '${(fx.grain * 100).round()}%',
              value: fx.grain,
              min: 0.0,
              max: 1.0,
              onChanged: controller.setGrain,
            ),
          ],
        ),
      ),
    );
  }
}

class _ShaderSliderRow extends StatelessWidget {
  const _ShaderSliderRow({
    required this.sliderKey,
    required this.label,
    required this.valueLabel,
    required this.value,
    required this.min,
    required this.max,
    required this.onChanged,
  });

  final Key sliderKey;
  final String label;
  final String valueLabel;
  final double value;
  final double min;
  final double max;
  final ValueChanged<double> onChanged;

  @override
  Widget build(BuildContext context) {
    final TextTheme text = Theme.of(context).textTheme;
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
                style: text.bodySmall,
              ),
            ),
            Text(valueLabel, style: text.labelSmall),
          ],
        ),
        Semantics(
          slider: true,
          label: label,
          value: valueLabel,
          child: Slider(
            key: sliderKey,
            value: value,
            min: min,
            max: max,
            semanticFormatterCallback: (_) => valueLabel,
            onChanged: onChanged,
          ),
        ),
      ],
    );
  }
}
