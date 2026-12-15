// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'export_studio_controller.dart';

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

/// Batch Export Queue card with CRUD controls and modal queue sheet trigger.
class BatchExportQueueCard extends StatelessWidget {
  const BatchExportQueueCard({
    super.key,
    required this.controller,
    required this.isMicro,
    required this.onOpenQueueSheet,
  });

  final ExportStudioController controller;
  final bool isMicro;
  final VoidCallback onOpenQueueSheet;

  @override
  Widget build(BuildContext context) {
    final TextTheme text = Theme.of(context).textTheme;
    final ColorScheme colors = Theme.of(context).colorScheme;
    final List<BatchExportJob> jobs = controller.batchQueue;
    return Card(
      key: const Key('export_batch_queue_card'),
      child: Padding(
        padding: EdgeInsets.all(isMicro ? 6 : 14),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            _CardHeader(
              icon: Icons.dynamic_feed_rounded,
              title: isMicro ? 'Batch' : 'Batch Export Queue',
              badge: '${jobs.length}',
              isMicro: isMicro,
            ),
            SizedBox(height: isMicro ? 6 : 10),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: <Widget>[
                FilledButton.tonal(
                  key: const Key('export_batch_add_current_button'),
                  onPressed: controller.addCurrentConfigToBatch,
                  child: Text(isMicro ? '+ Add' : '+ Queue Current', maxLines: 1, overflow: TextOverflow.ellipsis),
                ),
                OutlinedButton(
                  key: const Key('export_batch_add_pack_button'),
                  onPressed: controller.addSocialPackToBatch,
                  child: Text(isMicro ? '+3 Pack' : '+ 16:9 / 9:16 / 1:1', maxLines: 1, overflow: TextOverflow.ellipsis),
                ),
                OutlinedButton(
                  key: const Key('export_batch_open_sheet_button'),
                  onPressed: onOpenQueueSheet,
                  child: Text(isMicro ? 'Sheet' : 'Queue Sheet', maxLines: 1, overflow: TextOverflow.ellipsis),
                ),
              ],
            ),
            SizedBox(height: isMicro ? 6 : 8),
            if (jobs.isEmpty)
              Text(
                'No batch jobs queued yet.',
                style: text.bodySmall?.copyWith(color: colors.onSurfaceVariant),
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
              )
            else
              Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: jobs.take(4).map((BatchExportJob job) {
                  final ExportEstimate est = ExportStudioController.estimateFor(
                    preset: job.preset,
                    codec: job.codec,
                    aspectRatio: job.aspectRatio,
                    durationSeconds: controller.durationSeconds,
                  );
                  return Padding(
                    padding: const EdgeInsets.only(bottom: 4),
                    child: Row(
                      children: <Widget>[
                        Expanded(
                          child: Text(
                            '${job.label} · ${est.estimatedSizeMb.toStringAsFixed(1)} MB (${job.status.name})',
                            style: text.bodySmall,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                          ),
                        ),
                        IconButton(
                          key: Key('export_batch_remove_${job.id}'),
                          icon: const Icon(Icons.delete_outline_rounded, size: 16),
                          visualDensity: VisualDensity.compact,
                          padding: EdgeInsets.zero,
                          constraints: const BoxConstraints(minWidth: 28, minHeight: 28),
                          onPressed: () => controller.removeBatchJob(job.id),
                        ),
                      ],
                    ),
                  );
                }).toList(),
              ),
          ],
        ),
      ),
    );
  }
}

/// Modal bottom sheet displaying the full Batch Export Queue with reorder & clear actions.
Future<void> showBatchExportQueueSheet(
  BuildContext context,
  ExportStudioController controller,
) {
  return showModalBottomSheet<void>(
    context: context,
    isScrollControlled: true,
    builder: (BuildContext _) {
      return SafeArea(
        child: ListenableBuilder(
          listenable: controller,
          builder: (BuildContext ctx, Widget? _) {
            final List<BatchExportJob> jobs = controller.batchQueue;
            return Padding(
              padding: const EdgeInsets.all(16),
              child: SingleChildScrollView(
                child: Column(
                  key: const Key('export_batch_queue_sheet'),
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: <Widget>[
                    Wrap(
                      alignment: WrapAlignment.spaceBetween,
                      crossAxisAlignment: WrapCrossAlignment.center,
                      spacing: 8,
                      children: <Widget>[
                        Text('Batch Export Queue (${jobs.length})', style: Theme.of(ctx).textTheme.titleMedium),
                        TextButton(
                          onPressed: jobs.isEmpty ? null : controller.clearBatchQueue,
                          child: const Text('Clear All'),
                        ),
                      ],
                    ),
                    const SizedBox(height: 8),
                    if (jobs.isEmpty)
                      const Text('Queue is empty. Add presets or a social pack to begin.')
                    else
                      ...jobs.asMap().entries.map((MapEntry<int, BatchExportJob> entry) {
                        final int index = entry.key;
                        final BatchExportJob job = entry.value;
                        return ListTile(
                          dense: true,
                          contentPadding: EdgeInsets.zero,
                          title: Text(job.label, maxLines: 1, overflow: TextOverflow.ellipsis),
                          subtitle: Text(
                            '${job.preset.label} · ${job.codec.label} · ${job.aspectRatio.label} · ${job.status.name}',
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                          ),
                          trailing: Row(
                            mainAxisSize: MainAxisSize.min,
                            children: <Widget>[
                              IconButton(
                                icon: const Icon(Icons.arrow_upward_rounded, size: 18),
                                onPressed: index > 0 ? () => controller.moveBatchJob(index, index - 1) : null,
                              ),
                              IconButton(
                                icon: const Icon(Icons.close_rounded, size: 18),
                                onPressed: () => controller.removeBatchJob(job.id),
                              ),
                            ],
                          ),
                        );
                      }),
                  ],
                ),
              ),
            );
          },
        ),
      );
    },
  );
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
