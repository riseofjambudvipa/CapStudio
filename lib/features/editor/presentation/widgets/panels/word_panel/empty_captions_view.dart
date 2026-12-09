// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../../../../../../app/theme.dart';
import '../../../../../../core/database/schemas/project.dart';
import '../../../controllers/editor_controller.dart';
import '../../../controllers/editor_state.dart';
import 'add_caption_card.dart';

/// Empty state view for captions list when no subtitle words are loaded.
class EmptyCaptionsView extends ConsumerWidget {
  final Project project;
  final VoidCallback onImportSubtitleFile;
  final VoidCallback? onOpenStt;

  const EmptyCaptionsView({
    super.key,
    required this.project,
    required this.onImportSubtitleFile,
    this.onOpenStt,
  });

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final currentTime = ref.watch(editorProvider.select((s) => s.currentTime));
    final isDemoProject = project.videoPath.contains('demo') || project.name.toLowerCase().contains('demo');
    final duration = project.duration > 0 ? project.duration : 60.0;

    return SingleChildScrollView(
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 20),
      child: Column(
        children: [
          // ── Empty state icon + message ──
          Container(
            padding: const EdgeInsets.all(14),
            decoration: BoxDecoration(
              color: AppTheme.accentOrange.withValues(alpha: 0.10),
              shape: BoxShape.circle,
            ),
            child: Icon(Icons.subtitles_off_rounded, size: 32, color: AppTheme.accentOrange),
          ),
          const SizedBox(height: 12),
          Text(
            'No Captions in Project',
            style: TextStyle(fontSize: 15, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
          ),
          const SizedBox(height: 6),
          Text(
            'Add captions manually, import a subtitle file, or auto-transcribe.',
            style: TextStyle(fontSize: 11, color: AppTheme.secondaryText, height: 1.4),
            textAlign: TextAlign.center,
          ),
          const SizedBox(height: 20),

          // ── 1. Add caption at custom time ──
          AddCaptionAtTimeCard(
            currentTime: currentTime,
            maxDuration: duration,
            onAdd: (start, end, text) {
              ref.read(editorProvider.notifier).addCaptionAtPlayhead(
                text: text,
                atTime: start,
                duration: end - start,
              );
            },
          ),
          const SizedBox(height: 10),

          // ── 2. Import SRT/VTT ──
          SizedBox(
            width: double.infinity,
            child: OutlinedButton.icon(
              icon: Icon(Icons.file_open_rounded, size: 16, color: AppTheme.accentCyan),
              label: Text(
                'IMPORT SRT / VTT FILE',
                style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.accentCyan),
              ),
              style: OutlinedButton.styleFrom(
                side: BorderSide(color: AppTheme.accentCyan.withValues(alpha: 0.4)),
                padding: const EdgeInsets.symmetric(vertical: 12),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
              ),
              onPressed: onImportSubtitleFile,
            ),
          ),
          const SizedBox(height: 10),

          // ── 3. Auto-transcribe ──
          SizedBox(
            width: double.infinity,
            child: OutlinedButton.icon(
              icon: Icon(Icons.record_voice_over_rounded, size: 16, color: AppTheme.accentOrange),
              label: Text(
                'AUTO-TRANSCRIBE AUDIO (STT)',
                style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.accentOrange),
              ),
              style: OutlinedButton.styleFrom(
                side: BorderSide(color: AppTheme.accentOrange.withValues(alpha: 0.4)),
                padding: const EdgeInsets.symmetric(vertical: 12),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
              ),
              onPressed: () {
                if (onOpenStt != null) {
                  onOpenStt!();
                } else {
                  ref.read(editorProvider.notifier).setActiveTab(EditorTab.transcription);
                }
              },
            ),
          ),

          // ── 4. Restore demo subtitles ──
          if (isDemoProject) ...[
            const SizedBox(height: 10),
            SizedBox(
              width: double.infinity,
              child: OutlinedButton.icon(
                icon: Icon(Icons.restore_rounded, size: 16, color: AppTheme.accentGreen),
                label: Text(
                  'RESTORE DEMO SUBTITLES',
                  style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.accentGreen),
                ),
                style: OutlinedButton.styleFrom(
                  side: BorderSide(color: AppTheme.accentGreen.withValues(alpha: 0.4)),
                  padding: const EdgeInsets.symmetric(vertical: 12),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                ),
                onPressed: () async {
                  final messenger = ScaffoldMessenger.of(context);
                  final success = await ref.read(editorProvider.notifier).restoreDemoSubtitles();
                  if (success) {
                    messenger.showSnackBar(
                      SnackBar(
                        content: const Text('Restored demo subtitles'),
                        backgroundColor: AppTheme.accentGreen,
                      ),
                    );
                  }
                },
              ),
            ),
          ],
        ],
      ),
    );
  }
}
