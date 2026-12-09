import 'package:flutter/material.dart';
import '../../../../core/database/schemas/project.dart';
import '../../../../l10n/app_localizations.dart';
import '../controllers/editor_controller.dart';

/// Helper actions for splitting, excluding, and ripple-deleting timeline clips.
class TimelineSegmentActions {
  TimelineSegmentActions._();

  static void splitClip({
    required BuildContext context,
    required double currentTime,
    required double trimStart,
    required double trimEnd,
    required EditorController editorNotifier,
  }) {
    final l10n = AppLocalizations.of(context);
    if (currentTime > trimStart && currentTime < trimEnd) {
      editorNotifier.splitSegmentAtTime(currentTime);
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: Text(l10n?.splitTimelineAt(currentTime.toStringAsFixed(2)) ??
              'Split timeline at ${currentTime.toStringAsFixed(2)}s.'),
          duration: const Duration(seconds: 2),
        ),
      );
    } else {
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: Text(l10n?.splitTimelineError ??
              'Playhead must be inside the active region to split.'),
          duration: const Duration(seconds: 2),
        ),
      );
    }
  }

  static void toggleExclusion({
    required BuildContext context,
    required double currentTime,
    required EditorController editorNotifier,
  }) {
    final l10n = AppLocalizations.of(context);
    editorNotifier.toggleSegmentDeleted(currentTime);
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text(l10n?.exclusionToggled ??
            'Toggled segment exclusion under playhead.'),
        duration: const Duration(seconds: 2),
      ),
    );
  }

  static void resetSplits({
    required BuildContext context,
    required EditorController editorNotifier,
  }) {
    final l10n = AppLocalizations.of(context);
    editorNotifier.resetSegments();
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text(l10n?.splitsReset ??
            'Reset all timeline splits and exclusions.'),
        duration: const Duration(seconds: 2),
      ),
    );
  }

  static void rippleDeleteGaps({
    required BuildContext context,
    required List<VideoSegmentSchema>? segments,
    required EditorController editorNotifier,
  }) {
    final hasDeleted =
        segments?.any((s) => s.isDeleted == true) ?? false;
    if (!hasDeleted) {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(
          content: Text(
              'No deleted segments to ripple. Exclude or cut a clip first.'),
          duration: Duration(seconds: 2),
        ),
      );
      return;
    }
    editorNotifier.rippleDeleteAllDeletedSegments();
    ScaffoldMessenger.of(context).showSnackBar(
      const SnackBar(
        content: Text(
            'Ripple delete applied: closed dead air gaps and aligned timeline.'),
        duration: Duration(seconds: 2),
      ),
    );
  }
}
