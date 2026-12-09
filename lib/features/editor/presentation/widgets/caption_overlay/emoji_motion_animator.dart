// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'dart:math' as math;
import 'package:flutter/material.dart';

/// Applies frame-accurate 2D kinematic motion to attached caption emojis.
/// Matches 15 viral motion styles:
/// - bounce_in, bounce_wiggle, pop_in, fade_in, scale_up, rotate,
/// - slide_up, slide_down, slide_left, slide_right, peek_up_down,
/// - diagonal_top_left, diagonal_top_right, diagonal_bottom_left, auto
class EmojiMotionAnimator extends StatelessWidget {
  final Widget child;
  final String motion;
  final double timeInWord;
  final double scale;
  final double baseScale;

  const EmojiMotionAnimator({
    super.key,
    required this.child,
    required this.motion,
    required this.timeInWord,
    required this.scale,
    this.baseScale = 1.0,
  });

  @override
  Widget build(BuildContext context) {
    if (timeInWord < 0.0) return const SizedBox.shrink();

    final m = motion.toLowerCase().replaceAll(' ', '_').replaceAll('&', '');

    switch (m) {
      case 'bounce_in': {
        final t = (timeInWord / 0.45).clamp(0.0, 1.0);
        final val = Curves.elasticOut.transform(t);
        return Transform.scale(scale: baseScale * val, child: child);
      }
      case 'bounce_wiggle': {
        final t = (timeInWord / 0.45).clamp(0.0, 1.0);
        final bounce = Curves.elasticOut.transform(t);
        final wiggle = math.sin(timeInWord * 15.0) * 0.14 * (1.0 - (timeInWord / 1.0).clamp(0.0, 1.0));
        return Transform.rotate(
          angle: wiggle,
          child: Transform.scale(scale: baseScale * bounce, child: child),
        );
      }
      case 'pop_in': {
        final t = (timeInWord / 0.35).clamp(0.0, 1.0);
        final pop = Curves.easeOutBack.transform(t);
        return Transform.scale(scale: baseScale * pop, child: child);
      }
      case 'fade_in': {
        final t = (timeInWord / 0.3).clamp(0.0, 1.0);
        return Opacity(opacity: t, child: Transform.scale(scale: baseScale, child: child));
      }
      case 'scale_up': {
        final t = (timeInWord / 0.4).clamp(0.0, 1.0);
        final s = 0.5 + 0.5 * Curves.easeOutCubic.transform(t);
        return Transform.scale(scale: baseScale * s, child: child);
      }
      case 'rotate': {
        final t = (timeInWord / 0.45).clamp(0.0, 1.0);
        final rot = (1.0 - Curves.easeOutCubic.transform(t)) * (math.pi * 1.5);
        final pop = Curves.easeOutBack.transform(t);
        return Transform.rotate(
          angle: rot,
          child: Transform.scale(scale: baseScale * pop, child: child),
        );
      }
      case 'slide_up': {
        final t = (timeInWord / 0.35).clamp(0.0, 1.0);
        final dy = (1.0 - Curves.easeOutCubic.transform(t)) * 40.0 * scale;
        return Transform.translate(offset: Offset(0, dy), child: Transform.scale(scale: baseScale, child: child));
      }
      case 'slide_down': {
        final t = (timeInWord / 0.35).clamp(0.0, 1.0);
        final dy = -(1.0 - Curves.easeOutCubic.transform(t)) * 40.0 * scale;
        return Transform.translate(offset: Offset(0, dy), child: Transform.scale(scale: baseScale, child: child));
      }
      case 'slide_left': {
        final t = (timeInWord / 0.35).clamp(0.0, 1.0);
        final dx = (1.0 - Curves.easeOutCubic.transform(t)) * 45.0 * scale;
        return Transform.translate(offset: Offset(dx, 0), child: Transform.scale(scale: baseScale, child: child));
      }
      case 'slide_right': {
        final t = (timeInWord / 0.35).clamp(0.0, 1.0);
        final dx = -(1.0 - Curves.easeOutCubic.transform(t)) * 45.0 * scale;
        return Transform.translate(offset: Offset(dx, 0), child: Transform.scale(scale: baseScale, child: child));
      }
      case 'peek_up_down':
      case 'peek_up__down': {
        final t = (timeInWord / 0.6).clamp(0.0, 1.0);
        final dy = -math.sin(t * math.pi) * 22.0 * scale;
        return Transform.translate(offset: Offset(0, dy), child: Transform.scale(scale: baseScale, child: child));
      }
      case 'diagonal_top_left': {
        final t = (timeInWord / 0.4).clamp(0.0, 1.0);
        final d = (1.0 - Curves.easeOutCubic.transform(t)) * 35.0 * scale;
        return Transform.translate(offset: Offset(-d, -d), child: Transform.scale(scale: baseScale, child: child));
      }
      case 'diagonal_top_right': {
        final t = (timeInWord / 0.4).clamp(0.0, 1.0);
        final d = (1.0 - Curves.easeOutCubic.transform(t)) * 35.0 * scale;
        return Transform.translate(offset: Offset(d, -d), child: Transform.scale(scale: baseScale, child: child));
      }
      case 'diagonal_bottom_left': {
        final t = (timeInWord / 0.4).clamp(0.0, 1.0);
        final d = (1.0 - Curves.easeOutCubic.transform(t)) * 35.0 * scale;
        return Transform.translate(offset: Offset(-d, d), child: Transform.scale(scale: baseScale, child: child));
      }
      case 'auto':
      default: {
        final t = (timeInWord / 0.35).clamp(0.0, 1.0);
        final pop = Curves.easeOutBack.transform(t);
        return Transform.scale(scale: baseScale * pop, child: child);
      }
    }
  }
}
