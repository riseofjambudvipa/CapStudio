// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'dart:math' as math;
import 'package:flutter/material.dart';
import '../../../../core/database/schemas/word.dart';
import '../../../../core/database/schemas/project.dart';
import '../../../../core/video/background_music_models.dart';
import '../../../../core/video/b_roll_models.dart';
import '../../../../core/video/chapter_models.dart';
import '../../../../app/theme.dart';

/// Professional Timeline Waveform & Word Track Painter (1:1 Studio Architecture).
///
/// Layout:
/// - Top: Time Ruler (00:00, 00:01...) clamped strictly to video duration
/// - Middle: Audio Waveform track with active trim bounds, B-roll chips, clean cut lines
/// - Bottom: Word Track with interactive word capsules, text, and active grab handles
/// - Clean studio styling: Excluded segments are cleanly dimmed (NO RED HAZARD MARKS)
class TimelineWaveformPainter extends CustomPainter {
  static const double rulerHeight = 22.0;
  static const double handleWidth = 10.0;
  static const double handleCornerRadius = 4.0;
  static const double stripeInterval = 16.0;
  static const double stripeWidth = 1.2;
  static const double splitLineDashLength = 4.0;
  static const double splitLineDashGap = 4.0;

  static const double wordBoxBorderRadius = 4.0;
  static const double activeWordGrabWidthThreshold = 40.0;
  static const double grabHandleThickness = 2.0;
  static const double grabHandleLength = 10.0;
  static const double grabHandleOffset = 3.5;

  final TextPainter _rulerTextPainter = TextPainter(
    textDirection: TextDirection.ltr,
  );
  final TextPainter _badgeTextPainter = TextPainter(
    textDirection: TextDirection.ltr,
  );
  final TextPainter _wordTextPainter = TextPainter(
    textDirection: TextDirection.ltr,
    maxLines: 1,
    ellipsis: '…',
  );

  final double currentTime;
  final double duration;
  final double pixelsPerSecond;
  final double scrollOffset;
  final List<double> waveformAmplitudes;
  final double trimStart;
  final double trimEnd;
  final List<VideoSegmentSchema>? segments;
  final BackgroundMusicConfig? backgroundMusic;
  final List<BRollClip>? bRollClips;
  final List<WordSchema>? words;
  final List<VideoChapter>? chapters;
  final AppThemeData theme;
  final bool isAudioMuted;
  final bool isCaptionsVisible;

  TimelineWaveformPainter({
    required this.duration,
    required this.pixelsPerSecond,
    required this.scrollOffset,
    required this.waveformAmplitudes,
    required this.trimStart,
    required this.trimEnd,
    required this.theme,
    this.currentTime = 0.0,
    this.segments,
    this.backgroundMusic,
    this.bRollClips,
    this.words,
    this.chapters,
    this.isAudioMuted = false,
    this.isCaptionsVisible = true,
  });

  @override
  void paint(Canvas canvas, Size size) {
    if (pixelsPerSecond <= 0 || duration <= 0) return;
    canvas.save();
    canvas.clipRect(Offset.zero & size);

    // 1. Overall Background
    final bgPaint = Paint()..color = theme.background;
    canvas.drawRect(Rect.fromLTWH(0, 0, size.width, size.height), bgPaint);

    final fullStartX = (0.0 * pixelsPerSecond) - scrollOffset;
    final fullEndX = (duration * pixelsPerSecond) - scrollOffset;
    final fullWidth = fullEndX - fullStartX;

    final trimStartX = (trimStart * pixelsPerSecond) - scrollOffset;
    final trimEndX = (trimEnd * pixelsPerSecond) - scrollOffset;

    // Track Geometry
    // Top Ruler: 0.0 -> rulerHeight (22.0)
    final rulerTop = 0.0;
    // Waveform Track: rulerHeight -> size.height - 30.0
    final waveformTop = rulerHeight + 2.0;
    final wordTrackTop = math.max(waveformTop + 24.0, size.height - 28.0);
    final waveformBottom = wordTrackTop - 4.0;
    final waveformHeight = waveformBottom - waveformTop;
    final wordTrackBottom = size.height - 4.0;
    final wordTrackHeight = wordTrackBottom - wordTrackTop;

    // 2. Waveform Container (Rounded Track)
    final containerLeft = fullStartX;
    final containerRight = fullEndX;
    final containerRect = Rect.fromLTRB(containerLeft, waveformTop, containerRight, waveformBottom);
    final containerRRect = RRect.fromRectAndRadius(
      containerRect,
      const Radius.circular(8.0),
    );

    // Track background
    final trackBgPaint = Paint()..color = theme.cardBgElevated;
    canvas.drawRRect(containerRRect, trackBgPaint);

    if (fullWidth > 0) {
      canvas.save();
      canvas.clipRRect(containerRRect);

      // B-Roll indicator chips at the top of the waveform track
      final clips = bRollClips;
      if (clips != null && clips.isNotEmpty) {
        for (final clip in clips) {
          final startX = (clip.startTime * pixelsPerSecond) - scrollOffset;
          final endX = (clip.endTime * pixelsPerSecond) - scrollOffset;
          if (endX < fullStartX || startX > fullEndX) continue;

          final bLeft = math.max(fullStartX, startX);
          final bRight = math.min(fullEndX, endX);
          final bWidth = bRight - bLeft;
          if (bWidth <= 0) continue;

          final bRect = Rect.fromLTWH(bLeft, waveformTop + 1, bWidth, 8);
          final bPaint = Paint()
            ..color = (clip.isPictureInPicture ? theme.accentOrange : theme.accentCyan)
                .withValues(alpha: 0.55);
          canvas.drawRRect(RRect.fromRectAndRadius(bRect, const Radius.circular(2)), bPaint);
        }
      }

      // 3. Audio Waveform Bars
      if (waveformAmplitudes.isNotEmpty) {
        final waveLength = waveformAmplitudes.length;
        final samplesPerSecond = waveLength / duration;
        final waveformCenterY = waveformTop + waveformHeight / 2;
        final waveformMaxH = waveformHeight * 0.72;

        final startVisibleTime = (scrollOffset / pixelsPerSecond).clamp(0.0, duration);
        final endVisibleTime = ((scrollOffset + size.width) / pixelsPerSecond).clamp(0.0, duration);

        final startSample = (startVisibleTime * samplesPerSecond).floor().clamp(0, math.max(0, waveLength - 1)).toInt();
        final endSample = (endVisibleTime * samplesPerSecond).ceil().clamp(0, math.max(0, waveLength - 1)).toInt();

        final activePath = Path();
        final inactivePath = Path();

        for (int i = startSample; i <= endSample; i++) {
          final time = i / samplesPerSecond;
          final x = (time * pixelsPerSecond) - scrollOffset;
          final amplitude = waveformAmplitudes[i];
          final barH = math.max(2.0, amplitude * waveformMaxH);

          final top = waveformCenterY - barH / 2;
          final bottom = waveformCenterY + barH / 2;

          if (time < trimStart || time > trimEnd) {
            inactivePath.moveTo(x, top);
            inactivePath.lineTo(x, bottom);
          } else {
            activePath.moveTo(x, top);
            activePath.lineTo(x, bottom);
          }
        }

        // Untrimmed waveform
        canvas.drawPath(
          inactivePath,
          Paint()
            ..color = theme.mutedText.withValues(alpha: 0.25)
            ..strokeCap = StrokeCap.round
            ..strokeWidth = 2.0
            ..style = PaintingStyle.stroke,
        );

        // Active trimmed waveform
        canvas.drawPath(
          activePath,
          Paint()
            ..color = isAudioMuted
                ? theme.mutedText.withValues(alpha: 0.3)
                : theme.accentPrimary.withValues(alpha: 0.75)
            ..strokeCap = StrokeCap.round
            ..strokeWidth = 2.0
            ..style = PaintingStyle.stroke,
        );
      }

      // 4. Untrimmed Shading
      final untrimmedShadePaint = Paint()
        ..color = theme.surfaceDim.withValues(alpha: 0.65);

      if (trimStartX > fullStartX) {
        canvas.drawRect(
          Rect.fromLTRB(fullStartX, waveformTop, trimStartX, waveformBottom),
          untrimmedShadePaint,
        );
      }
      if (trimEndX < fullEndX) {
        canvas.drawRect(
          Rect.fromLTRB(trimEndX, waveformTop, fullEndX, waveformBottom),
          untrimmedShadePaint,
        );
      }

      // 5. Excluded Segments & Cut Split Lines (Clean Studio Look: NO RED HAZARDS)
      final segs = segments;
      if (segs != null && segs.isNotEmpty) {
        final deletedShadePaint = Paint()
          ..color = theme.surfaceDim.withValues(alpha: 0.7);
        final splitLinePaint = Paint()
          ..color = theme.primaryText.withValues(alpha: 0.8)
          ..strokeWidth = 1.5;

        for (int i = 0; i < segs.length; i++) {
          final seg = segs[i];
          final start = seg.start ?? 0.0;
          final end = seg.end ?? 0.0;
          final isDel = seg.isDeleted ?? false;

          final segStartX = (start * pixelsPerSecond) - scrollOffset;
          final segEndX = (end * pixelsPerSecond) - scrollOffset;

          if (isDel) {
            final visibleLeft = math.max(fullStartX, segStartX);
            final visibleRight = math.min(fullEndX, segEndX);
            if (visibleRight > visibleLeft) {
              canvas.drawRect(
                Rect.fromLTRB(visibleLeft, waveformTop, visibleRight, waveformBottom),
                deletedShadePaint,
              );
              // Clean subtle dimmed hatching (muted gray, never red)
              final hatchPaint = Paint()
                ..color = theme.primaryText.withValues(alpha: 0.08)
                ..strokeWidth = 1.0;
              for (double sX = visibleLeft - (visibleLeft % stripeInterval);
                  sX < visibleRight + stripeInterval;
                  sX += stripeInterval) {
                canvas.drawLine(
                  Offset(sX, waveformTop),
                  Offset(sX + stripeInterval, waveformBottom),
                  hatchPaint,
                );
              }
            }
          }

          // Split cut divider line (clean vertical split with top/bottom ticks)
          if (i > 0 && segStartX >= fullStartX && segStartX <= fullEndX) {
            double y = waveformTop;
            while (y < waveformBottom) {
              canvas.drawLine(
                Offset(segStartX, y),
                Offset(segStartX, math.min(waveformBottom, y + splitLineDashLength)),
                splitLinePaint,
              );
              y += splitLineDashLength + splitLineDashGap;
            }
          }
        }
      }

      canvas.restore(); // Restore after waveform container clipping

      // Outer Waveform Container Border
      final borderPaint = Paint()
        ..color = theme.accentPrimary.withValues(alpha: 0.4)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.5;
      canvas.drawRRect(containerRRect, borderPaint);

      // Active Region Border Highlight
      final activeBorderPaint = Paint()
        ..color = theme.accentPrimary
        ..style = PaintingStyle.stroke
        ..strokeWidth = 2.0;
      final activeRRect = RRect.fromRectAndRadius(
        Rect.fromLTRB(
          math.max(fullStartX, trimStartX),
          waveformTop,
          math.min(fullEndX, trimEndX),
          waveformBottom,
        ),
        const Radius.circular(8.0),
      );
      canvas.drawRRect(activeRRect, activeBorderPaint);

      // 6. Trim Handles
      final centerY = waveformTop + waveformHeight / 2;

      // Start Handle (Left Pill)
      if (trimStartX >= fullStartX - 5 && trimStartX <= fullEndX + 5) {
        final startHandleRect = Rect.fromCenter(
          center: Offset(trimStartX, centerY),
          width: handleWidth,
          height: waveformHeight + 4.0,
        );
        final handlePaint = Paint()..color = theme.accentPrimary;
        canvas.drawRRect(
          RRect.fromRectAndRadius(startHandleRect, const Radius.circular(handleCornerRadius)),
          handlePaint,
        );

        final ridgePaint = Paint()
          ..color = Colors.white
          ..strokeWidth = 1.2;
        canvas.drawLine(Offset(trimStartX - 2, centerY - 5), Offset(trimStartX + 2, centerY - 5), ridgePaint);
        canvas.drawLine(Offset(trimStartX - 2, centerY), Offset(trimStartX + 2, centerY), ridgePaint);
        canvas.drawLine(Offset(trimStartX - 2, centerY + 5), Offset(trimStartX + 2, centerY + 5), ridgePaint);
      }

      // End Handle (Right Pill with Timecode Badge)
      if (trimEndX >= fullStartX - 5 && trimEndX <= fullEndX + 5) {
        final endHandleRect = Rect.fromCenter(
          center: Offset(trimEndX, centerY),
          width: handleWidth,
          height: waveformHeight + 4.0,
        );
        final handlePaint = Paint()..color = theme.accentPrimary;
        canvas.drawRRect(
          RRect.fromRectAndRadius(endHandleRect, const Radius.circular(handleCornerRadius)),
          handlePaint,
        );

        final ridgePaint = Paint()
          ..color = Colors.white
          ..strokeWidth = 1.2;
        canvas.drawLine(Offset(trimEndX - 2, centerY - 5), Offset(trimEndX + 2, centerY - 5), ridgePaint);
        canvas.drawLine(Offset(trimEndX - 2, centerY), Offset(trimEndX + 2, centerY), ridgePaint);
        canvas.drawLine(Offset(trimEndX - 2, centerY + 5), Offset(trimEndX + 2, centerY + 5), ridgePaint);

        // Timecode badge pill (e.g. 00:18:08)
        final badgeText = _formatTimecode(trimEnd);
        _badgeTextPainter.text = TextSpan(
          text: badgeText,
          style: const TextStyle(
            fontSize: 9.5,
            fontWeight: FontWeight.bold,
            color: Colors.white,
            letterSpacing: 0.4,
          ),
        );
        _badgeTextPainter.layout();

        final badgeW = _badgeTextPainter.width + 10.0;
        final badgeH = _badgeTextPainter.height + 4.0;
        final maxBadgeX = math.max(4.0, size.width - badgeW - 4.0);
        final badgeX = (trimEndX - badgeW / 2).clamp(4.0, maxBadgeX);
        final badgeY = waveformBottom + 2.0;

        final badgeRect = Rect.fromLTWH(badgeX, badgeY, badgeW, badgeH);
        final badgeBg = Paint()..color = theme.accentPrimary;
        canvas.drawRRect(
          RRect.fromRectAndRadius(badgeRect, const Radius.circular(4.0)),
          badgeBg,
        );
        _badgeTextPainter.paint(canvas, Offset(badgeX + 5.0, badgeY + 2.0));
      }
    }

    // 7. Word Track (Rounded Word Capsules with Text and Boundary Dragging)
    _drawWordTrack(
      canvas,
      size,
      wordTrackTop,
      wordTrackHeight,
      fullStartX,
      fullEndX,
    );

    // 8. Time Ruler (00:00, 00:01...) clamped strictly to video duration
    _drawTimeRuler(canvas, size, rulerTop, fullStartX, fullEndX);

    canvas.restore();
  }

  /// Draws interactive subtitle word capsules along the bottom track
  void _drawWordTrack(
    Canvas canvas,
    Size size,
    double trackTop,
    double trackHeight,
    double fullStartX,
    double fullEndX,
  ) {
    if (words == null || words!.isEmpty) return;

    // Track background container
    final wordTrackBg = Paint()
      ..color = theme.cardBg.withValues(alpha: isCaptionsVisible ? 0.35 : 0.15);
    final trackRect = Rect.fromLTWH(0, trackTop, size.width, trackHeight);
    canvas.drawRRect(
      RRect.fromRectAndRadius(trackRect, const Radius.circular(6.0)),
      wordTrackBg,
    );

    final startVisibleTime = (scrollOffset / pixelsPerSecond).clamp(0.0, duration);
    final endVisibleTime = ((scrollOffset + size.width) / pixelsPerSecond).clamp(0.0, duration);

    for (final word in words!) {
      final start = word.start ?? 0.0;
      final end = word.end ?? 0.0;

      if (end < startVisibleTime || start > endVisibleTime) continue;

      final x = (start * pixelsPerSecond) - scrollOffset;
      final wWidth = (end - start) * pixelsPerSecond;
      if (wWidth <= 1.0) continue;

      final rect = Rect.fromLTWH(x, trackTop + 1.0, math.max(4.0, wWidth - 2.0), trackHeight - 2.0);

      final isWordActive = currentTime >= start && currentTime <= end;
      final isHidden = word.hidden == true;

      // Check if word falls inside an excluded video segment
      bool isInsideDeletedSegment = false;
      if (segments != null && segments!.isNotEmpty) {
        for (final seg in segments!) {
          if (seg.isDeleted == true) {
            final segStart = seg.start ?? 0.0;
            final segEnd = seg.end ?? 0.0;
            if (start < segEnd && end > segStart) {
              isInsideDeletedSegment = true;
              break;
            }
          }
        }
      }

      Color blockColor = theme.cardBgElevated;
      Color textColor = theme.secondaryText;

      if (isInsideDeletedSegment) {
        // Clean subtle dimmed styling (NO RED HAZARD)
        blockColor = theme.background.withValues(alpha: 0.4);
        textColor = theme.mutedText.withValues(alpha: 0.3);
      } else if (isWordActive) {
        blockColor = theme.accentPrimary.withValues(alpha: 0.18);
        textColor = theme.accentPrimary;
      } else if (word.className != null) {
        if (word.className == 'mainColor') blockColor = theme.accentPrimary.withValues(alpha: 0.1);
        if (word.className == 'secondColor') blockColor = theme.accentSecondary.withValues(alpha: 0.1);
        if (word.className == 'thirdColor') blockColor = theme.accentQuaternary.withValues(alpha: 0.1);
      }

      if (isHidden || !isCaptionsVisible) {
        blockColor = blockColor.withValues(alpha: 0.05);
        textColor = textColor.withValues(alpha: 0.2);
      }

      final boxPaint = Paint()..color = blockColor;
      final borderPaint = Paint()
        ..color = isInsideDeletedSegment
            ? theme.dividerColor.withValues(alpha: 0.3)
            : (isWordActive
                ? theme.accentSecondary
                : theme.mutedText.withValues(alpha: 0.25))
        ..style = PaintingStyle.stroke
        ..strokeWidth = isWordActive ? 1.5 : 1.0;

      canvas.drawRRect(
        RRect.fromRectAndRadius(rect, const Radius.circular(wordBoxBorderRadius)),
        boxPaint,
      );
      canvas.drawRRect(
        RRect.fromRectAndRadius(rect, const Radius.circular(wordBoxBorderRadius)),
        borderPaint,
      );

      // Active word drag handles (left and right edge grips)
      if (isWordActive && !isInsideDeletedSegment && rect.width > activeWordGrabWidthThreshold) {
        final grabPaint = Paint()
          ..color = theme.accentSecondary
          ..strokeCap = StrokeCap.round
          ..strokeWidth = grabHandleThickness;
        final midY = rect.top + rect.height / 2;
        canvas.drawLine(
          Offset(rect.left + grabHandleOffset, midY - grabHandleLength / 2),
          Offset(rect.left + grabHandleOffset, midY + grabHandleLength / 2),
          grabPaint,
        );
        canvas.drawLine(
          Offset(rect.right - grabHandleOffset, midY - grabHandleLength / 2),
          Offset(rect.right - grabHandleOffset, midY + grabHandleLength / 2),
          grabPaint,
        );
      }

      // Word text
      if (rect.width >= 16.0) {
        final wordText = word.text ?? '';
        final fontSize = rect.width < 32.0 ? 8.5 : 10.0;
        _wordTextPainter.text = TextSpan(
          text: wordText,
          style: TextStyle(
            fontSize: fontSize,
            fontWeight: FontWeight.bold,
            color: textColor,
          ),
        );
        _wordTextPainter.layout(maxWidth: math.max(0.0, rect.width - 4.0));

        final textX = rect.left + (rect.width - _wordTextPainter.width) / 2;
        final textY = rect.top + (rect.height - _wordTextPainter.height) / 2;
        _wordTextPainter.paint(canvas, Offset(textX, textY));
      }
    }
  }

  /// Draws seconds time ruler, strictly clamped to video duration
  void _drawTimeRuler(
    Canvas canvas,
    Size size,
    double rulerTop,
    double fullStartX,
    double fullEndX,
  ) {
    final tickPaint = Paint()
      ..color = theme.mutedText.withValues(alpha: 0.35)
      ..strokeWidth = 1.0;

    final safePps = (pixelsPerSecond.isNaN || pixelsPerSecond.isInfinite || pixelsPerSecond <= 0.0)
        ? 50.0
        : pixelsPerSecond;
    final safeDuration = (duration.isNaN || duration.isInfinite || duration < 0.0) ? 0.0 : duration;
    final startVisibleTime = (scrollOffset / safePps).clamp(0.0, safeDuration);
    final endVisibleTime = ((scrollOffset + size.width) / safePps).clamp(0.0, safeDuration);

    final startSec = startVisibleTime.floor().clamp(0, math.max(0, safeDuration.floor())).toInt();
    // Strict clamp: never overshoot video duration!
    final endSec = math.min(endVisibleTime.ceil(), safeDuration.floor());

    final labelInterval = math.max(1, (70.0 / safePps).ceil());

    for (int sec = startSec; sec <= endSec; sec++) {
      if (sec == 0) continue;
      final x = (sec * pixelsPerSecond) - scrollOffset;
      if (x < fullStartX || x > fullEndX) continue;

      canvas.drawLine(Offset(x, rulerTop), Offset(x, rulerTop + 4.0), tickPaint);

      if (sec % labelInterval == 0) {
        final min = (sec ~/ 60).toString().padLeft(2, '0');
        final remainingSec = (sec % 60).toString().padLeft(2, '0');
        final label = '$min:$remainingSec';

        _rulerTextPainter.text = TextSpan(
          text: label,
          style: TextStyle(
            fontSize: 9.0,
            fontWeight: FontWeight.w600,
            color: theme.mutedText,
          ),
        );
        _rulerTextPainter.layout();
        _rulerTextPainter.paint(
          canvas,
          Offset(x - (_rulerTextPainter.width / 2), rulerTop + 6.0),
        );
      }
    }
  }

  String _formatTimecode(double seconds) {
    final totalMs = (seconds * 1000).round();
    final m = (totalMs ~/ 60000).toString().padLeft(2, '0');
    final s = ((totalMs % 60000) ~/ 1000).toString().padLeft(2, '0');
    final f = ((totalMs % 1000) ~/ 10).toString().padLeft(2, '0');
    return '$m:$s:$f';
  }

  @override
  bool shouldRepaint(covariant TimelineWaveformPainter oldDelegate) {
    return oldDelegate.currentTime != currentTime ||
        oldDelegate.scrollOffset != scrollOffset ||
        oldDelegate.pixelsPerSecond != pixelsPerSecond ||
        oldDelegate.duration != duration ||
        oldDelegate.trimStart != trimStart ||
        oldDelegate.trimEnd != trimEnd ||
        oldDelegate.segments != segments ||
        oldDelegate.backgroundMusic != backgroundMusic ||
        oldDelegate.words != words ||
        oldDelegate.chapters != chapters ||
        oldDelegate.waveformAmplitudes != waveformAmplitudes ||
        oldDelegate.isAudioMuted != isAudioMuted ||
        oldDelegate.isCaptionsVisible != isCaptionsVisible ||
        oldDelegate.theme != theme;
  }
}

/// Professional Clean Playhead Painter (Vertical scrubber needle passing through tracks).
class TimelinePlayheadPainter extends CustomPainter {
  final double currentTime;
  final double duration;
  final double pixelsPerSecond;
  final double scrollOffset;
  final AppThemeData theme;

  TimelinePlayheadPainter({
    required this.currentTime,
    required this.duration,
    required this.pixelsPerSecond,
    required this.scrollOffset,
    required this.theme,
    List<WordSchema>? words,
    String? hoveredWordId,
    bool wordsAreOrdered = true,
    List<VideoSegmentSchema>? segments,
    bool isCaptionsVisible = true,
  });

  @override
  void paint(Canvas canvas, Size size) {
    if (pixelsPerSecond <= 0 || duration <= 0) return;
    canvas.save();
    canvas.clipRect(Offset.zero & size);

    final playheadX = (currentTime * pixelsPerSecond) - scrollOffset;

    if (playheadX >= -10 && playheadX <= size.width + 10) {
      // Playhead vertical line
      final playheadPaint = Paint()
        ..color = theme.accentPrimary
        ..strokeWidth = 2.0;

      canvas.drawLine(
        Offset(playheadX, 2.0),
        Offset(playheadX, size.height),
        playheadPaint,
      );

      // Playhead head cap
      final headPaint = Paint()..color = theme.accentPrimary;
      final path = Path()
        ..moveTo(playheadX - 5, 0.0)
        ..lineTo(playheadX + 5, 0.0)
        ..lineTo(playheadX + 5, 7.0)
        ..lineTo(playheadX, 12.0)
        ..lineTo(playheadX - 5, 7.0)
        ..close();
      canvas.drawPath(path, headPaint);
    }

    canvas.restore();
  }

  @override
  bool shouldRepaint(covariant TimelinePlayheadPainter oldDelegate) {
    return oldDelegate.currentTime != currentTime ||
        oldDelegate.scrollOffset != scrollOffset ||
        oldDelegate.pixelsPerSecond != pixelsPerSecond ||
        oldDelegate.theme != theme;
  }
}
