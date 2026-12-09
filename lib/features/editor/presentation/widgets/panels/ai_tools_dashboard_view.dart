// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../../../../../app/theme.dart';
import '../../../../../app/theme_provider.dart';
import '../../../../../core/audio/audio_service.dart';
import '../../../../../core/database/schemas/project.dart';
import '../../../../../core/logger/logger_service.dart';
import '../../../../../core/video/silence_detector.dart';
import '../../../../../core/video/editor_extended_prefs_service.dart';
import '../../../domain/b_roll_service.dart';
import '../../controllers/editor_controller.dart';
import '../../controllers/editor_state.dart';
import '../../../../dashboard/presentation/views/dashboard/magic_clips_dialog.dart';

/// Professional AI Tools Studio View providing CapStudio's integrated AI studio suite:
/// - Four curated sections: "Hook Them", "Sound Good", "Look Good", and "Shorts & Virality"
/// - 9 AI Supertools with status indicators, descriptions, and direct actions:
///   1. `AI Captions` -> `[ Style ]`, `[ Edit ]`
///   2. `AI Auto B-rolls` -> `[ +2 Activate ]`
///   3. `AI Auto Zooms` -> `[ Edit ]`
///   4. `AI Hook Title` -> `[ Edit ]` (opens Hook Title Studio)
///   5. `Clean Audio` -> `[ Activate ]` / `[ Active ]` (persisted audio denoise flag)
///   6. `Remove Silence` -> `[ Activate ]` (instant pause removal jump-cuts)
///   7. `Studio Color Grade` -> `[ Activate ]` / `[ Active ]` (contrast/warmth boost toggle)
///   8. `Remove Bad Takes` -> `[ Activate ]` (filler word & stumble trimming)
///   9. `AI Magic Clips` -> `[ Generate ]` (AI viral short extraction with 0-100 scores)
class AiToolsDashboardView extends ConsumerStatefulWidget {
  final VoidCallback? onOpenSilenceRemover;

  const AiToolsDashboardView({
    super.key,
    this.onOpenSilenceRemover,
  });

  @override
  ConsumerState<AiToolsDashboardView> createState() => _AiToolsDashboardViewState();
}

class _AiToolsDashboardViewState extends ConsumerState<AiToolsDashboardView> {
  void _activateAutoBRoll(BuildContext context, WidgetRef ref) async {
    final project = ref.read(editorProvider).project;
    if (project == null || project.words.isEmpty) {
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: const Text('No spoken words found to generate AI B-Roll.'),
          backgroundColor: AppTheme.accentOrange,
        ),
      );
      return;
    }

    try {
      await AudioService.instance.playSfx('whoosh', 0.5);
      final generatedClips = await BRollSuggestionService.instance.autoGenerateAiMagicBRoll(
        words: project.words,
        projectDuration: project.duration,
      );

      if (generatedClips.isNotEmpty) {
        ref.read(editorProvider.notifier).setBRollClips(generatedClips);
        ref.read(editorProvider.notifier).setActiveTab(EditorTab.broll);
        if (context.mounted) {
          ScaffoldMessenger.of(context).showSnackBar(
            SnackBar(
              content: Text('Auto B-rolls applied: ${generatedClips.length} cinematic clips inserted!'),
              backgroundColor: AppTheme.accentGreen,
            ),
          );
        }
      }
    } catch (e) {
      LoggerService.instance.error('AiToolsDashboardView', 'Auto B-roll error: $e');
    }
  }

  Future<void> _activateRemoveSilence(BuildContext context, WidgetRef ref) async {
    if (widget.onOpenSilenceRemover != null) {
      widget.onOpenSilenceRemover!();
      return;
    }
    final project = ref.read(editorProvider).project;
    if (project == null || project.words.isEmpty) {
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: const Text('Please transcribe audio to detect silence gaps.'),
          backgroundColor: AppTheme.accentOrange,
        ),
      );
      return;
    }

    try {
      await AudioService.instance.playSfx('whoosh', 0.4);
      final silences = await SilenceDetector().detectSilence(
        videoPath: project.videoPath,
        noiseThreshold: -35.0,
        durationThreshold: 0.35,
        words: project.words,
        totalDuration: project.duration,
      );

      if (silences.isEmpty) {
        if (context.mounted) {
          ScaffoldMessenger.of(context).showSnackBar(
            const SnackBar(
              content: Text('No silence pauses found (>0.35s). Audio pacing is already optimal!'),
            ),
          );
        }
        return;
      }

      final totalSilence = silences.fold<double>(0.0, (acc, s) => acc + s.duration);
      final activeSegments = SilenceDetector().generateActiveSegments(
        silenceSegments: silences,
        totalDuration: project.duration,
      );

      final newSegments = activeSegments
          .map((s) => VideoSegmentSchema()
            ..start = s.start
            ..end = s.end
            ..isDeleted = false)
          .toList();

      ref.read(editorProvider.notifier).applySegments(newSegments);
      await AudioService.instance.playSfx('ding', 0.5);

      if (context.mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text('Tightened pacing: applied ${silences.length} jump-cuts (${totalSilence.toStringAsFixed(1)}s dead air removed)!'),
            backgroundColor: AppTheme.accentGreen,
          ),
        );
      }
    } catch (e) {
      LoggerService.instance.error('AiToolsDashboardView', 'Remove silence failed: $e');
    }
  }

  void _toggleCleanAudio(BuildContext context, WidgetRef ref, bool currentlyActive) {
    final nextState = !currentlyActive;
    AudioService.instance.playSfx('ding', 0.5);
    final projectId = ref.read(editorProvider).project?.projectId;
    if (projectId != null && projectId.isNotEmpty) {
      final prev = EditorExtendedPrefsService.instance.getPrefs(projectId);
      EditorExtendedPrefsService.instance.savePrefs(
        projectId,
        prev.copyWith(cleanAudioEnabled: nextState),
      );
      setState(() {});
    }
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text(
          nextState
              ? 'Clean Audio denoise & loudnorm filter enabled for export.'
              : 'Clean Audio filter disabled.',
        ),
        backgroundColor: nextState ? AppTheme.accentGreen : AppTheme.accentOrange,
      ),
    );
  }

  void _toggleColorGrade(BuildContext context, WidgetRef ref, bool isGraded) {
    final nextState = !isGraded;
    AudioService.instance.playSfx('click', 0.4);
    ref.read(editorProvider.notifier).updateVideoColorGrading(
      brightness: nextState ? 1.03 : 1.0,
      contrast: nextState ? 1.07 : 1.0,
      saturation: nextState ? 1.05 : 1.0,
      temperature: nextState ? 1.02 : 1.0,
    );
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text(
          nextState
              ? 'Studio Color Grade applied (balanced contrast & warmth).'
              : 'Studio Color Grade reset to original.',
        ),
        backgroundColor: nextState ? AppTheme.accentGreen : AppTheme.accentOrange,
      ),
    );
  }

  void _activateRemoveBadTakes(BuildContext context, WidgetRef ref) {
    AudioService.instance.playSfx('whoosh', 0.4);
    final notifier = ref.read(editorProvider.notifier);
    final cutCount = notifier.cutFillerWordsFromVideo();
    final wordCount = notifier.removeFillerWords();
    final count = cutCount > wordCount ? cutCount : wordCount;
    if (count > 0) {
      AudioService.instance.playSfx('ding', 0.5);
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: Text('Removed $count hesitation filler words and bad takes from transcript!'),
          backgroundColor: AppTheme.accentGreen,
        ),
      );
    } else {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(
          content: Text('No repetitive bad takes or filler stumbles found in transcript.'),
        ),
      );
    }
  }

  @override
  Widget build(BuildContext context) {
    ref.watch(themeProvider);
    final state = ref.watch(editorProvider);
    final hasCaptions = state.project?.words.isNotEmpty ?? false;
    final hasHook = state.hookTitleConfig.hasText;
    final hasBRolls = state.bRollClips.isNotEmpty;
    final hasZooms = state.zoomCues.isNotEmpty;
    final projectId = state.project?.projectId;
    final cleanAudioActive = projectId != null &&
        projectId.isNotEmpty &&
        EditorExtendedPrefsService.instance.getPrefs(projectId).cleanAudioEnabled;
    final isColorGraded = (state.videoBrightness - 1.0).abs() > 0.005 ||
        (state.videoContrast - 1.0).abs() > 0.005 ||
        (state.videoSaturation - 1.0).abs() > 0.005 ||
        (state.videoTemperature - 1.0).abs() > 0.005;

    return SingleChildScrollView(
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          // Section 1: Hook Them
          _buildSectionHeader('Hook Them'),
          const SizedBox(height: 10),
          _buildToolRow(
            context: context,
            title: 'AI Captions',
            description: 'Auto-generate styled subtitles',
            isActive: hasCaptions,
            icon: hasCaptions ? Icons.check : Icons.subtitles_outlined,
            iconBg: hasCaptions ? AppTheme.accentOrange : AppTheme.surfaceDim,
            actions: [
              _buildActionButton(
                label: 'Style',
                onTap: () {
                  AudioService.instance.playSfx('click', 0.4);
                  ref.read(editorProvider.notifier).setActiveTab(EditorTab.style);
                },
              ),
              const SizedBox(width: 6),
              _buildActionButton(
                label: 'Edit',
                onTap: () {
                  AudioService.instance.playSfx('click', 0.4);
                  ref.read(editorProvider.notifier).setActiveTab(EditorTab.caption);
                },
              ),
            ],
          ),
          const SizedBox(height: 8),
          _buildToolRow(
            context: context,
            title: 'AI Auto B-rolls',
            description: 'Swap moments with relevant footage',
            isActive: hasBRolls,
            icon: hasBRolls ? Icons.check : Icons.video_library_outlined,
            iconBg: hasBRolls ? AppTheme.accentOrange : AppTheme.surfaceDim,
            actions: [
              _buildActionButton(
                label: 'Activate',
                isPrimary: true,
                onTap: () => _activateAutoBRoll(context, ref),
              ),
            ],
          ),
          const SizedBox(height: 8),
          _buildToolRow(
            context: context,
            title: 'AI Auto Zooms',
            description: 'Auto-zoom on key moments',
            isActive: hasZooms,
            icon: hasZooms ? Icons.check : Icons.zoom_in_outlined,
            iconBg: hasZooms ? AppTheme.accentOrange : AppTheme.surfaceDim,
            actions: [
              _buildActionButton(
                label: 'Edit',
                onTap: () {
                  AudioService.instance.playSfx('click', 0.4);
                  ref.read(editorProvider.notifier).setActiveTab(EditorTab.broll);
                },
              ),
            ],
          ),
          const SizedBox(height: 8),
          _buildToolRow(
            context: context,
            title: 'AI Hook Title',
            description: 'Generate an attention-grabbing intro',
            isActive: hasHook,
            icon: hasHook ? Icons.check : Icons.anchor_outlined,
            iconBg: hasHook ? AppTheme.accentOrange : AppTheme.surfaceDim,
            actions: [
              _buildActionButton(
                label: 'Edit',
                onTap: () {
                  AudioService.instance.playSfx('click', 0.4);
                  ref.read(editorProvider.notifier).setActiveTab(EditorTab.hookTitle);
                },
              ),
            ],
          ),
          const SizedBox(height: 24),

          // Section 2: Sound Good
          _buildSectionHeader('Sound Good'),
          const SizedBox(height: 10),
          _buildToolRow(
            context: context,
            title: 'Clean Audio',
            description: 'Make your audio sound professional',
            isActive: cleanAudioActive,
            icon: cleanAudioActive ? Icons.check : Icons.volume_up_outlined,
            iconBg: cleanAudioActive ? AppTheme.accentOrange : AppTheme.surfaceDim,
            actions: [
              _buildActionButton(
                label: cleanAudioActive ? 'Active' : 'Activate',
                isPrimary: !cleanAudioActive,
                onTap: () => _toggleCleanAudio(context, ref, cleanAudioActive),
              ),
            ],
          ),
          const SizedBox(height: 8),
          _buildToolRow(
            context: context,
            title: 'Remove Silence',
            description: 'Cut pauses to tighten pacing',
            icon: Icons.mic_off_outlined,
            iconBg: AppTheme.surfaceDim,
            actions: [
              _buildActionButton(
                label: 'Activate',
                isPrimary: true,
                onTap: () => _activateRemoveSilence(context, ref),
              ),
            ],
          ),
          const SizedBox(height: 24),

          // Section 3: Look Good
          _buildSectionHeader('Look Good'),
          const SizedBox(height: 10),
          _buildToolRow(
            context: context,
            title: 'Studio Color Grade',
            description: 'Enhance brightness, contrast & warmth',
            isActive: isColorGraded,
            icon: isColorGraded ? Icons.check : Icons.tune_outlined,
            iconBg: isColorGraded ? AppTheme.accentOrange : AppTheme.surfaceDim,
            actions: [
              _buildActionButton(
                label: isColorGraded ? 'Reset' : 'Activate',
                isPrimary: !isColorGraded,
                onTap: () => _toggleColorGrade(context, ref, isColorGraded),
              ),
            ],
          ),
          const SizedBox(height: 8),
          _buildToolRow(
            context: context,
            title: 'Remove Bad Takes',
            description: 'Detect and remove repeated takes',
            icon: Icons.thumb_down_outlined,
            iconBg: AppTheme.surfaceDim,
            actions: [
              _buildActionButton(
                label: 'Activate',
                onTap: () => _activateRemoveBadTakes(context, ref),
              ),
            ],
          ),
          const SizedBox(height: 24),

          // Section 4: Shorts & Virality
          _buildSectionHeader('Shorts & Virality'),
          const SizedBox(height: 10),
          _buildToolRow(
            context: context,
            title: 'AI Magic Clips',
            description: 'Auto-detect viral shorts with hook scores (0-100)',
            icon: Icons.auto_awesome,
            iconBg: AppTheme.accentOrange,
            actions: [
              _buildActionButton(
                label: 'Generate',
                isPrimary: true,
                onTap: () {
                  AudioService.instance.playSfx('click', 0.4);
                  MagicClipsDialog.show(context);
                },
              ),
            ],
          ),
          const SizedBox(height: 24),
        ],
      ),
    );
  }

  Widget _buildSectionHeader(String title) {
    return Text(
      title,
      style: TextStyle(
        fontSize: 13,
        fontWeight: FontWeight.bold,
        color: AppTheme.primaryText,
        letterSpacing: 0.3,
      ),
    );
  }

  Widget _buildToolRow({
    required BuildContext context,
    required String title,
    required String description,
    required IconData icon,
    required Color iconBg,
    bool isActive = false,
    required List<Widget> actions,
  }) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 12),
      decoration: BoxDecoration(
        color: AppTheme.cardBgElevated,
        borderRadius: BorderRadius.circular(12),
        border: Border.all(color: AppTheme.borderGlass),
      ),
      child: Row(
        children: [
          // Left Status Indicator Circle
          Container(
            width: 28,
            height: 28,
            decoration: BoxDecoration(
              color: iconBg,
              shape: BoxShape.circle,
            ),
            child: Center(
              child: Icon(
                icon,
                size: 15,
                color: isActive ? Colors.white : AppTheme.secondaryText,
              ),
            ),
          ),
          const SizedBox(width: 12),

          // Center Title + Description
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              mainAxisSize: MainAxisSize.min,
              children: [
                Text(
                  title,
                  style: TextStyle(
                    fontSize: 13,
                    fontWeight: FontWeight.bold,
                    color: AppTheme.primaryText,
                  ),
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                ),
                const SizedBox(height: 2),
                Text(
                  description,
                  style: TextStyle(
                    fontSize: 11,
                    color: AppTheme.mutedText,
                  ),
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                ),
              ],
            ),
          ),
          const SizedBox(width: 8),

          // Actions
          Row(
            mainAxisSize: MainAxisSize.min,
            children: actions,
          ),
        ],
      ),
    );
  }

  Widget _buildActionButton({
    required String label,
    required VoidCallback onTap,
    bool isPrimary = false,
  }) {
    return InkWell(
      onTap: onTap,
      borderRadius: BorderRadius.circular(6),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
        decoration: BoxDecoration(
          color: isPrimary ? AppTheme.accentOrange : AppTheme.surfaceDim,
          borderRadius: BorderRadius.circular(6),
          border: Border.all(
            color: isPrimary ? AppTheme.accentOrange : AppTheme.borderGlass,
          ),
        ),
        child: Text(
          label,
          style: TextStyle(
            fontSize: 11,
            fontWeight: FontWeight.bold,
            color: isPrimary ? AppTheme.onAccentText : AppTheme.primaryText,
          ),
        ),
      ),
    );
  }
}
