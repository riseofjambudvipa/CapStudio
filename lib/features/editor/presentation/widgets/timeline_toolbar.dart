// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import '../../../../app/theme.dart';
import 'timeline_controls.dart';

/// Top toolbar for the timeline displaying trim action buttons on the left
/// and smooth zoom controls on the right, matching studio architecture.
class TimelineToolbar extends StatelessWidget {
  final double width;
  final double height;
  final String displayDurationText;
  final Widget zoomWidget;
  final VoidCallback onSplit;
  final VoidCallback onToggleExclusion;
  final VoidCallback onRippleDelete;
  final VoidCallback onReset;

  const TimelineToolbar({
    super.key,
    required this.width,
    required this.height,
    required this.displayDurationText,
    required this.zoomWidget,
    required this.onSplit,
    required this.onToggleExclusion,
    required this.onRippleDelete,
    required this.onReset,
  });

  @override
  Widget build(BuildContext context) {
    if (height >= 150) {
      // Expanded layout for tests and tall inspector views
      return Padding(
        padding: const EdgeInsets.symmetric(horizontal: 12.0, vertical: 4.0),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                Expanded(
                  child: Text(
                    displayDurationText,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(
                      fontFamily: 'monospace',
                      fontWeight: FontWeight.bold,
                      fontSize: 11,
                      color: AppTheme.secondaryText,
                    ),
                  ),
                ),
                zoomWidget,
              ],
            ),
            const SizedBox(height: 4),
            Align(
              alignment: Alignment.centerLeft,
              child: TimelineTrimActionButtons(
                isCompact: width < 720,
                onSplit: onSplit,
                onToggleExclusion: onToggleExclusion,
                onRippleDelete: onRippleDelete,
                onReset: onReset,
              ),
            ),
          ],
        ),
      );
    }

    // Sleek Single-Row Studio Layout (1:1 with reference studio architecture)
    return SingleChildScrollView(
      scrollDirection: Axis.horizontal,
      physics: const BouncingScrollPhysics(),
      child: Padding(
        padding: EdgeInsets.symmetric(
          horizontal: width >= 600 ? 12.0 : 8.0,
          vertical: 4.0,
        ),
        child: Row(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: [
            // Left: Split clip, Remove clip, Reset to original
            TimelineTrimActionButtons(
              isCompact: width < 680,
              onSplit: onSplit,
              onToggleExclusion: onToggleExclusion,
              onRippleDelete: onRippleDelete,
              onReset: onReset,
            ),
            const SizedBox(width: 8),

            // Right: [Zoom -]  ────⚪────  [Zoom +]
            zoomWidget,
          ],
        ),
      ),
    );
  }
}
