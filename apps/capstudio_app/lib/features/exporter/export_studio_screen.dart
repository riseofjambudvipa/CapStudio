// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:io';

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import 'c2pa_interchange_card.dart';
import 'export_studio_cards.dart';
import 'export_studio_controller.dart';
import 'web_opfs_export_controller.dart';

/// Full-window responsive Export Project Studio (`120x240` to `3840x2160`)
/// composing preset/codec selection, Audio Mastering & Ducking, Auto-Reframe,
/// Subtitle & `.capstudio` Bundle cards, Batch Export Queue, WebGPU/OPFS
/// export status, dry-run summary, and real Rust FFI disk export controls.
class ExportStudioScreen extends StatefulWidget {
  const ExportStudioScreen({
    super.key,
    this.controller,
    this.webOpfsController,
    this.c2paController, this.engineService, this.onBack, this.exportDirectoryPath,
  });

  final ExportStudioController? controller;
  final WebOpfsExportController? webOpfsController;
  final C2paInterchangeController? c2paController;
  final CapStudioEngineService? engineService;
  final VoidCallback? onBack;
  final String? exportDirectoryPath;

  @override
  State<ExportStudioScreen> createState() => _ExportStudioScreenState();
}

class _ExportStudioScreenState extends State<ExportStudioScreen> {
  late final ExportStudioController _controller;
  late final bool _ownsController;
  late final WebOpfsExportController _webOpfsController;
  late final bool _ownsWebOpfsController;
  late final C2paInterchangeController _c2paController;
  late final bool _ownsC2paController;

  @override
  void initState() {
    super.initState();
    _ownsController = widget.controller == null;
    _controller = widget.controller ?? ExportStudioController();
    _ownsWebOpfsController = widget.webOpfsController == null;
    _webOpfsController = widget.webOpfsController ?? WebOpfsExportController();
    _ownsC2paController = widget.c2paController == null;
    _c2paController = widget.c2paController ?? C2paInterchangeController(engineService: widget.engineService);
  }

  @override
  void dispose() {
    if (_ownsC2paController) _c2paController.dispose();
    if (_ownsWebOpfsController) _webOpfsController.dispose();
    if (_ownsController) _controller.dispose();
    super.dispose();
  }

  String _resolveOutputPath(String fileName) {
    final String dir = (widget.exportDirectoryPath?.trim().isNotEmpty ?? false)
        ? widget.exportDirectoryPath!.trim()
        : Directory.systemTemp.path;
    final String sep = Platform.pathSeparator;
    return dir.endsWith(sep) ? '$dir$fileName' : '$dir$sep$fileName';
  }

  String _safeFileStem() {
    final String cleaned = _controller.projectName
        .toLowerCase()
        .replaceAll(RegExp(r'[^a-z0-9]+'), '_')
        .replaceAll(RegExp(r'^_+|_+$'), '');
    return cleaned.isEmpty ? 'capstudio_export' : cleaned;
  }

  Future<void> _handleRealMp4Export() async {
    await _controller.runRealMp4Export(
      outputPath: _resolveOutputPath('${_safeFileStem()}.mp4'),
    );
  }

  void _handleSaveSubtitles() {
    final String fmt = _controller.subtitleFormat.name;
    _controller.exportSubtitlesToDisk(
      outputPath: _resolveOutputPath('${_safeFileStem()}.$fmt'),
      format: fmt,
    );
  }

  Future<void> _showBundleDialog(BuildContext context) async {
    final String manifestJson = _controller.buildBundleManifestJson();
    final TextEditingController importCtrl = TextEditingController(text: manifestJson);
    BundleValidationResult result = ExportStudioController.validateBundleManifest(manifestJson);

    await showDialog<void>(
      context: context,
      builder: (BuildContext dialogContext) {
        return StatefulBuilder(
          builder: (BuildContext ctx, StateSetter setDialogState) {
            return AlertDialog(
              key: const Key('export_bundle_dialog'),
              title: const Text('.capstudio Bundle Manifest'),
              content: SizedBox(
                width: 460,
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
                    final BundleValidationResult imported = _controller.importBundleManifest(importCtrl.text);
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

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      body: SafeArea(
        child: ListenableBuilder(
          listenable: _controller,
          builder: (BuildContext context, Widget? _) {
            return LayoutBuilder(
              builder: (BuildContext context, BoxConstraints constraints) {
                final bool isMicro = constraints.maxWidth < 260;
                final bool isWide = constraints.maxWidth >= 960;
                final double pad = isMicro ? 4 : 16;
                final double gap = isMicro ? 6 : 12;

                return SingleChildScrollView(
                  padding: EdgeInsets.all(pad),
                  child: Align(
                    alignment: Alignment.topCenter,
                    child: ConstrainedBox(
                      constraints: const BoxConstraints(maxWidth: 1280),
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.stretch,
                        children: <Widget>[
                          _buildHeader(context, isMicro: isMicro),
                          SizedBox(height: gap),
                          _buildPresetAndCodecCard(context, isMicro: isMicro),
                          SizedBox(height: gap),
                          if (isWide)
                            Row(
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: <Widget>[
                                Expanded(
                                  child: Column(
                                    crossAxisAlignment: CrossAxisAlignment.stretch,
                                    children: <Widget>[
                                      AudioMasteringCard(controller: _controller, isMicro: false),
                                      SizedBox(height: gap),
                                      AutoReframeCard(controller: _controller, isMicro: false),
                                    ],
                                  ),
                                ),
                                SizedBox(width: gap),
                                Expanded(
                                  child: Column(
                                    crossAxisAlignment: CrossAxisAlignment.stretch,
                                    children: <Widget>[
                                      SubtitleAndBundleCard(
                                        controller: _controller,
                                        isMicro: false,
                                        onInspectBundle: () => _showBundleDialog(context),
                                      ),
                                      SizedBox(height: gap),
                                      BatchExportQueueCard(
                                        controller: _controller,
                                        isMicro: false,
                                        onOpenQueueSheet: () => showBatchExportQueueSheet(context, _controller),
                                      ),
                                    ],
                                  ),
                                ),
                              ],
                            )
                          else ...<Widget>[
                            AudioMasteringCard(controller: _controller, isMicro: isMicro),
                            SizedBox(height: gap),
                            AutoReframeCard(controller: _controller, isMicro: isMicro),
                            SizedBox(height: gap),
                            SubtitleAndBundleCard(
                              controller: _controller,
                              isMicro: isMicro,
                              onInspectBundle: () => _showBundleDialog(context),
                            ),
                            SizedBox(height: gap),
                            BatchExportQueueCard(
                              controller: _controller,
                              isMicro: isMicro,
                              onOpenQueueSheet: () => showBatchExportQueueSheet(context, _controller),
                            ),
                          ],
                          SizedBox(height: gap),
                          _buildRealDiskExportCard(context, isMicro: isMicro),
                          SizedBox(height: gap),
                          WebOpfsExportStatusCard(controller: _webOpfsController),
                          SizedBox(height: gap),
                          C2paInterchangeCard(
                            controller: _c2paController,
                            projectTitle: _controller.projectName,
                            durationSeconds: _controller.durationSeconds,
                            width: _controller.resolvedDimensions.$1,
                            height: _controller.resolvedDimensions.$2,
                          ),
                          SizedBox(height: gap),
                          _buildDryRunSummaryCard(context, isMicro: isMicro),
                        ],
                      ),
                    ),
                  ),
                );
              },
            );
          },
        ),
      ),
    );
  }

  Widget _buildHeader(BuildContext context, {required bool isMicro}) {
    final TextTheme text = Theme.of(context).textTheme;
    final ColorScheme colors = Theme.of(context).colorScheme;
    final ExportEstimate est = _controller.currentEstimate;
    return Card(
      key: const Key('export_studio_header'),
      child: Padding(
        padding: EdgeInsets.all(isMicro ? 6 : 14),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            Row(
              children: <Widget>[
                if (widget.onBack != null)
                  IconButton(
                    key: const Key('export_back_button'),
                    icon: const Icon(Icons.arrow_back_rounded, size: 18),
                    visualDensity: VisualDensity.compact,
                    padding: EdgeInsets.zero,
                    constraints: const BoxConstraints(minWidth: 28, minHeight: 28),
                    onPressed: widget.onBack,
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
              '${_controller.projectName} · ${est.width}x${est.height} @ ${est.fps}fps · '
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

  Widget _buildPresetAndCodecCard(BuildContext context, {required bool isMicro}) {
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
                        selected: _controller.preset == p,
                        onSelected: (_) => _controller.setPreset(p),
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
                        selected: _controller.codec == c,
                        onSelected: (_) => _controller.setCodec(c),
                      ))
                  .toList(),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildRealDiskExportCard(BuildContext context, {required bool isMicro}) {
    final TextTheme text = Theme.of(context).textTheme;
    final ColorScheme colors = Theme.of(context).colorScheme;
    final bool running = _controller.isRealExportRunning;
    final String? lastPath =
        _controller.lastExportedMp4Path ?? _controller.lastExportedSubtitlePath;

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
              value: _controller.realExportProgress,
            ),
            SizedBox(height: isMicro ? 4 : 8),
            Text(
              _controller.realExportStatus,
              key: const Key('export_real_status'),
              style: text.bodySmall?.copyWith(
                color: _controller.lastExportError != null ? colors.error : colors.onSurface,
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
                  onPressed: running ? null : _handleRealMp4Export,
                  child: Text(isMicro ? 'MP4' : 'Export Real MP4', maxLines: 1, overflow: TextOverflow.ellipsis),
                ),
                OutlinedButton(
                  key: const Key('export_cancel_mp4_button'),
                  onPressed: running ? _controller.cancelActiveExport : null,
                  child: const Text('Cancel', maxLines: 1, overflow: TextOverflow.ellipsis),
                ),
                OutlinedButton(
                  key: const Key('export_save_subtitles_button'),
                  onPressed: _handleSaveSubtitles,
                  child: Text(isMicro ? 'Subs' : 'Save Subtitles', maxLines: 1, overflow: TextOverflow.ellipsis),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildDryRunSummaryCard(BuildContext context, {required bool isMicro}) {
    final TextTheme text = Theme.of(context).textTheme;
    final ColorScheme colors = Theme.of(context).colorScheme;
    final List<String> advisories = _controller.validateExportConfig();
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
              value: _controller.dryRunProgress,
            ),
            SizedBox(height: isMicro ? 4 : 8),
            Text(
              _controller.dryRunStatus,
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
                  onPressed: _controller.runDryRunExport,
                  child: Text(isMicro ? 'Dry-Run' : 'Run Dry-Run Export', maxLines: 1, overflow: TextOverflow.ellipsis),
                ),
                OutlinedButton(
                  key: const Key('export_reset_dry_run_button'),
                  onPressed: _controller.resetDryRun,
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
