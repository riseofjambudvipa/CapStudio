// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'export_studio_controller.dart';

part 'export_studio_queue_card.dart';
/// Audio Mastering & Voice Ducking card (`-14`/`-16`/`-24` LUFS, ducking dB, true-peak).
class AudioMasteringCard extends StatelessWidget {
  const AudioMasteringCard({super.key, required this.controller, required this.isMicro});

  final ExportStudioController controller;
  final bool isMicro;

  @override
  Widget build(BuildContext context) {
    final TextTheme text = Theme.of(context).textTheme;
    final ColorScheme colors = Theme.of(context).colorScheme;
    return Card(
      key: const Key('export_audio_mastering_card'),
      child: Padding(
        padding: EdgeInsets.all(isMicro ? 6 : 14),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            _CardHeader(
              icon: Icons.graphic_eq_rounded,
              title: isMicro ? 'Audio' : 'Audio Mastering & Ducking',
              badge: controller.lufsTarget.label,
              isMicro: isMicro,
            ),
            SizedBox(height: isMicro ? 6 : 10),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: AudioLufsTarget.values
                  .map((AudioLufsTarget target) => ChoiceChip(
                        key: Key('export_lufs_${target.lufs.toInt()}'),
                        label: Text(target.label),
                        selected: controller.lufsTarget == target,
                        onSelected: (_) => controller.setLufsTarget(target),
                      ))
                  .toList(),
            ),
            SizedBox(height: isMicro ? 4 : 8),
            Text(
              'Ducking: ${controller.duckingDb.toStringAsFixed(1)} dB',
              style: text.bodySmall?.copyWith(color: colors.onSurfaceVariant),
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
            ),
            Slider(
              key: const Key('export_ducking_slider'),
              value: controller.duckingDb,
              min: ExportStudioController.minDuckingDb,
              max: ExportStudioController.maxDuckingDb,
              divisions: 48,
              semanticFormatterCallback: (double v) => '${v.toStringAsFixed(1)} dB',
              onChanged: controller.setDuckingDb,
            ),
            Text(
              'True-Peak: ${controller.truePeakCeilingDb.toStringAsFixed(1)} dBTP',
              style: text.bodySmall?.copyWith(color: colors.onSurfaceVariant),
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
            ),
            Slider(
              key: const Key('export_true_peak_slider'),
              value: controller.truePeakCeilingDb,
              min: ExportStudioController.minTruePeakDb,
              max: ExportStudioController.maxTruePeakDb,
              divisions: 29,
              semanticFormatterCallback: (double v) => '${v.toStringAsFixed(1)} dBTP',
              onChanged: controller.setTruePeakCeilingDb,
            ),
            Wrap(
              spacing: 8,
              runSpacing: 6,
              children: <Widget>[
                FilterChip(
                  key: const Key('export_studio_sound_chip'),
                  label: Text(isMicro ? 'Studio' : 'AI Studio Sound'),
                  selected: controller.studioSoundEnabled,
                  onSelected: controller.setStudioSoundEnabled,
                ),
                FilterChip(
                  key: const Key('export_crossfade_chip'),
                  label: Text(isMicro ? 'X-Fade' : 'Anti-Click Crossfade'),
                  selected: controller.audioCrossfadeEnabled,
                  onSelected: controller.setAudioCrossfadeEnabled,
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}

/// Auto-Reframe aspect ratio (`16:9`, `9:16`, `1:1`, `4:5`) and framing mode card.
class AutoReframeCard extends StatelessWidget {
  const AutoReframeCard({super.key, required this.controller, required this.isMicro});

  final ExportStudioController controller;
  final bool isMicro;

  @override
  Widget build(BuildContext context) {
    final (int w, int h) = controller.resolvedDimensions;
    return Card(
      key: const Key('export_auto_reframe_card'),
      child: Padding(
        padding: EdgeInsets.all(isMicro ? 6 : 14),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            _CardHeader(
              icon: Icons.aspect_ratio_rounded,
              title: isMicro ? 'Reframe' : 'Auto-Reframe Canvas',
              badge: '${w}x$h',
              isMicro: isMicro,
            ),
            SizedBox(height: isMicro ? 6 : 10),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: AutoReframeAspect.values
                  .map((AutoReframeAspect ratio) => ChoiceChip(
                        key: Key('export_aspect_${ratio.id}'),
                        label: Text(ratio.label),
                        selected: controller.aspectRatio == ratio,
                        onSelected: (_) => controller.setAspectRatio(ratio),
                      ))
                  .toList(),
            ),
            SizedBox(height: isMicro ? 6 : 10),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: AutoReframeMode.values
                  .map((AutoReframeMode mode) => ChoiceChip(
                        key: Key('export_reframe_mode_${mode.name}'),
                        label: Text(isMicro ? mode.label.split(' ').first : mode.label),
                        selected: controller.reframeMode == mode,
                        onSelected: (_) => controller.setReframeMode(mode),
                      ))
                  .toList(),
            ),
          ],
        ),
      ),
    );
  }
}

/// Subtitle export options (`.srt`/`.vtt`/`.ass` + burn-in) and `.capstudio` bundle card.
class SubtitleAndBundleCard extends StatelessWidget {
  const SubtitleAndBundleCard({
    super.key,
    required this.controller,
    required this.isMicro,
    required this.onInspectBundle,
  });

  final ExportStudioController controller;
  final bool isMicro;
  final VoidCallback onInspectBundle;

  @override
  Widget build(BuildContext context) {
    final TextTheme text = Theme.of(context).textTheme;
    final ColorScheme colors = Theme.of(context).colorScheme;
    return Card(
      key: const Key('export_subtitle_bundle_card'),
      child: Padding(
        padding: EdgeInsets.all(isMicro ? 6 : 14),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            _CardHeader(
              icon: Icons.subtitles_rounded,
              title: isMicro ? 'Subs & Bundle' : 'Subtitles & .capstudio Bundle',
              badge: controller.subtitleFormat.extension,
              isMicro: isMicro,
            ),
            SizedBox(height: isMicro ? 6 : 10),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: SubtitleExportFormat.values
                  .map((SubtitleExportFormat fmt) => ChoiceChip(
                        key: Key('export_subtitle_${fmt.name}'),
                        label: Text(fmt.extension),
                        selected: controller.subtitleFormat == fmt,
                        onSelected: (_) => controller.setSubtitleFormat(fmt),
                      ))
                  .toList(),
            ),
            SizedBox(height: isMicro ? 6 : 8),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: <Widget>[
                FilterChip(
                  key: const Key('export_burn_in_chip'),
                  label: Text(isMicro ? 'Burn-In' : 'Burn-In Captions'),
                  selected: controller.burnInSubtitles,
                  onSelected: controller.setBurnInSubtitles,
                ),
                OutlinedButton(
                  key: const Key('export_bundle_manifest_button'),
                  onPressed: onInspectBundle,
                  child: Text(
                    isMicro ? 'Bundle' : 'Export / Validate .capstudio',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
              ],
            ),
            SizedBox(height: isMicro ? 4 : 8),
            Container(
              padding: EdgeInsets.all(isMicro ? 4 : 8),
              decoration: BoxDecoration(
                color: colors.surfaceContainerHighest,
                borderRadius: BorderRadius.circular(8),
              ),
              child: Text(
                controller.buildSubtitlePreview(),
                key: const Key('export_subtitle_preview_text'),
                style: text.bodySmall?.copyWith(fontFamily: 'monospace'),
                maxLines: isMicro ? 2 : 4,
                overflow: TextOverflow.ellipsis,
              ),
            ),
          ],
        ),
      ),
    );
  }
}

class _CardHeader extends StatelessWidget {
  const _CardHeader({
    required this.icon,
    required this.title,
    required this.badge,
    required this.isMicro,
  });

  final IconData icon;
  final String title;
  final String badge;
  final bool isMicro;

  @override
  Widget build(BuildContext context) {
    final TextTheme text = Theme.of(context).textTheme;
    final ColorScheme colors = Theme.of(context).colorScheme;
    return Row(
      children: <Widget>[
        Icon(icon, size: isMicro ? 14 : 18, color: colors.primary),
        const SizedBox(width: 6),
        Expanded(
          child: Text(
            title,
            style: isMicro ? text.labelMedium : text.titleSmall,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
          ),
        ),
        if (!isMicro) ...<Widget>[
          const SizedBox(width: 6),
          Container(
            padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
            decoration: BoxDecoration(
              color: colors.primaryContainer,
              borderRadius: BorderRadius.circular(6),
            ),
            child: Text(
              badge,
              style: text.labelSmall?.copyWith(color: colors.onPrimaryContainer),
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
            ),
          ),
        ],
      ],
    );
  }
}

/// Compact 2-card render engine selector and FPS choice chips with zero overflow.
class ExportEngineAndFpsSelector extends StatelessWidget {
  const ExportEngineAndFpsSelector({
    super.key,
    required this.controller,
    required this.isMicro,
  });

  final ExportStudioController controller;
  final bool isMicro;

  @override
  Widget build(BuildContext context) {
    final TextTheme text = Theme.of(context).textTheme;
    final ColorScheme colors = Theme.of(context).colorScheme;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Wrap(
          spacing: 6,
          runSpacing: 6,
          children: ExportRenderEngine.values.map((ExportRenderEngine engine) {
            final bool selected = controller.renderEngine == engine;
            final Color fg = selected ? colors.onPrimaryContainer : colors.onSurfaceVariant;
            return InkWell(
              key: Key('export_engine_${engine.name}'),
              borderRadius: BorderRadius.circular(10),
              onTap: () => controller.setRenderEngine(engine),
              child: Container(
                constraints: BoxConstraints(maxWidth: isMicro ? 104 : 210),
                padding: EdgeInsets.symmetric(horizontal: isMicro ? 6 : 10, vertical: isMicro ? 5 : 8),
                decoration: BoxDecoration(
                  color: selected ? colors.primaryContainer : colors.surfaceContainerHighest,
                  borderRadius: BorderRadius.circular(10),
                  border: Border.all(
                    color: selected ? colors.primary : colors.outlineVariant,
                    width: selected ? 1.5 : 1,
                  ),
                ),
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: <Widget>[
                    Row(
                      mainAxisSize: MainAxisSize.min,
                      children: <Widget>[
                        Icon(
                          engine == ExportRenderEngine.ultraFast ? Icons.bolt_rounded : Icons.high_quality_rounded,
                          size: isMicro ? 12 : 15,
                          color: fg,
                        ),
                        const SizedBox(width: 4),
                        Flexible(
                          child: Text(
                            engine.label,
                            style: (isMicro ? text.labelSmall : text.labelMedium)?.copyWith(
                              fontWeight: FontWeight.w600,
                              color: selected ? colors.onPrimaryContainer : colors.onSurface,
                            ),
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                          ),
                        ),
                      ],
                    ),
                    if (!isMicro) ...<Widget>[
                      const SizedBox(height: 2),
                      Text(engine.subtitle, style: text.bodySmall?.copyWith(color: fg), maxLines: 1, overflow: TextOverflow.ellipsis),
                    ],
                  ],
                ),
              ),
            );
          }).toList(),
        ),
        SizedBox(height: isMicro ? 6 : 8),
        Wrap(
          spacing: 6,
          runSpacing: 6,
          children: kSupportedExportFps
              .map((int fps) => ChoiceChip(
                    key: Key('export_fps_$fps'),
                    label: Text('${fps}fps'),
                    selected: controller.targetFps == fps,
                    onSelected: (_) => controller.setTargetFps(fps),
                  ))
              .toList(),
        ),
      ],
    );
  }
}
