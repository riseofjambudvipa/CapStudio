// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:io';
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/material.dart';
import '../../../../app/theme.dart';
import '../../../../core/video/b_roll_models.dart';

/// Real-time live video overlay for B-Roll cutaways.
/// Renders full-bleed over the primary video player and below captions.
class BRollOverlay extends StatelessWidget {
  final double currentTime;
  final List<BRollClip> bRollClips;
  final double videoWidth;
  final double videoHeight;

  const BRollOverlay({
    super.key,
    required this.currentTime,
    required this.bRollClips,
    this.videoWidth = 1920,
    this.videoHeight = 1080,
  });

  @override
  Widget build(BuildContext context) {
    if (bRollClips.isEmpty) return const SizedBox.shrink();

    // Find active clip at the current playhead timestamp
    final activeClip = bRollClips.cast<BRollClip?>().firstWhere(
      (clip) =>
          clip != null &&
          currentTime >= clip.startTime &&
          currentTime <= clip.endTime,
      orElse: () => null,
    );

    if (activeClip == null) return const SizedBox.shrink();

    // Compute transition opacity (fade in / fade out)
    double transitionOpacity = 1.0;
    final timeIntoClip = currentTime - activeClip.startTime;
    final timeRemaining = activeClip.endTime - currentTime;
    final transDuration = activeClip.transitionDuration > 0
        ? activeClip.transitionDuration
        : 0.35;

    if (activeClip.hasTransitionIn && timeIntoClip < transDuration && transDuration > 0) {
      transitionOpacity = (timeIntoClip / transDuration).clamp(0.05, 1.0);
    } else if (activeClip.hasTransitionOut && timeRemaining < transDuration && transDuration > 0) {
      transitionOpacity = (timeRemaining / transDuration).clamp(0.05, 1.0);
    }

    final mediaContent = _buildMediaContent(activeClip, fit: BoxFit.cover);

    if (activeClip.isSplit3565 || activeClip.isSplit5050) {
      final splitFraction = activeClip.isSplit3565 ? 0.35 : 0.50;
      return Positioned.fill(
        child: Align(
          alignment: Alignment.topCenter,
          child: FractionallySizedBox(
            widthFactor: 1.0,
            heightFactor: splitFraction,
            child: Opacity(
              opacity: transitionOpacity,
              child: Container(
                decoration: BoxDecoration(
                  border: Border(
                    bottom: BorderSide(
                      color: Colors.white.withValues(alpha: 0.8),
                      width: 2.0,
                    ),
                  ),
                  boxShadow: [
                    BoxShadow(
                      color: Colors.black.withValues(alpha: 0.55),
                      blurRadius: 12,
                      offset: const Offset(0, 4),
                    ),
                  ],
                ),
                clipBehavior: Clip.antiAlias,
                child: mediaContent,
              ),
            ),
          ),
        ),
      );
    }

    if (activeClip.isPictureInPicture) {
      final isPortrait = videoHeight > videoWidth;
      final pipWidth = isPortrait ? 135.0 : 210.0;
      final pipHeight = isPortrait ? 180.0 : 120.0;
      final pos = activeClip.pipPosition;
      final isTop = pos == 'top_left' || pos == 'top_right' || pos.isEmpty;
      final isLeft = pos == 'top_left' || pos == 'bottom_left';

      return Positioned(
        top: isTop ? 20 : null,
        bottom: isTop ? null : 20,
        left: isLeft ? 16 : null,
        right: isLeft ? null : 16,
        width: pipWidth,
        height: pipHeight,
        child: Opacity(
          opacity: transitionOpacity,
          child: Container(
            decoration: BoxDecoration(
              borderRadius: BorderRadius.circular(12),
              border: Border.all(
                color: Colors.white.withValues(alpha: 0.85),
                width: 2.0,
              ),
              boxShadow: [
                BoxShadow(
                  color: Colors.black.withValues(alpha: 0.55),
                  blurRadius: 16,
                  spreadRadius: 2,
                  offset: const Offset(0, 4),
                ),
              ],
            ),
            clipBehavior: Clip.antiAlias,
            child: Stack(
              fit: StackFit.expand,
              children: [
                mediaContent,
                // Sleek PiP indicator badge
                Positioned(
                  top: 6,
                  right: 6,
                  child: Container(
                    padding: const EdgeInsets.symmetric(horizontal: 5, vertical: 2),
                    decoration: BoxDecoration(
                      color: Colors.black.withValues(alpha: 0.72),
                      borderRadius: BorderRadius.circular(4),
                    ),
                    child: const Text(
                      'PiP',
                      style: TextStyle(
                        color: Colors.white,
                        fontSize: 8.5,
                        fontWeight: FontWeight.w800,
                        letterSpacing: 0.5,
                      ),
                    ),
                  ),
                ),
              ],
            ),
          ),
        ),
      );
    }

    return Positioned.fill(
      child: Opacity(
        opacity: transitionOpacity,
        child: SizedBox.expand(
          child: mediaContent,
        ),
      ),
    );
  }

  Widget _buildMediaContent(BRollClip clip, {required BoxFit fit}) {
    // Check inline base64 data URI (Web local image / brand watermark)
    final dataUri = clip.thumbnailPath.startsWith('data:image/')
        ? clip.thumbnailPath
        : (clip.mediaPath.startsWith('data:image/') ? clip.mediaPath : '');
    if (dataUri.isNotEmpty) {
      final commaIdx = dataUri.indexOf(',');
      if (commaIdx != -1) {
        try {
          final bytes = base64Decode(dataUri.substring(commaIdx + 1));
          return Image.memory(
            bytes,
            fit: fit,
            errorBuilder: (_, __, ___) => _buildFallback(clip, error: true),
          );
        } catch (e) {
          debugPrint('BRollOverlay base64 decode failed: $e');
        }
      }
    }

    // Check network or blob URL (poster thumbnail or direct image/video url)
    final netUrl = (clip.thumbnailPath.startsWith('http') || clip.thumbnailPath.startsWith('blob:'))
        ? clip.thumbnailPath
        : ((clip.mediaPath.startsWith('http') || clip.mediaPath.startsWith('blob:')) ? clip.mediaPath : '');
    if (netUrl.isNotEmpty) {
      return Image.network(
        netUrl,
        fit: fit,
        errorBuilder: (_, __, ___) => _buildFallback(clip, error: true),
      );
    }

    // Check thumbnail in asset bundle
    if (clip.thumbnailPath.startsWith('assets/')) {
      return Image.asset(
        clip.thumbnailPath,
        fit: fit,
        errorBuilder: (_, __, ___) => _buildFallback(clip, error: true),
      );
    }

    // Check thumbnail on local disk
    if (!kIsWeb && clip.thumbnailPath.isNotEmpty && File(clip.thumbnailPath).existsSync()) {
      return Image.file(
        File(clip.thumbnailPath),
        fit: fit,
        errorBuilder: (_, __, ___) => _buildFallback(clip, error: true),
      );
    }

    // Check asset bundle path for media
    if (clip.mediaPath.startsWith('assets/')) {
      if (clip.isImage) {
        return Image.asset(
          clip.mediaPath,
          fit: fit,
          errorBuilder: (_, __, ___) => _buildFallback(clip, error: true),
        );
      } else {
        return _buildVideoPreviewCard(clip);
      }
    }

    // Check local disk file
    if (!kIsWeb && File(clip.mediaPath).existsSync()) {
      if (!clip.isVideo) {
        return Image.file(
          File(clip.mediaPath),
          fit: fit,
          errorBuilder: (context, error, stackTrace) =>
              _buildFallback(clip, error: true),
        );
      } else {
        return _buildVideoPreviewCard(clip);
      }
    }

    return _buildFallback(clip);
  }

  Widget _buildVideoPreviewCard(BRollClip clip) {
    return Container(
      color: AppTheme.background.withValues(alpha: 0.87),
      child: Center(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Icon(Icons.movie_outlined, size: 28, color: AppTheme.accentCyan),
            const SizedBox(height: 4),
            Padding(
              padding: const EdgeInsets.symmetric(horizontal: 8.0),
              child: Text(
                clip.name,
                style: TextStyle(
                  fontSize: 10,
                  color: AppTheme.primaryText,
                  fontWeight: FontWeight.w600,
                ),
                textAlign: TextAlign.center,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
              ),
            ),
            Text(
              '${(clip.endTime - clip.startTime).toStringAsFixed(1)}s B-Roll',
              style: TextStyle(fontSize: 8, color: AppTheme.mutedText),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildFallback(BRollClip clip, {bool error = false}) {
    return Container(
      color: AppTheme.background.withValues(alpha: 0.87),
      child: Center(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Icon(
              error ? Icons.broken_image_outlined : Icons.image_outlined,
              size: 24,
              color: error ? AppTheme.accentRed : AppTheme.mutedText,
            ),
            const SizedBox(height: 4),
            Text(
              clip.name,
              style: TextStyle(fontSize: 9, color: AppTheme.secondaryText),
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
            ),
          ],
        ),
      ),
    );
  }
}
