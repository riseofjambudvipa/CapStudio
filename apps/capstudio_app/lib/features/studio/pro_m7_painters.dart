// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Pro M7 Inspector Custom Painters
// Module:      apps/capstudio_app/lib/features/studio/pro_m7_painters.dart
// Purpose:     Keyframe Bézier/Analytical Spring curve painter and 9:16 Smart
//              Auto-Reframe crop viewport painter for ProM7Inspector.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; strictly <120 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';

/// Immutable curve preset specification for [KeyframeCurvePainter].
class ProM7CurvePreset {
  const ProM7CurvePreset(
    this.id,
    this.label,
    this.isSpring, {
    this.y1 = 0.1,
    this.y2 = 1.0,
    this.k = 180,
    this.c = 14,
  });

  final String id;
  final String label;
  final bool isSpring;
  final double y1;
  final double y2;
  final double k;
  final double c;
}

/// Paints a cubic Bézier or damped analytical spring curve over a 4×4 grid.
class KeyframeCurvePainter extends CustomPainter {
  const KeyframeCurvePainter({required this.preset, required this.tension});

  final ProM7CurvePreset preset;
  final double tension;

  double _sampleY(double t) {
    if (preset.isSpring) {
      final double k = preset.k * (0.5 + tension);
      final double w0 = math.sqrt(k);
      final double zeta = preset.c / (2.0 * w0);
      if (zeta < 1.0) {
        final double wd = w0 * math.sqrt(1.0 - zeta * zeta);
        return 1.0 -
            math.exp(-zeta * w0 * t) *
                (math.cos(wd * t) + (zeta * w0 / wd) * math.sin(wd * t));
      }
      return 1.0 - math.exp(-w0 * t) * (1.0 + w0 * t);
    }
    final double u = 1.0 - t;
    final double y1 = (preset.y1 * (0.6 + 0.4 * tension)).clamp(0.0, 1.35);
    final double y2 = (preset.y2 * (0.6 + 0.4 * tension)).clamp(0.0, 1.35);
    return 3 * u * u * t * y1 + 3 * u * t * t * y2 + t * t * t;
  }

  @override
  void paint(Canvas canvas, Size size) {
    if (size.isEmpty) return;
    final Paint grid = Paint()
      ..color = Colors.white.withValues(alpha: 0.08)
      ..strokeWidth = 0.8;
    for (int i = 1; i <= 3; i++) {
      canvas.drawLine(Offset(size.width * i / 4, 0), Offset(size.width * i / 4, size.height), grid);
      canvas.drawLine(Offset(0, size.height * i / 4), Offset(size.width, size.height * i / 4), grid);
    }
    final Path path = Path();
    for (int i = 0; i <= 48; i++) {
      final double t = i / 48;
      final double yNorm = _sampleY(t).clamp(-0.15, 1.25);
      final double px = t * size.width;
      final double py = size.height - ((yNorm + 0.15) / 1.4) * size.height;
      i == 0 ? path.moveTo(px, py) : path.lineTo(px, py);
    }
    canvas.drawPath(
      path,
      Paint()
        ..color = StudioTokens.accentCyan
        ..style = PaintingStyle.stroke
        ..strokeWidth = 2.2,
    );
    final Paint dot = Paint()..color = StudioTokens.accentIndigo;
    canvas.drawCircle(Offset(0, size.height - (0.15 / 1.4) * size.height), 3.5, dot);
    canvas.drawCircle(Offset(size.width, size.height - (1.15 / 1.4) * size.height), 3.5, dot);
  }

  @override
  bool shouldRepaint(covariant KeyframeCurvePainter old) =>
      old.preset.id != preset.id || old.tension != tension;
}

/// Paints the 9:16 Smart Auto-Reframe tracking crop rectangle inside a 16:9 frame.
class ReframeCropPainter extends CustomPainter {
  const ReframeCropPainter({
    required this.enabled,
    required this.cropCenterX,
    required this.snapActive,
  });

  final bool enabled;
  final bool snapActive;
  final double cropCenterX;

  @override
  void paint(Canvas canvas, Size size) {
    if (size.isEmpty) return;
    final Rect src = Rect.fromLTWH(2, 2, size.width - 4, size.height - 4);
    canvas.drawRRect(
      RRect.fromRectAndRadius(src, const Radius.circular(8)),
      Paint()..color = Colors.white.withValues(alpha: 0.05),
    );
    final double cropW = (src.height * 9 / 16).clamp(18.0, src.width);
    final double cx = (src.left + src.width * cropCenterX).clamp(
      src.left + cropW / 2,
      src.right - cropW / 2,
    );
    final Rect crop = Rect.fromCenter(
      center: Offset(cx, src.center.dy),
      width: cropW,
      height: src.height - 4,
    );
    final Color c = enabled ? StudioTokens.accentCyan : StudioTokens.textMuted;
    canvas.drawRRect(
      RRect.fromRectAndRadius(crop, const Radius.circular(6)),
      Paint()..color = c.withValues(alpha: enabled ? 0.16 : 0.06),
    );
    canvas.drawRRect(
      RRect.fromRectAndRadius(crop, const Radius.circular(6)),
      Paint()
        ..color = c
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.6,
    );
    if (enabled) {
      canvas.drawCircle(
        crop.center,
        snapActive ? 4.0 : 2.5,
        Paint()..color = snapActive ? StudioTokens.accentMint : StudioTokens.accentAmber,
      );
    }
  }

  @override
  bool shouldRepaint(covariant ReframeCropPainter old) =>
      old.enabled != enabled ||
      old.cropCenterX != cropCenterX ||
      old.snapActive != snapActive;
}
