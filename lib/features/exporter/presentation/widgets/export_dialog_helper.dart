// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../../../../app/theme.dart';
import '../../../../app/theme_provider.dart';
import '../../../editor/presentation/controllers/editor_controller.dart';
import '../../../editor/presentation/widgets/panels/viral_clipping_panel.dart';
import '../../../editor/presentation/widgets/panels/export_panel.dart';

/// Opens the full-window Export Project Studio view covering the editor,
/// with a top navigation bar and "Back to Editor" button (matching the Dashboard -> Editor flow).
void showExportProjectDialog(BuildContext context) {
  Navigator.of(context).push(
    PageRouteBuilder<void>(
      opaque: true,
      transitionDuration: const Duration(milliseconds: 220),
      reverseTransitionDuration: const Duration(milliseconds: 180),
      pageBuilder: (context, animation, secondaryAnimation) {
        return const ExportProjectStudioScreen();
      },
      transitionsBuilder: (context, animation, secondaryAnimation, child) {
        final curved = CurvedAnimation(
          parent: animation,
          curve: Curves.easeOutCubic,
        );
        return FadeTransition(
          opacity: curved,
          child: SlideTransition(
            position: Tween<Offset>(
              begin: const Offset(0.0, 0.03),
              end: Offset.zero,
            ).animate(curved),
            child: child,
          ),
        );
      },
    ),
  );
}

class ExportProjectStudioScreen extends ConsumerWidget {
  const ExportProjectStudioScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    ref.watch(themeProvider);
    final project = ref.watch(editorProvider.select((s) => s.project));
    final visibleWords = project?.words.where((w) => w.hidden != true).length ?? 0;
    final screenWidth = MediaQuery.sizeOf(context).width;
    final isCompact = screenWidth < 640;

    return Scaffold(
      backgroundColor: AppTheme.background,
      body: SafeArea(
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            // Top Full-Window Studio Header Bar (with Back to Editor navigation)
            Container(
              height: 58,
              padding: EdgeInsets.symmetric(horizontal: isCompact ? 10 : 20),
              decoration: BoxDecoration(
                color: AppTheme.cardBg,
                border: Border(
                  bottom: BorderSide(color: AppTheme.borderGlass, width: 1),
                ),
              ),
              child: Row(
                children: [
                  // Back to Editor Button
                  Tooltip(
                    message: 'Back to Editor',
                    child: InkWell(
                      onTap: () => Navigator.of(context).pop(),
                      borderRadius: BorderRadius.circular(10),
                      child: Container(
                        padding: EdgeInsets.symmetric(
                          horizontal: isCompact ? 10 : 14,
                          vertical: 8,
                        ),
                        decoration: BoxDecoration(
                          color: AppTheme.cardBgElevated,
                          borderRadius: BorderRadius.circular(10),
                          border: Border.all(color: AppTheme.borderGlass),
                        ),
                        child: Row(
                          mainAxisSize: MainAxisSize.min,
                          children: [
                            Icon(
                              Icons.arrow_back_rounded,
                              size: 18,
                              color: AppTheme.primaryText,
                            ),
                            const SizedBox(width: 8),
                            Text(
                              isCompact ? 'Editor' : 'Back to Editor',
                              style: TextStyle(
                                fontSize: 12.5,
                                fontWeight: FontWeight.w700,
                                color: AppTheme.primaryText,
                              ),
                            ),
                          ],
                        ),
                      ),
                    ),
                  ),
                  SizedBox(width: isCompact ? 10 : 18),

                  // Title + Project Metadata Badges
                  Expanded(
                    child: Row(
                      children: [
                        Container(
                          padding: const EdgeInsets.all(7),
                          decoration: BoxDecoration(
                            color: AppTheme.accentOrange.withValues(alpha: 0.14),
                            borderRadius: BorderRadius.circular(9),
                          ),
                          child: Icon(
                            Icons.rocket_launch_rounded,
                            size: 18,
                            color: AppTheme.accentOrange,
                          ),
                        ),
                        const SizedBox(width: 10),
                        Flexible(
                          child: Column(
                            mainAxisAlignment: MainAxisAlignment.center,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Text(
                                'EXPORT PROJECT',
                                style: TextStyle(
                                  fontSize: 13,
                                  fontWeight: FontWeight.w900,
                                  letterSpacing: 1.4,
                                  color: AppTheme.primaryText,
                                ),
                                maxLines: 1,
                                overflow: TextOverflow.ellipsis,
                              ),
                              if (project != null)
                                Text(
                                  project.name,
                                  style: TextStyle(
                                    fontSize: 11,
                                    color: AppTheme.secondaryText,
                                  ),
                                  maxLines: 1,
                                  overflow: TextOverflow.ellipsis,
                                ),
                            ],
                          ),
                        ),
                        if (!isCompact && project != null) ...[
                          const SizedBox(width: 14),
                          _buildMetaChip(
                            Icons.aspect_ratio_rounded,
                            '${project.width}×${project.height}',
                          ),
                          const SizedBox(width: 8),
                          _buildMetaChip(
                            Icons.timer_outlined,
                            '${project.duration.toStringAsFixed(1)}s',
                          ),
                          const SizedBox(width: 8),
                          _buildMetaChip(
                            Icons.subtitles_outlined,
                            '$visibleWords words',
                          ),
                        ],
                      ],
                    ),
                  ),

                  // Right Actions: Multi-Format Batch Export & Close
                  if (project != null) ...[
                    OutlinedButton.icon(
                      icon: Icon(
                        Icons.dynamic_feed_rounded,
                        size: 15,
                        color: AppTheme.accentCyan,
                      ),
                      label: Text(
                        isCompact ? 'Batch' : 'Batch Export (9:16 / 16:9 / 1:1)',
                        style: TextStyle(
                          fontSize: 11.5,
                          fontWeight: FontWeight.bold,
                          color: AppTheme.accentCyan,
                        ),
                      ),
                      style: OutlinedButton.styleFrom(
                        side: BorderSide(
                          color: AppTheme.accentCyan.withValues(alpha: 0.4),
                        ),
                        padding: EdgeInsets.symmetric(
                          horizontal: isCompact ? 10 : 14,
                          vertical: 10,
                        ),
                        shape: RoundedRectangleBorder(
                          borderRadius: BorderRadius.circular(10),
                        ),
                      ),
                      onPressed: () => BatchExportSheet.show(context, project: project),
                    ),
                    const SizedBox(width: 8),
                  ],
                  IconButton(
                    icon: Icon(Icons.close, size: 20, color: AppTheme.secondaryText),
                    tooltip: 'Close',
                    onPressed: () => Navigator.of(context).pop(),
                  ),
                ],
              ),
            ),

            // Main Full-Window Studio Body
            Expanded(
              child: Align(
                alignment: Alignment.topCenter,
                child: ConstrainedBox(
                  constraints: const BoxConstraints(maxWidth: 1260),
                  child: const Padding(
                    padding: EdgeInsets.symmetric(horizontal: 16),
                    child: ExportPanel(),
                  ),
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildMetaChip(IconData icon, String label) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 9, vertical: 4),
      decoration: BoxDecoration(
        color: AppTheme.cardBgElevated,
        borderRadius: BorderRadius.circular(8),
        border: Border.all(color: AppTheme.borderGlass),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          Icon(icon, size: 12, color: AppTheme.accentOrange),
          const SizedBox(width: 5),
          Text(
            label,
            style: TextStyle(
              fontSize: 10.5,
              fontWeight: FontWeight.w600,
              color: AppTheme.secondaryText,
            ),
          ),
        ],
      ),
    );
  }
}
