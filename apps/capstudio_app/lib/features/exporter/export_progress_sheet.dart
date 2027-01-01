// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Live Export Progress Modal Card & Telemetry Snapshot
// Module:      apps/capstudio_app/lib/features/exporter/export_progress_sheet.dart
// Purpose:     Liquid Glass modal progress card showing live render progress,
//              frames/FPS/ETA telemetry, output path preview, Cancel action,
//              and post-export Copy Path / Done actions across 120x240 to 4K.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; strictly <350 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';

/// Immutable live telemetry snapshot for an active or completed video export.
class ExportProgressSnapshot {
  const ExportProgressSnapshot({
    required this.progress01,
    required this.framesDone,
    required this.totalFrames,
    required this.fpsSpeed,
    required this.etaSeconds,
    required this.outputPath,
    this.elapsedSeconds = 0,
    this.isCancelled = false,
    this.isDone = false,
    this.errorMessage,
  });

  final double progress01;
  final int framesDone;
  final int totalFrames;
  final double fpsSpeed;
  final int etaSeconds;
  final int elapsedSeconds;
  final String outputPath;
  final bool isCancelled;
  final bool isDone;
  final String? errorMessage;

  double get clampedProgress => progress01.clamp(0.0, 1.0);
  int get percent => (clampedProgress * 100).round();
  bool get hasError => errorMessage != null && errorMessage!.trim().isNotEmpty;

  String get formattedElapsed {
    final int clamped = elapsedSeconds < 0 ? 0 : elapsedSeconds;
    final int mins = clamped ~/ 60;
    final int secs = clamped % 60;
    return '${mins.toString().padLeft(2, '0')}:${secs.toString().padLeft(2, '0')}';
  }

  String get formattedEta {
    if (isDone) return '0s';
    if (isCancelled) return '--';
    final int clamped = etaSeconds < 0 ? 0 : etaSeconds;
    final int mins = clamped ~/ 60;
    final int secs = clamped % 60;
    return mins > 0 ? '${mins}m ${secs.toString().padLeft(2, '0')}s' : '${secs}s';
  }

  ExportProgressSnapshot copyWith({
    double? progress01,
    int? framesDone,
    int? totalFrames,
    double? fpsSpeed,
    int? etaSeconds,
    int? elapsedSeconds,
    String? outputPath,
    bool? isCancelled,
    bool? isDone,
    String? errorMessage,
  }) {
    return ExportProgressSnapshot(
      progress01: progress01 ?? this.progress01,
      framesDone: framesDone ?? this.framesDone,
      totalFrames: totalFrames ?? this.totalFrames,
      fpsSpeed: fpsSpeed ?? this.fpsSpeed,
      etaSeconds: etaSeconds ?? this.etaSeconds,
      elapsedSeconds: elapsedSeconds ?? this.elapsedSeconds,
      outputPath: outputPath ?? this.outputPath,
      isCancelled: isCancelled ?? this.isCancelled,
      isDone: isDone ?? this.isDone,
      errorMessage: errorMessage ?? this.errorMessage,
    );
  }
}

/// Liquid Glass live export progress modal card with responsive zero-overflow layout.
class ExportProgressSheet extends StatefulWidget {
  const ExportProgressSheet({
    super.key,
    required this.snapshot,
    this.onCancel,
    this.onDone,
    this.onCopyPath,
  });

  final ExportProgressSnapshot snapshot;
  final VoidCallback? onCancel;
  final VoidCallback? onDone;
  final ValueChanged<String>? onCopyPath;

  @override
  State<ExportProgressSheet> createState() => _ExportProgressSheetState();
}

class _ExportProgressSheetState extends State<ExportProgressSheet> {
  bool _copied = false;

  Future<void> _handleCopyPath() async {
    final String path = widget.snapshot.outputPath;
    if (widget.onCopyPath != null) {
      widget.onCopyPath!(path);
    } else {
      await Clipboard.setData(ClipboardData(text: path));
    }
    if (!mounted) return;
    setState(() => _copied = true);
  }

  @override
  Widget build(BuildContext context) {
    final ExportProgressSnapshot s = widget.snapshot;
    final bool isRunning = !s.isDone && !s.isCancelled && !s.hasError;

    final Color accent = s.hasError
        ? StudioTokens.accentRose
        : s.isCancelled
            ? StudioTokens.accentAmber
            : s.isDone
                ? StudioTokens.accentMint
                : StudioTokens.accentCyan;

    final String title = s.hasError
        ? 'Export Failed'
        : s.isCancelled
            ? 'Export Cancelled'
            : s.isDone
                ? 'Export Complete'
                : 'Exporting Video';

    final IconData statusIcon = s.hasError
        ? Icons.error_outline_rounded
        : s.isCancelled
            ? Icons.cancel_outlined
            : s.isDone
                ? Icons.check_circle_outline_rounded
                : Icons.movie_creation_outlined;

    return ConstrainedBox(
      constraints: const BoxConstraints(maxWidth: 480),
      child: StudioGlassPanel(
        key: const ValueKey<String>('export_progress_sheet'),
        radius: 20,
        padding: const EdgeInsets.all(10),
        color: StudioTokens.bgWindow,
        borderColor: accent.withValues(alpha: 0.45),
        glow: true,
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: <Widget>[
              Row(
                children: <Widget>[
                  Icon(statusIcon, size: 16, color: accent),
                  const SizedBox(width: 6),
                  Expanded(
                    child: Text(
                      title,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 13.5, fontWeight: FontWeight.w700),
                    ),
                  ),
                  const SizedBox(width: 4),
                  Flexible(
                    flex: 0,
                    child: Text(
                      '${s.percent}%',
                      key: const ValueKey<String>('export_progress_percent'),
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        color: accent,
                        fontSize: 12,
                        fontWeight: FontWeight.w700,
                        fontFeatures: const <FontFeature>[FontFeature.tabularFigures()],
                      ),
                    ),
                  ),
                ],
              ),
              const SizedBox(height: 8),
              ClipRRect(
                borderRadius: BorderRadius.circular(999),
                child: Container(
                  key: const ValueKey<String>('export_progress_bar'),
                  height: 7,
                  color: Colors.white.withValues(alpha: 0.08),
                  alignment: AlignmentDirectional.centerStart,
                  child: FractionallySizedBox(
                    widthFactor: s.clampedProgress,
                    child: Container(
                      decoration: BoxDecoration(
                        gradient: s.hasError || s.isCancelled ? null : StudioTokens.primaryGradient,
                        color: s.hasError || s.isCancelled ? accent : null,
                      ),
                    ),
                  ),
                ),
              ),
              const SizedBox(height: 8),
              Wrap(
                spacing: 6,
                runSpacing: 5,
                children: <Widget>[
                  StudioBadgePill(label: '${s.framesDone}/${s.totalFrames} f', accent: StudioTokens.accentIndigo, icon: Icons.filter_frames_rounded),
                  StudioBadgePill(label: '${s.fpsSpeed.toStringAsFixed(1)} fps', accent: StudioTokens.accentCyan, icon: Icons.speed_rounded),
                  StudioBadgePill(
                    label: 'Elapsed ${s.formattedElapsed} • ETA ${s.formattedEta}',
                    accent: accent,
                    icon: Icons.schedule_rounded,
                  ),
                ],
              ),
              if (s.hasError) ...<Widget>[
                const SizedBox(height: 8),
                Container(
                  key: const ValueKey<String>('export_error_banner'),
                  padding: const EdgeInsets.all(8),
                  decoration: BoxDecoration(
                    color: StudioTokens.accentRose.withValues(alpha: 0.14),
                    borderRadius: BorderRadius.circular(10),
                    border: Border.all(color: StudioTokens.accentRose.withValues(alpha: 0.45)),
                  ),
                  child: Text(s.errorMessage!, style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 11)),
                ),
              ],
              const SizedBox(height: 8),
              Container(
                key: const ValueKey<String>('export_output_path_box'),
                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 6),
                decoration: BoxDecoration(
                  color: Colors.white.withValues(alpha: 0.05),
                  borderRadius: BorderRadius.circular(10),
                  border: Border.all(color: StudioTokens.borderGlass, width: 0.8),
                ),
                child: Row(
                  children: <Widget>[
                    const Icon(Icons.folder_outlined, size: 13, color: StudioTokens.textMuted),
                    const SizedBox(width: 6),
                    Expanded(
                      child: Text(
                        s.outputPath.isEmpty ? 'Pending output path' : s.outputPath,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: const TextStyle(color: StudioTokens.textSecondary, fontSize: 10.5),
                      ),
                    ),
                  ],
                ),
              ),
              const SizedBox(height: 10),
              Wrap(
                alignment: WrapAlignment.end,
                spacing: 6,
                runSpacing: 6,
                children: <Widget>[
                  if (isRunning)
                    FittedBox(
                      fit: BoxFit.scaleDown,
                      child: StudioGlassActionChip(
                        key: const ValueKey<String>('export_cancel_btn'),
                        icon: Icons.stop_circle_outlined,
                        label: 'Cancel',
                        accent: StudioTokens.accentRose,
                        active: true,
                        onTap: widget.onCancel,
                      ),
                    ),
                  if (s.isDone && !s.isCancelled && !s.hasError)
                    FittedBox(
                      fit: BoxFit.scaleDown,
                      child: StudioGlassActionChip(
                        key: const ValueKey<String>('export_copy_path_btn'),
                        icon: _copied ? Icons.check_rounded : Icons.copy_rounded,
                        label: _copied ? 'Copied' : 'Copy Path',
                        accent: StudioTokens.accentCyan,
                        active: _copied,
                        onTap: _handleCopyPath,
                      ),
                    ),
                  if (!isRunning)
                    FittedBox(
                      fit: BoxFit.scaleDown,
                      child: StudioGradientButton(
                        key: const ValueKey<String>('export_done_btn'),
                        label: 'Done',
                        icon: Icons.check_rounded,
                        compact: true,
                        onPressed: widget.onDone ?? () {},
                      ),
                    ),
                ],
              ),
            ],
          ),
        ),
      ),
    );
  }
}
