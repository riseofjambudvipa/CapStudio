// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Timeline Track Labels & Custom Painters (Ruler / Audio Waveform)
// Module:      apps/capstudio_app/lib/features/studio/pro_studio_timeline_painters.dart
// Purpose:     Track label column, static clip lane row, timecode ruler painter,
//              and audio waveform peak painter extracted from pro_studio_timeline.dart.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; strictly < 450 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';

/// Fixed left column displaying V1/T1/B1/A1 track lane indicators.
class TimelineTrackLabelsColumn extends StatelessWidget {
  const TimelineTrackLabelsColumn({
    super.key,
    required this.labelWidth,
  });

  final double labelWidth;

  static const List<({String name, Color dot})> _lanes = <({String name, Color dot})>[
    (name: 'V1 Video', dot: StudioTokens.accentIndigo),
    (name: 'T1 Captions', dot: StudioTokens.accentCyan),
    (name: 'B1 B-Roll', dot: StudioTokens.accentViolet),
    (name: 'A1 Audio', dot: StudioTokens.accentMint),
  ];

  @override
  Widget build(BuildContext context) {
    return SizedBox(
      width: labelWidth,
      child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: <Widget>[
        const SizedBox(height: 18),
        Expanded(
          child: Column(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: _lanes.map((({String name, Color dot}) lane) => SizedBox(
              height: 20,
              child: Row(children: <Widget>[
                Container(width: 5, height: 5, decoration: BoxDecoration(color: lane.dot, shape: BoxShape.circle)),
                const SizedBox(width: 5),
                Expanded(
                  child: Text(
                    lane.name,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: const TextStyle(color: StudioTokens.textMuted, fontSize: 9.5, fontWeight: FontWeight.w600),
                  ),
                ),
              ]),
            )).toList(growable: false),
          ),
        ),
      ]),
    );
  }
}

/// Horizontal row of selectable static clip blocks (used by V1, B1, and empty T1).
class TimelineStaticTrackRow extends StatelessWidget {
  const TimelineStaticTrackRow({
    super.key,
    required this.trackId,
    required this.color,
    required this.segments,
    required this.selectedTrackClip,
    required this.onSelectClip,
  });

  final String trackId;
  final Color color;
  final List<String> segments;
  final String? selectedTrackClip;
  final ValueChanged<String> onSelectClip;

  @override
  Widget build(BuildContext context) {
    return SizedBox(
      height: 20,
      child: Row(
        children: segments.asMap().entries.map((MapEntry<int, String> e) {
          final String clipKey = '${trackId}_${e.key}';
          final bool selected = selectedTrackClip == clipKey;
          return Expanded(
            child: Semantics(
              button: true,
              selected: selected,
              label: 'Track $trackId clip ${e.value}',
              child: Tooltip(
                message: e.value,
                child: GestureDetector(
                  onTap: () => onSelectClip(clipKey),
                  child: Container(
                    margin: const EdgeInsetsDirectional.only(end: 4),
                    padding: const EdgeInsets.symmetric(horizontal: 7),
                    alignment: AlignmentDirectional.centerStart,
                    decoration: BoxDecoration(
                      color: color.withValues(alpha: selected ? 0.28 : 0.14),
                      borderRadius: BorderRadius.circular(6),
                      border: Border.all(
                        color: color.withValues(alpha: selected ? 0.9 : 0.42),
                        width: selected ? 1.15 : 0.75,
                      ),
                    ),
                    child: Text(
                      e.value,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 9.5, fontWeight: FontWeight.w500),
                    ),
                  ),
                ),
              ),
            ),
          );
        }).toList(growable: false),
      ),
    );
  }
}

/// Draws major/minor tick marks and second labels along the scrubbing ruler.
class TimelineTimecodeRulerPainter extends CustomPainter {
  const TimelineTimecodeRulerPainter({required this.maxMs, required this.zoom});
  final int maxMs;
  final double zoom;

  @override
  void paint(Canvas canvas, Size size) {
    final int ticks = (6 * zoom).round().clamp(4, 24);
    final Paint majorP = Paint()..color = StudioTokens.borderSpecular..strokeWidth = 0.8;
    final Paint minorP = Paint()..color = StudioTokens.borderGlass..strokeWidth = 0.6;
    for (int i = 0; i <= ticks; i++) {
      final double x = (i / ticks) * size.width;
      final bool major = i % 2 == 0;
      canvas.drawLine(Offset(x, major ? 6 : 11), Offset(x, size.height - 1), major ? majorP : minorP);
      if (major && i < ticks) {
        final double sec = ((i / ticks) * maxMs) / 1000.0;
        final TextPainter tp = TextPainter(
          text: TextSpan(
            text: '${sec.toStringAsFixed(1)}s',
            style: const TextStyle(color: StudioTokens.textMuted, fontSize: 8.5, fontWeight: FontWeight.w500),
          ),
          textDirection: TextDirection.ltr,
        )..layout();
        tp.paint(canvas, Offset(x + 3, 1));
      }
    }
  }

  @override
  bool shouldRepaint(covariant TimelineTimecodeRulerPainter old) => old.maxMs != maxMs || old.zoom != zoom;
}

/// Draws live Rust FFI waveform peak buckets or a stylized fallback envelope.
class TimelineAudioWaveformPainter extends CustomPainter {
  const TimelineAudioWaveformPainter({required this.playheadRatio, this.peaks});
  final double playheadRatio;
  final List<double>? peaks;

  @override
  void paint(Canvas canvas, Size size) {
    final int bars = (size.width / 4.2).floor().clamp(16, 180);
    final double step = size.width / bars;
    final double midY = size.height / 2;
    final List<double>? live = peaks;
    final bool useLive = live != null && live.isNotEmpty;
    final Paint playedPaint = Paint()
      ..color = StudioTokens.accentMint
      ..strokeWidth = 2.0
      ..strokeCap = StrokeCap.round;
    final Paint unplayedPaint = Paint()
      ..color = StudioTokens.accentMint.withValues(alpha: 0.42)
      ..strokeWidth = 2.0
      ..strokeCap = StrokeCap.round;
    for (int i = 0; i < bars; i++) {
      final double env = useLive
          ? live[((i / bars) * live.length).floor().clamp(0, live.length - 1)].clamp(0.08, 1.0)
          : (math.sin(i * 0.68).abs() * 0.65) + (math.cos(i * 1.37).abs() * 0.35);
      final double barH = (size.height * 0.78 * env).clamp(3.0, size.height - 4);
      final Paint p = (i / bars) <= playheadRatio ? playedPaint : unplayedPaint;
      final double x = i * step + step * 0.5;
      canvas.drawLine(Offset(x, midY - barH / 2), Offset(x, midY + barH / 2), p);
    }
  }

  @override
  bool shouldRepaint(covariant TimelineAudioWaveformPainter old) =>
      (old.playheadRatio - playheadRatio).abs() > 0.004 || !identical(old.peaks, peaks);
}
