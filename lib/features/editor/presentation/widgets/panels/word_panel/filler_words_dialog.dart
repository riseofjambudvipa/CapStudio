import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../../../../../../app/theme.dart';
import '../../../../../../core/database/schemas/project.dart';
import '../../../../../../core/utils/premium_blur_dialog.dart';
import '../../../../../../core/widgets/app_snackbar.dart';
import '../../../../../../l10n/app_localizations.dart';
import '../../../../domain/auto_enhancement_service.dart';
import '../../../controllers/editor_controller.dart';

/// Dialog offering Transcript-linked filler word management:
/// 1. "Hide from Captions": removes speech hesitations ("um", "uh", "like") from subtitle display.
/// 2. "Cut from Video & Audio": automatically cuts the corresponding time spans from video segments,
///    jump-cutting hesitations out of both audio and video playback and final export.
/// 3. "Restore Filler Words": unhides previously hidden speech hesitations.
class FillerWordsDialog extends ConsumerWidget {
  final Project project;

  const FillerWordsDialog({
    super.key,
    required this.project,
  });

  static Future<void> show(BuildContext context, Project project) {
    return showDialog<void>(
      context: context,
      builder: (ctx) => FillerWordsDialog(project: project),
    );
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final mediaData = MediaQuery.of(context).copyWith(
      textScaler: MediaQuery.of(context).textScaler.clamp(
        minScaleFactor: 1.0,
        maxScaleFactor: 1.15,
      ),
    );
    final notifier = ref.read(editorProvider.notifier);
    final count = AutoEnhancementService.instance.countFillerWords(project.words);
    final l10n = AppLocalizations.of(context);

    return MediaQuery(
      data: mediaData,
      child: PremiumBlurDialog(
        maxWidth: 440,
        useScrollView: true,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                Container(
                  padding: const EdgeInsets.all(8),
                  decoration: BoxDecoration(
                    color: AppTheme.accentOrange.withValues(alpha: 0.15),
                    borderRadius: BorderRadius.circular(8),
                  ),
                  child: Icon(Icons.content_cut_rounded, size: 20, color: AppTheme.accentOrange),
                ),
                const SizedBox(width: 12),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        l10n?.fillerWordsRemovalTitle ?? 'AI FILLER WORD REMOVAL',
                        style: TextStyle(
                          fontSize: 13,
                          fontWeight: FontWeight.w900,
                          color: AppTheme.primaryText,
                          letterSpacing: 1.2,
                        ),
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                      ),
                    const SizedBox(height: 2),
                    Text(
                      l10n?.fillerWordsRemovalSubtitle ?? 'Transcript-linked text editing for speech hesitations',
                      style: TextStyle(fontSize: 11, color: AppTheme.secondaryText),
                    ),
                  ],
                ),
              ),
              IconButton(
                icon: Icon(Icons.close, size: 18, color: AppTheme.secondaryText),
                onPressed: () => Navigator.pop(context),
              ),
            ],
          ),
          Divider(color: AppTheme.dividerColor, height: 24),
          Container(
            padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 12),
            decoration: AppTheme.glassDecoration(
              color: AppTheme.cardBg.withValues(alpha: 0.5),
              borderRadius: 10,
              borderOpacity: 0.15,
            ),
            child: Row(
              children: [
                Icon(
                  count > 0 ? Icons.check_circle_outline_rounded : Icons.info_outline_rounded,
                  size: 20,
                  color: count > 0 ? AppTheme.accentGreen : AppTheme.secondaryText,
                ),
                const SizedBox(width: 10),
                Expanded(
                  child: Text(
                    count > 0
                        ? (l10n?.fillerWordsFound(count) ?? 'Found $count filler word${count == 1 ? '' : 's'} (um, uh, like, basically, etc.)')
                        : (l10n?.fillerWordsNone ?? 'No active filler words found in transcript.'),
                    style: TextStyle(
                      fontSize: 12,
                      fontWeight: FontWeight.w600,
                      color: count > 0 ? AppTheme.primaryText : AppTheme.secondaryText,
                    ),
                  ),
                ),
              ],
            ),
          ),
          const SizedBox(height: 18),
          Text(
            l10n?.chooseRemovalAction ?? 'CHOOSE REMOVAL ACTION',
            style: TextStyle(
              fontSize: 11,
              fontWeight: FontWeight.bold,
              color: AppTheme.mutedText,
              letterSpacing: 1.0,
            ),
          ),
          const SizedBox(height: 10),

          // Option 1: Cut from Video & Audio
          _buildActionCard(
            context: context,
            title: l10n?.cutFootageTitle ?? 'Cut Footage from Video & Audio',
            badge: l10n?.cutFootageBadge ?? 'TRANSCRIPT CUT',
            badgeColor: AppTheme.accentOrange,
            description:
                l10n?.cutFootageDesc ?? 'Splits video timeline segments and jump-cuts all hesitations out of the video and audio completely with anti-click crossfading.',
            icon: Icons.movie_filter_outlined,
            iconColor: AppTheme.accentOrange,
            enabled: count > 0,
            onTap: () {
              Navigator.pop(context);
              final cutsCount = notifier.cutFillerWordsFromVideo();
              AppSnackBar.show(
                context,
                l10n?.cutFillerWordsSuccess(cutsCount) ?? '✂️ Cut $cutsCount filler word pause${cutsCount == 1 ? '' : 's'} from video & audio!',
                type: SnackBarType.warning,
              );
            },
          ),
          const SizedBox(height: 10),

          // Option 2: Hide from Captions Only
          _buildActionCard(
            context: context,
            title: l10n?.hideFromCaptionsTitle ?? 'Hide from Captions Only',
            badge: l10n?.hideFromCaptionsBadge ?? 'SUBTITLES ONLY',
            badgeColor: AppTheme.accentCyan,
            description:
                l10n?.hideFromCaptionsDesc ?? 'Keeps original video footage and audio untouched. Only removes hesitations from subtitle text and animation overlays.',
            icon: Icons.subtitles_off_outlined,
            iconColor: AppTheme.accentCyan,
            enabled: count > 0,
            onTap: () {
              Navigator.pop(context);
              final hiddenCount = notifier.removeFillerWords();
              AppSnackBar.show(
                context,
                l10n?.hidingFillerWordsSuccess(hiddenCount) ?? 'Hiding $hiddenCount filler words from captions.',
                type: SnackBarType.info,
              );
            },
          ),
          const SizedBox(height: 10),

          // Option 3: Restore
          _buildActionCard(
            context: context,
            title: l10n?.restoreFillerWordsTitle ?? 'Restore All Filler Words',
            badge: l10n?.restoreFillerWordsBadge ?? 'UNDO',
            badgeColor: AppTheme.mutedText,
            description: l10n?.restoreFillerWordsDesc ?? 'Unhides any previously hidden speech hesitations across the transcript.',
            icon: Icons.restore_rounded,
            iconColor: AppTheme.accentGreen,
            enabled: true,
            onTap: () {
              Navigator.pop(context);
              final restored = notifier.restoreFillerWords();
              AppSnackBar.show(
                context,
                restored > 0
                    ? (l10n?.restoredFillerWordsSuccess(restored) ?? 'Restored $restored filler words.')
                    : (l10n?.noHiddenFillerWords ?? 'No hidden filler words to restore.'),
                type: restored > 0 ? SnackBarType.success : SnackBarType.info,
              );
            },
          ),
          const SizedBox(height: 16),
          Align(
            alignment: Alignment.centerRight,
            child: TextButton(
              onPressed: () => Navigator.pop(context),
              child: Text(
                l10n?.btnCancel ?? 'CLOSE',
                style: TextStyle(
                  fontSize: 12,
                  fontWeight: FontWeight.bold,
                  color: AppTheme.secondaryText,
                ),
              ),
            ),
          ),
        ],
      ),
    ),
  );
}

  Widget _buildActionCard({
    required BuildContext context,
    required String title,
    required String badge,
    required Color badgeColor,
    required String description,
    required IconData icon,
    required Color iconColor,
    required bool enabled,
    required VoidCallback onTap,
  }) {
    return Material(
      color: AppTheme.transparent,
      child: InkWell(
        borderRadius: BorderRadius.circular(10),
        onTap: enabled ? onTap : null,
        child: Container(
          padding: const EdgeInsets.all(12),
          decoration: AppTheme.glassDecoration(
            color: enabled ? AppTheme.cardBg.withValues(alpha: 0.35) : AppTheme.cardBg.withValues(alpha: 0.15),
            borderRadius: 10,
            borderOpacity: enabled ? 0.18 : 0.06,
          ),
          child: Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Container(
                padding: const EdgeInsets.all(8),
                decoration: BoxDecoration(
                  color: (enabled ? iconColor : AppTheme.mutedText).withValues(alpha: 0.12),
                  borderRadius: BorderRadius.circular(8),
                ),
                child: Icon(icon, size: 20, color: enabled ? iconColor : AppTheme.mutedText),
              ),
              const SizedBox(width: 12),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Row(
                      children: [
                        Flexible(
                          child: Text(
                            title,
                            style: TextStyle(
                              fontSize: 12,
                              fontWeight: FontWeight.bold,
                              color: enabled ? AppTheme.primaryText : AppTheme.mutedText,
                            ),
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                          ),
                        ),
                        const SizedBox(width: 8),
                        Container(
                          padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                          decoration: BoxDecoration(
                            color: (enabled ? badgeColor : AppTheme.mutedText).withValues(alpha: 0.15),
                            borderRadius: BorderRadius.circular(4),
                          ),
                          child: Text(
                            badge,
                            style: TextStyle(
                              fontSize: 9,
                              fontWeight: FontWeight.w900,
                              color: enabled ? badgeColor : AppTheme.mutedText,
                            ),
                          ),
                        ),
                      ],
                    ),
                    const SizedBox(height: 4),
                    Text(
                      description,
                      style: TextStyle(
                        fontSize: 11,
                        color: enabled ? AppTheme.secondaryText : AppTheme.mutedText,
                        height: 1.3,
                      ),
                    ),
                  ],
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
