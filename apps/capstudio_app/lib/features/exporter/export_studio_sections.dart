// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'export_studio_cards.dart';
import 'export_studio_controller.dart';

/// Opens the `.capstudio` bundle manifest inspector and import dialog.
Future<void> showExportBundleDialog(BuildContext context, ExportStudioController controller) async {
  final String manifestJson = controller.buildBundleManifestJson();
  final TextEditingController importCtrl = TextEditingController(text: manifestJson);
  BundleValidationResult result = ExportStudioController.validateBundleManifest(manifestJson);

  await showDialog<void>(
    context: context,
    builder: (BuildContext dialogContext) {
      return StatefulBuilder(
        builder: (BuildContext ctx, StateSetter setDialogState) {
          return AlertDialog(
            key: const Key('export_bundle_dialog'),
            insetPadding: const EdgeInsets.symmetric(horizontal: 12, vertical: 12),
            title: const Text('.capstudio Bundle Manifest'),
            content: ConstrainedBox(
              constraints: const BoxConstraints(maxWidth: 460),
              child: SingleChildScrollView(
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: <Widget>[
                    Text(
                      result.summary,
                      key: const Key('export_bundle_validation_summary'),
                      style: Theme.of(ctx).textTheme.bodySmall,
                    ),
                    const SizedBox(height: 8),
                    TextField(
                      key: const Key('export_bundle_json_field'),
                      controller: importCtrl,
                      maxLines: 8,
                      style: const TextStyle(fontFamily: 'monospace', fontSize: 11),
                      decoration: const InputDecoration(border: OutlineInputBorder(), isDense: true),
                    ),
                  ],
                ),
              ),
            ),
            actions: <Widget>[
              TextButton(
                onPressed: () => setDialogState(
                  () => result = ExportStudioController.validateBundleManifest(importCtrl.text),
                ),
                child: const Text('Validate'),
              ),
              FilledButton(
                onPressed: () {
                  final BundleValidationResult imported = controller.importBundleManifest(importCtrl.text);
                  setDialogState(() => result = imported);
                  if (imported.isValid && ctx.mounted) Navigator.of(ctx).pop();
                },
                child: const Text('Import'),
              ),
              TextButton(onPressed: () => Navigator.of(ctx).pop(), child: const Text('Close')),
            ],
          );
        },
      );
    },
  );
  importCtrl.dispose();
}

/// Top header card for Export Project Studio showing the live estimate banner.
class ExportStudioHeaderCard extends StatelessWidget {
  const ExportStudioHeaderCard({
    super.key,
    required this.controller,
    required this.isMicro,
    this.onBack,
  });

  final ExportStudioController controller;
  final bool isMicro;
  final VoidCallback? onBack;

  @override
  Widget build(BuildContext context) {
    final TextTheme text = Theme.of(context).textTheme;
    final ColorScheme colors = Theme.of(context).colorScheme;
    final ExportEstimate est = controller.currentEstimate;
    return Card(
      key: const Key('export_studio_header'),
      child: Padding(
        padding: EdgeInsets.all(isMicro ? 6 : 14),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            Row(
              children: <Widget>[
                if (onBack != null)
                  IconButton(
                    key: const Key('export_back_button'),
          tooltip: 'Back to Studio',
                    icon: const Icon(Icons.arrow_back_rounded, size: 18),
                    visualDensity: VisualDensity.compact,
                    padding: EdgeInsets.zero,
                    constraints: const BoxConstraints(minWidth: 28, minHeight: 28),
                    onPressed: onBack,
                  ),
                Icon(Icons.rocket_launch_rounded, size: isMicro ? 16 : 20, color: colors.primary),
                const SizedBox(width: 6),
                Expanded(
                  child: Text(
                    isMicro ? 'Export Studio' : 'Export Project Studio',
                    style: isMicro ? text.titleSmall : text.titleLarge,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
              ],
            ),
            const SizedBox(height: 4),
            Text(
              '${controller.projectName} · ${est.width}x${est.height} @ ${est.fps}fps · '
              '${est.totalBitrateMbps.toStringAsFixed(2)} Mbps · '
              '~${est.estimatedSizeMb.toStringAsFixed(1)} MB',
              key: const Key('export_estimate_banner'),
              style: text.bodySmall?.copyWith(color: colors.onSurfaceVariant),
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
            ),
          ],
        ),
      ),
    );
  }
}

/// Export preset and codec profile selection card.
class ExportPresetCodecCard extends StatelessWidget {
  const ExportPresetCodecCard({
    super.key,
    required this.controller,
    required this.isMicro,
  });

  final ExportStudioController controller;
  final bool isMicro;

  @override
  Widget build(BuildContext context) {
    final TextTheme text = Theme.of(context).textTheme;
    return Card(
      key: const Key('export_preset_codec_card'),
      child: Padding(
        padding: EdgeInsets.all(isMicro ? 6 : 14),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            Text(
              isMicro ? 'Preset & Codec' : 'Export Preset & Codec Profile',
              style: isMicro ? text.labelMedium : text.titleSmall,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
            ),
            SizedBox(height: isMicro ? 6 : 8),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: ExportPreset.values
                  .map((ExportPreset p) => ChoiceChip(
                        key: Key('export_preset_${p.name}'),
                        label: Text(p.label),
                        selected: controller.preset == p,
                        onSelected: (_) => controller.setPreset(p),
                      ))
                  .toList(),
            ),
            SizedBox(height: isMicro ? 6 : 8),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: CodecProfile.values
                  .map((CodecProfile c) => ChoiceChip(
                        key: Key('export_codec_${c.name}'),
                        label: Text(c.label),
                        selected: controller.codec == c,
                        onSelected: (_) => controller.setCodec(c),
                      ))
                  .toList(),
            ),
            SizedBox(height: isMicro ? 6 : 8),
            ExportEngineAndFpsSelector(controller: controller, isMicro: isMicro),
          ],
        ),
      ),
    );
  }
}

/// Real native Rust FFI disk export progress and action card.
class ExportRealDiskCard extends StatelessWidget {
  const ExportRealDiskCard({
    super.key,
    required this.controller,
    required this.isMicro,
    required this.onExportMp4,
    required this.onSaveSubtitles,
  });

  final ExportStudioController controller;
  final bool isMicro;
  final VoidCallback onExportMp4;
  final VoidCallback onSaveSubtitles;

  @override
  Widget build(BuildContext context) {
    final TextTheme text = Theme.of(context).textTheme;
    final ColorScheme colors = Theme.of(context).colorScheme;
    final bool running = controller.isRealExportRunning;
    final String? lastPath =
        controller.lastExportedMp4Path ?? controller.lastExportedSubtitlePath;

    return Card(
      key: const Key('export_real_disk_card'),
      child: Padding(
        padding: EdgeInsets.all(isMicro ? 6 : 14),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            Text(
              isMicro ? 'Disk Export' : 'Real Disk Export (Rust Native FFI)',
              style: isMicro ? text.labelMedium : text.titleSmall,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
            ),
            SizedBox(height: isMicro ? 6 : 8),
            LinearProgressIndicator(
              key: const Key('export_real_progress'),
              value: controller.realExportProgress,
            ),
            SizedBox(height: isMicro ? 4 : 8),
            Text(
              controller.realExportStatus,
              key: const Key('export_real_status'),
              style: text.bodySmall?.copyWith(
                color: controller.lastExportError != null ? colors.error : colors.onSurface,
              ),
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
            ),
            if (lastPath != null) ...<Widget>[
              const SizedBox(height: 4),
              Text(
                'Output: $lastPath',
                key: const Key('export_real_path_status'),
                style: text.bodySmall?.copyWith(color: colors.onSurfaceVariant),
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
              ),
            ],
            SizedBox(height: isMicro ? 6 : 10),
            Wrap(
              spacing: 8,
              runSpacing: 6,
              children: <Widget>[
                FilledButton(
                  key: const Key('export_real_mp4_button'),
                  onPressed: running ? null : onExportMp4,
                  child: Text(isMicro ? 'MP4' : 'Export Real MP4', maxLines: 1, overflow: TextOverflow.ellipsis),
                ),
                OutlinedButton(
                  key: const Key('export_cancel_mp4_button'),
                  onPressed: running ? controller.cancelActiveExport : null,
                  child: const Text('Cancel', maxLines: 1, overflow: TextOverflow.ellipsis),
                ),
                OutlinedButton(
                  key: const Key('export_save_subtitles_button'),
                  onPressed: onSaveSubtitles,
                  child: Text(isMicro ? 'Subs' : 'Save Subtitles', maxLines: 1, overflow: TextOverflow.ellipsis),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}

/// Dry-run export validation and progress summary card.
class ExportDryRunSummaryCard extends StatelessWidget {
  const ExportDryRunSummaryCard({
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
    final List<String> advisories = controller.validateExportConfig();
    return Card(
      key: const Key('export_dry_run_card'),
      child: Padding(
        padding: EdgeInsets.all(isMicro ? 6 : 14),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            Text(
              isMicro ? 'Dry-Run' : 'Dry-Run Export & Validation Summary',
              style: isMicro ? text.labelMedium : text.titleSmall,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
            ),
            SizedBox(height: isMicro ? 6 : 8),
            LinearProgressIndicator(
              key: const Key('export_dry_run_progress'),
              value: controller.dryRunProgress,
            ),
            SizedBox(height: isMicro ? 4 : 8),
            Text(
              controller.dryRunStatus,
              key: const Key('export_dry_run_status'),
              style: text.bodySmall,
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
            ),
            if (advisories.isNotEmpty) ...<Widget>[
              const SizedBox(height: 4),
              ...advisories.map((String note) => Text(
                    '• $note',
                    style: text.bodySmall?.copyWith(color: colors.error),
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                  )),
            ],
            SizedBox(height: isMicro ? 6 : 10),
            Wrap(
              spacing: 8,
              runSpacing: 6,
              children: <Widget>[
                FilledButton(
                  key: const Key('export_run_dry_run_button'),
                  onPressed: controller.runDryRunExport,
                  child: Text(isMicro ? 'Dry-Run' : 'Run Dry-Run Export', maxLines: 1, overflow: TextOverflow.ellipsis),
                ),
                OutlinedButton(
                  key: const Key('export_reset_dry_run_button'),
                  onPressed: controller.resetDryRun,
                  child: const Text('Reset'),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}
