// SPDX-License-Identifier: Apache-2.0

import 'package:flutter/foundation.dart';
import 'package:material_ui/material_ui.dart';

/// 120fps-friendly playhead painter that listens directly to [playheadListenable]
/// inside a `RepaintBoundary`, avoiding widget tree rebuilds while scrubbing.
class TimelinePlayheadPainter extends CustomPainter {
  /// Creates a playhead painter driven by [playheadListenable] (`0.0..=1.0`).
  TimelinePlayheadPainter({
    required this.playheadListenable,
    required this.color,
  }) : super(repaint: playheadListenable);

  /// Normalized playhead position (`0.0..=1.0`).
  final ValueListenable<double> playheadListenable;

  /// Playhead needle and scrub cap color.
  final Color color;

  @override
  void paint(Canvas canvas, Size size) {
    if (size.width <= 0 || size.height <= 0) {
      return;
    }
    final double x =
        (size.width * playheadListenable.value.clamp(0.0, 1.0)).clamp(1.0, size.width - 1.0);

    final Paint linePaint = Paint()
      ..color = color
      ..strokeWidth = 2.0
      ..isAntiAlias = true;
    canvas.drawLine(Offset(x, 0), Offset(x, size.height), linePaint);

    // Draw top triangular playhead scrub cap.
    final Path cap = Path()
      ..moveTo(x - 6, 0)
      ..lineTo(x + 6, 0)
      ..lineTo(x, 9)
      ..close();
    canvas.drawPath(cap, Paint()..color = color);
  }

  @override
  bool shouldRepaint(covariant TimelinePlayheadPainter oldDelegate) {
    return oldDelegate.color != color ||
        oldDelegate.playheadListenable != playheadListenable;
  }
}
