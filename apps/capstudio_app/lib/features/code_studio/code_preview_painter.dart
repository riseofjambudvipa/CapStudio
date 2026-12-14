// SPDX-License-Identifier: Apache-2.0

import 'package:material_ui/material_ui.dart';

/// High-FPS `CustomPainter` rendering a live scrub preview of the Code-to-Video scene.
class CodeStudioPreviewPainter extends CustomPainter {
  /// Creates a preview painter for [progress] (`0.0..=1.0`) and [springValue].
  const CodeStudioPreviewPainter({
    required this.progress,
    required this.springValue,
    required this.lineCount,
    required this.accentColor,
    required this.surfaceColor,
  });

  /// Normalized timeline scrub position (`0.0..=1.0`).
  final double progress;

  /// Damped spring curve value (`0.0..=1.0`).
  final double springValue;

  /// Number of lines in the active scene script.
  final int lineCount;

  /// Theme accent color.
  final Color accentColor;

  /// Canvas backdrop color.
  final Color surfaceColor;

  @override
  void paint(Canvas canvas, Size size) {
    final Rect bounds = Offset.zero & size;
    final Paint bgPaint = Paint()..color = surfaceColor;
    canvas.drawRRect(
      RRect.fromRectAndRadius(bounds, const Radius.circular(8)),
      bgPaint,
    );

    if (size.width < 32 || size.height < 32) {
      return;
    }

    // Draw 3 animated bar-chart columns scaled by springValue.
    const List<double> targets = <double>[0.42, 0.68, 0.92];
    final double barAreaWidth = size.width * 0.70;
    final double startX = size.width * 0.15;
    final double barSlot = barAreaWidth / targets.length;
    final double barWidth = (barSlot * 0.56).clamp(4.0, 48.0);
    final double baselineY = size.height * 0.78;
    final double maxBarHeight = size.height * 0.52;

    for (int i = 0; i < targets.length; i++) {
      final double h = maxBarHeight * targets[i] * (0.2 + 0.8 * springValue);
      final double x = startX + i * barSlot + (barSlot - barWidth) * 0.5;
      final Rect barRect = Rect.fromLTWH(x, baselineY - h, barWidth, h);
      final Paint barPaint = Paint()
        ..color = accentColor.withValues(alpha: 0.45 + 0.18 * i);
      canvas.drawRRect(
        RRect.fromRectAndRadius(barRect, const Radius.circular(4)),
        barPaint,
      );
    }

    // Draw bottom scrub playhead rail inside the preview viewport.
    final double railY = size.height * 0.90;
    final Paint railPaint = Paint()
      ..color = Colors.white24
      ..strokeWidth = 2.0;
    canvas.drawLine(
      Offset(size.width * 0.08, railY),
      Offset(size.width * 0.92, railY),
      railPaint,
    );

    final double playheadX =
        size.width * 0.08 + (size.width * 0.84) * progress.clamp(0.0, 1.0);
    final Paint activePaint = Paint()
      ..color = accentColor
      ..strokeWidth = 3.0;
    canvas.drawLine(
      Offset(size.width * 0.08, railY),
      Offset(playheadX, railY),
      activePaint,
    );
    canvas.drawCircle(Offset(playheadX, railY), 4.0, activePaint);
  }

  @override
  bool shouldRepaint(covariant CodeStudioPreviewPainter oldDelegate) {
    return oldDelegate.progress != progress ||
        oldDelegate.springValue != springValue ||
        oldDelegate.lineCount != lineCount ||
        oldDelegate.accentColor != accentColor ||
        oldDelegate.surfaceColor != surfaceColor;
  }
}
