// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'dart:async';
import 'package:flutter/material.dart';
import '../../../../../app/theme.dart';
import '../../../../../core/audio/audio_service.dart';

/// Context menu modal / popup for video preview surface.
///
/// 1:1 match to viral studio architecture (Screenshot 2):
/// - `Crop Video`
/// - `Replace Video`
/// - `Video Fit` (`Cover`, `Fit`)
/// - `Playback Speed` (`0.5x`, `0.75x`, `1.0x`, `1.25x`, `1.5x`, `2.0x`)
class VideoPreviewContextMenu {
  VideoPreviewContextMenu._();

  static Future<void> show(
    BuildContext context, {
    required Offset position,
    required BoxFit currentFit,
    required double currentSpeed,
    required VoidCallback onCropVideo,
    required VoidCallback onReplaceVideo,
    required ValueChanged<BoxFit> onVideoFitChanged,
    required ValueChanged<double> onPlaybackSpeedChanged,
  }) async {
    unawaited(AudioService.instance.playSfx('click', 0.2));

    final screenSize = MediaQuery.of(context).size;
    final maxLeft = (screenSize.width - 230.0) > 16.0 ? (screenSize.width - 230.0) : 16.0;
    final maxTop = (screenSize.height - 240.0) > 16.0 ? (screenSize.height - 240.0) : 16.0;
    final left = position.dx.clamp(16.0, maxLeft);
    final top = position.dy.clamp(16.0, maxTop);

    await showDialog<void>(
      context: context,
      barrierColor: Colors.transparent,
      builder: (ctx) => Stack(
        children: [
          GestureDetector(
            onTap: () => Navigator.pop(ctx),
            behavior: HitTestBehavior.opaque,
            child: const SizedBox.expand(),
          ),
          Positioned(
            left: left,
            top: top,
            child: Material(
              color: Colors.transparent,
              child: Container(
                width: 220,
                padding: const EdgeInsets.symmetric(vertical: 6),
                decoration: BoxDecoration(
                  color: AppTheme.cardBgElevated,
                  borderRadius: BorderRadius.circular(10),
                  border: Border.all(color: AppTheme.borderGlass),
                  boxShadow: [
                    BoxShadow(
                      color: Colors.black.withValues(alpha: 0.35),
                      blurRadius: 16,
                      offset: const Offset(0, 4),
                    ),
                  ],
                ),
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    _buildMenuItem(
                      icon: Icons.crop_outlined,
                      label: 'Crop Video',
                      onTap: () {
                        Navigator.pop(ctx);
                        onCropVideo();
                      },
                    ),
                    _buildMenuItem(
                      icon: Icons.refresh_rounded,
                      label: 'Replace Video',
                      onTap: () {
                        Navigator.pop(ctx);
                        onReplaceVideo();
                      },
                    ),
                    Divider(color: AppTheme.dividerColor, height: 10),
                    _buildSubmenuRow(
                      context,
                      icon: Icons.aspect_ratio_rounded,
                      label: 'Video Fit',
                      currentValue: currentFit == BoxFit.cover ? 'Cover' : 'Fit',
                      options: const [
                        (label: 'Cover', value: BoxFit.cover),
                        (label: 'Fit', value: BoxFit.contain),
                      ],
                      onSelected: (fit) {
                        Navigator.pop(ctx);
                        onVideoFitChanged(fit);
                      },
                    ),
                    _buildSubmenuRow(
                      context,
                      icon: Icons.fast_forward_rounded,
                      label: 'Playback Speed',
                      currentValue: '${currentSpeed}x',
                      options: const [
                        (label: '0.5x', value: 0.5),
                        (label: '0.75x', value: 0.75),
                        (label: '1.0x', value: 1.0),
                        (label: '1.25x', value: 1.25),
                        (label: '1.5x', value: 1.5),
                        (label: '2.0x', value: 2.0),
                      ],
                      onSelected: (speed) {
                        Navigator.pop(ctx);
                        onPlaybackSpeedChanged(speed);
                      },
                    ),
                  ],
                ),
              ),
            ),
          ),
        ],
      ),
    );
  }

  static Widget _buildMenuItem({
    required IconData icon,
    required String label,
    required VoidCallback onTap,
  }) {
    return InkWell(
      onTap: onTap,
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
        child: Row(
          children: [
            Icon(icon, size: 15, color: AppTheme.secondaryText),
            const SizedBox(width: 10),
            Text(
              label,
              style: TextStyle(
                fontSize: 12,
                fontWeight: FontWeight.w500,
                color: AppTheme.primaryText,
              ),
            ),
          ],
        ),
      ),
    );
  }

  static Widget _buildSubmenuRow<T>(
    BuildContext context, {
    required IconData icon,
    required String label,
    required String currentValue,
    required List<({String label, T value})> options,
    required ValueChanged<T> onSelected,
  }) {
    return PopupMenuButton<T>(
      color: AppTheme.cardBgElevated,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(8),
        side: BorderSide(color: AppTheme.borderGlass),
      ),
      onSelected: onSelected,
      itemBuilder: (ctx) => options.map((opt) {
        return PopupMenuItem<T>(
          value: opt.value,
          child: Text(
            opt.label,
            style: TextStyle(
              fontSize: 12,
              fontWeight: opt.label == currentValue
                  ? FontWeight.bold
                  : FontWeight.normal,
              color: opt.label == currentValue
                  ? AppTheme.accentOrange
                  : AppTheme.primaryText,
            ),
          ),
        );
      }).toList(),
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
        child: Row(
          children: [
            Icon(icon, size: 15, color: AppTheme.secondaryText),
            const SizedBox(width: 10),
            Expanded(
              child: Text(
                label,
                style: TextStyle(
                  fontSize: 12,
                  fontWeight: FontWeight.w500,
                  color: AppTheme.primaryText,
                ),
              ),
            ),
            Text(
              currentValue,
              style: TextStyle(
                fontSize: 11,
                color: AppTheme.mutedText,
              ),
            ),
            const SizedBox(width: 4),
            Icon(Icons.chevron_right, size: 14, color: AppTheme.mutedText),
          ],
        ),
      ),
    );
  }
}
