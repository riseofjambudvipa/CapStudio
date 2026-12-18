// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';

/// Four broadcast video scope visualization modes.
enum VideoScopeMode {
  waveform('Wave'),
  parade('Parade'),
  vectorscope('Vector'),
  histogram('Histo');

  const VideoScopeMode(this.label);
  final String label;
}

/// Structured broadcast scope telemetry parsed from `capstudio_compute_video_scopes_json`.
class VideoScopesSnapshot {
  const VideoScopesSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.colorSpace,
    required this.lumaAvg,
    required this.lumaMin,
    required this.lumaMax,
    required this.paradeR,
    required this.paradeG,
    required this.paradeB,
    required this.histR,
    required this.histG,
    required this.histB,
    required this.histLuma,
    required this.vectorSize,
    required this.vectorDensity,
    required this.skinTonePct,
    required this.peakSaturation,
    required this.peakLumaIre,
    required this.avgLumaIre,
    required this.broadcastSafe,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final String colorSpace;
  final List<double> lumaAvg;
  final List<double> lumaMin;
  final List<double> lumaMax;
  final List<double> paradeR;
  final List<double> paradeG;
  final List<double> paradeB;
  final List<double> histR;
  final List<double> histG;
  final List<double> histB;
  final List<double> histLuma;
  final int vectorSize;
  final List<int> vectorDensity;
  final double skinTonePct;
  final double peakSaturation;
  final double peakLumaIre;
  final double avgLumaIre;
  final bool broadcastSafe;
  final String statusLine;
}

/// Broadcast scope painter supporting Waveform, RGB Parade, Vectorscope, and Histogram.
class VideoScopesPainter extends CustomPainter {
  const VideoScopesPainter({required this.mode, required this.snapshot});

  final VideoScopeMode mode;
  final VideoScopesSnapshot snapshot;

  @override
  void paint(Canvas canvas, Size size) {
    if (size.width <= 4 || size.height <= 4) return;
    final Paint gridPaint = Paint()
      ..color = Colors.white.withValues(alpha: 0.10)
      ..strokeWidth = 0.8;
    for (int i = 1; i <= 3; i++) {
      final double y = size.height * (i / 4.0);
      canvas.drawLine(Offset(0, y), Offset(size.width, y), gridPaint);
    }
    switch (mode) {
      case VideoScopeMode.waveform:
        _paintWaveform(canvas, size);
      case VideoScopeMode.parade:
        _paintParade(canvas, size);
      case VideoScopeMode.vectorscope:
        _paintVectorscope(canvas, size);
      case VideoScopeMode.histogram:
        _paintHistogram(canvas, size);
    }
  }

  void _paintWaveform(Canvas canvas, Size size) {
    final List<double> avg = snapshot.lumaAvg;
    if (avg.isEmpty) return;
    final double stepX = size.width / math.max(1, avg.length);
    final Paint barPaint = Paint()
      ..color = StudioTokens.accentCyan.withValues(alpha: 0.35)
      ..strokeWidth = math.max(1.2, stepX * 0.65);
    final Path avgPath = Path();
    for (int i = 0; i < avg.length; i++) {
      final double x = (i + 0.5) * stepX;
      final double lo = (i < snapshot.lumaMin.length ? snapshot.lumaMin[i] : avg[i]).clamp(0.0, 100.0);
      final double hi = (i < snapshot.lumaMax.length ? snapshot.lumaMax[i] : avg[i]).clamp(0.0, 100.0);
      canvas.drawLine(
        Offset(x, size.height * (1.0 - lo / 100.0)),
        Offset(x, size.height * (1.0 - hi / 100.0)),
        barPaint,
      );
      final double yAvg = size.height * (1.0 - avg[i].clamp(0.0, 100.0) / 100.0);
      if (i == 0) {
        avgPath.moveTo(x, yAvg);
      } else {
        avgPath.lineTo(x, yAvg);
      }
    }
    canvas.drawPath(
      avgPath,
      Paint()
        ..color = StudioTokens.accentMint
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.6,
    );
  }

  void _paintParade(Canvas canvas, Size size) {
    final List<List<double>> channels = <List<double>>[
      snapshot.paradeR,
      snapshot.paradeG,
      snapshot.paradeB,
    ];
    const List<Color> colors = <Color>[
      Color(0xFFEF4444),
      Color(0xFF22C55E),
      Color(0xFF3B82F6),
    ];
    final double segW = size.width / 3.0;
    for (int c = 0; c < 3; c++) {
      final List<double> vals = channels[c];
      if (vals.isEmpty) continue;
      final Path path = Path();
      final double step = segW / math.max(1, vals.length);
      for (int i = 0; i < vals.length; i++) {
        final double x = c * segW + (i + 0.5) * step;
        final double y = size.height * (1.0 - vals[i].clamp(0.0, 1.0));
        if (i == 0) {
          path.moveTo(x, y);
        } else {
          path.lineTo(x, y);
        }
      }
      canvas.drawPath(
        path,
        Paint()
          ..color = colors[c]
          ..style = PaintingStyle.stroke
          ..strokeWidth = 1.5,
      );
    }
  }

  void _paintVectorscope(Canvas canvas, Size size) {
    final double r = math.min(size.width, size.height) * 0.45;
    final Offset center = Offset(size.width * 0.5, size.height * 0.5);
    final Paint ring = Paint()
      ..color = Colors.white.withValues(alpha: 0.18)
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.0;
    canvas.drawCircle(center, r, ring);
    canvas.drawCircle(center, r * 0.5, ring);
    const double rad = 123.0 * math.pi / 180.0;
    canvas.drawLine(
      center,
      Offset(center.dx + r * math.cos(rad), center.dy - r * math.sin(rad)),
      Paint()
        ..color = StudioTokens.accentAmber.withValues(alpha: 0.85)
        ..strokeWidth = 1.4,
    );
    final int n = snapshot.vectorSize;
    if (n <= 0 || snapshot.vectorDensity.length < n * n) return;
    final Paint dotPaint = Paint()..color = StudioTokens.accentCyan;
    for (int gy = 0; gy < n; gy++) {
      for (int gx = 0; gx < n; gx++) {
        if (snapshot.vectorDensity[gy * n + gx] <= 0) continue;
        final double nx = (gx / (n - 1).clamp(1, n)) * 2.0 - 1.0;
        final double ny = (gy / (n - 1).clamp(1, n)) * 2.0 - 1.0;
        canvas.drawCircle(Offset(center.dx + nx * r, center.dy + ny * r), 1.4, dotPaint);
      }
    }
  }

  void _paintHistogram(Canvas canvas, Size size) {
    final List<List<double>> curves = <List<double>>[
      snapshot.histR,
      snapshot.histG,
      snapshot.histB,
      snapshot.histLuma,
    ];
    const List<Color> colors = <Color>[
      Color(0xCCEF4444),
      Color(0xCC22C55E),
      Color(0xCC3B82F6),
      Color(0xE6F8FAFC),
    ];
    for (int c = 0; c < curves.length; c++) {
      final List<double> bins = curves[c];
      if (bins.isEmpty) continue;
      final double maxVal = bins.fold<double>(0.01, math.max);
      final Path path = Path();
      final double step = size.width / math.max(1, bins.length - 1);
      for (int i = 0; i < bins.length; i++) {
        final double x = i * step;
        final double y = size.height * (1.0 - (bins[i] / maxVal).clamp(0.0, 1.0));
        if (i == 0) {
          path.moveTo(x, y);
        } else {
          path.lineTo(x, y);
        }
      }
      canvas.drawPath(
        path,
        Paint()
          ..color = colors[c]
          ..style = PaintingStyle.stroke
          ..strokeWidth = c == 3 ? 1.6 : 1.1,
      );
    }
  }

  @override
  bool shouldRepaint(covariant VideoScopesPainter oldDelegate) =>
      oldDelegate.mode != mode || oldDelegate.snapshot != snapshot;
}
