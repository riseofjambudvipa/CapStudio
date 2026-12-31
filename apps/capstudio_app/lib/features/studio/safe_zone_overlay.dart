// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — 5-Platform Safe-Zone Silhouettes & Magnetic Center Snap Guides
// Module:      apps/capstudio_app/lib/features/studio/safe_zone_overlay.dart
// Purpose:     Accurate TikTok, Instagram Reels, YouTube Shorts, and SMPTE
//              90%/80% safe-zone overlays, toolbar selector, plus magnetic
//              center snap math and alignment guides for caption dragging.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; strictly <500 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';

/// Supported broadcast and social platform safe-zone overlay presets.
enum SafeZonePlatform {
  none('Off', 'No Safe Zone'),
  tiktok('TikTok', 'Action Rail + Caption Bar'),
  reels('Reels', 'Instagram Reels Chrome'),
  shorts('Shorts', 'Shorts Rail + Title Bar'),
  smpte('SMPTE', '90% Action / 80% Title Safe'),
  thirds('Thirds', '3x3 Composition Grid');

  const SafeZonePlatform(this.label, this.description);

  final String label;
  final String description;
}

/// Result of applying magnetic center snapping to normalized `(x, y)` coordinates.
class MagneticSnapResult {
  const MagneticSnapResult({
    required this.x,
    required this.y,
    required this.snappedX,
    required this.snappedY,
  });

  final double x;
  final double y;
  final bool snappedX;
  final bool snappedY;

  bool get anySnapped => snappedX || snappedY;
}

/// Applies subtle magnetic center snap around `(0.5, 0.5)` within [threshold].
MagneticSnapResult applyMagneticCenterSnap({
  required double rawX,
  required double rawY,
  double threshold = 0.035,
}) {
  final bool snapX = (rawX - 0.5).abs() <= threshold;
  final bool snapY = (rawY - 0.5).abs() <= threshold;
  return MagneticSnapResult(
    x: snapX ? 0.5 : rawX,
    y: snapY ? 0.5 : rawY,
    snappedX: snapX,
    snappedY: snapY,
  );
}

/// Stage toolbar dropdown chip for switching among all 5 [SafeZonePlatform]s.
class SafeZoneSelectorButton extends StatelessWidget {
  const SafeZoneSelectorButton({
    super.key,
    required this.activeZone,
    this.onSelectPlatform,
    this.onToggleFallback,
  });

  final SafeZonePlatform activeZone;
  final ValueChanged<SafeZonePlatform>? onSelectPlatform;
  final VoidCallback? onToggleFallback;

  @override
  Widget build(BuildContext context) {
    if (onSelectPlatform == null && onToggleFallback != null) {
      return StudioGlassActionChip(
        key: const ValueKey<String>('stage_safe_zone_selector'),
        icon: Icons.crop_free_rounded,
        label: activeZone == SafeZonePlatform.none ? 'Safe' : activeZone.label,
        active: activeZone != SafeZonePlatform.none,
        onTap: onToggleFallback,
        tooltip: 'Toggle Safe Zone Overlay',
      );
    }
    final bool isActive = activeZone != SafeZonePlatform.none;
    return PopupMenuButton<SafeZonePlatform>(
      key: const ValueKey<String>('stage_safe_zone_selector'),
      tooltip: 'Select Safe Zone Platform',
      color: StudioTokens.cardElevated,
      initialValue: activeZone,
      onSelected: (SafeZonePlatform p) => onSelectPlatform?.call(p),
      itemBuilder: (BuildContext _) {
        return SafeZonePlatform.values.map((SafeZonePlatform p) {
          final bool selected = p == activeZone;
          return PopupMenuItem<SafeZonePlatform>(
            key: ValueKey<String>('safe_zone_menu_${p.name}'),
            value: p,
            child: Row(
              children: <Widget>[
                Icon(
                  selected ? Icons.check_circle_rounded : Icons.crop_free_rounded,
                  size: 15,
                  color: selected ? StudioTokens.accentCyan : StudioTokens.textMuted,
                ),
                const SizedBox(width: 8),
                Expanded(
                  child: Text(
                    '${p.label} · ${p.description}',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 12),
                  ),
                ),
              ],
            ),
          );
        }).toList(growable: false);
      },
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 9, vertical: 5),
        decoration: BoxDecoration(
          color: isActive
              ? StudioTokens.accentIndigo.withValues(alpha: 0.28)
              : Colors.white.withValues(alpha: 0.06),
          borderRadius: BorderRadius.circular(10),
          border: Border.all(
            color: isActive ? StudioTokens.accentCyan.withValues(alpha: 0.72) : StudioTokens.borderGlass,
            width: 0.9,
          ),
        ),
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: <Widget>[
            Icon(
              Icons.crop_free_rounded,
              size: 14,
              color: isActive ? StudioTokens.accentCyan : StudioTokens.textSecondary,
            ),
            const SizedBox(width: 5),
            Flexible(
              child: Text(
                'Safe: ${activeZone.label}',
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  fontSize: 11,
                  fontWeight: FontWeight.w600,
                  color: isActive ? StudioTokens.textPrimary : StudioTokens.textSecondary,
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

/// Renders the selected [SafeZonePlatform] UI silhouette or SMPTE frame.
class SafeZoneOverlay extends StatelessWidget {
  const SafeZoneOverlay({super.key, required this.platform});

  final SafeZonePlatform platform;

  @override
  Widget build(BuildContext context) {
    if (platform == SafeZonePlatform.none) {
      return const SizedBox.shrink(key: ValueKey<String>('safe_zone_overlay_none'));
    }
    return Positioned.fill(
      child: IgnorePointer(
        child: CustomPaint(
          key: ValueKey<String>('safe_zone_overlay_${platform.name}'),
          painter: _SafeZonePainter(platform: platform),
        ),
      ),
    );
  }
}

/// Renders glowing horizontal/vertical center snap guides when caption drag snaps.
class MagneticSnapGuidesOverlay extends StatelessWidget {
  const MagneticSnapGuidesOverlay({
    super.key,
    required this.showVerticalCenter,
    required this.showHorizontalCenter,
  });

  final bool showVerticalCenter;
  final bool showHorizontalCenter;

  @override
  Widget build(BuildContext context) {
    if (!showVerticalCenter && !showHorizontalCenter) return const SizedBox.shrink();
    return Positioned.fill(
      child: IgnorePointer(
        child: Stack(
          fit: StackFit.expand,
          children: <Widget>[
            if (showVerticalCenter)
              CustomPaint(
                key: const ValueKey<String>('stage_snap_guide_vertical'),
                painter: const _CenterSnapGuidePainter(axis: Axis.vertical),
              ),
            if (showHorizontalCenter)
              CustomPaint(
                key: const ValueKey<String>('stage_snap_guide_horizontal'),
                painter: const _CenterSnapGuidePainter(axis: Axis.horizontal),
              ),
          ],
        ),
      ),
    );
  }
}

class _CenterSnapGuidePainter extends CustomPainter {
  const _CenterSnapGuidePainter({required this.axis});

  final Axis axis;

  @override
  void paint(Canvas canvas, Size size) {
    final Paint glow = Paint()..color = StudioTokens.accentCyan.withValues(alpha: 0.35)..strokeWidth = 4.0;
    final Paint core = Paint()..color = StudioTokens.accentCyan.withValues(alpha: 0.95)..strokeWidth = 1.2;
    if (axis == Axis.vertical) {
      final double cx = size.width * 0.5;
      canvas.drawLine(Offset(cx, 0), Offset(cx, size.height), glow);
      _drawDashedLine(canvas, Offset(cx, 0), Offset(cx, size.height), core, dash: 6, gap: 4);
    } else {
      final double cy = size.height * 0.5;
      canvas.drawLine(Offset(0, cy), Offset(size.width, cy), glow);
      _drawDashedLine(canvas, Offset(0, cy), Offset(size.width, cy), core, dash: 6, gap: 4);
    }
  }

  @override
  bool shouldRepaint(covariant _CenterSnapGuidePainter old) => old.axis != axis;
}

class _SafeZonePainter extends CustomPainter {
  const _SafeZonePainter({required this.platform});

  final SafeZonePlatform platform;

  @override
  void paint(Canvas canvas, Size size) {
    if (size.isEmpty) return;
    switch (platform) {
      case SafeZonePlatform.none:
        return;
      case SafeZonePlatform.thirds:
        _paintRuleOfThirds(canvas, size);
      case SafeZonePlatform.tiktok:
        _paintSocialChrome(
          canvas,
          size,
          chromeColor: const Color(0x40F43F5E),
          strokeColor: StudioTokens.accentCyan,
          tag: 'TikTok Safe',
          topFrac: 0.09,
          railFrac: 0.16,
          railTop: 0.42,
          railBot: 0.84,
          railIcons: 5,
          botFrac: 0.18,
        );
      case SafeZonePlatform.reels:
        _paintSocialChrome(
          canvas,
          size,
          chromeColor: const Color(0x3DA855F7),
          strokeColor: StudioTokens.accentRose,
          tag: 'Reels Safe',
          topFrac: 0.10,
          railFrac: 0.14,
          railTop: 0.50,
          railBot: 0.84,
          railIcons: 4,
          botFrac: 0.19,
        );
      case SafeZonePlatform.shorts:
        _paintSocialChrome(
          canvas,
          size,
          chromeColor: const Color(0x3DEF4444),
          strokeColor: StudioTokens.accentAmber,
          tag: 'Shorts Safe',
          topFrac: 0.09,
          railFrac: 0.15,
          railTop: 0.38,
          railBot: 0.83,
          railIcons: 5,
          botFrac: 0.17,
        );
      case SafeZonePlatform.smpte:
        _paintSmpte(canvas, size);
    }
  }

  void _paintSocialChrome(
    Canvas canvas,
    Size s, {
    required Color chromeColor,
    required Color strokeColor,
    required String tag,
    required double topFrac,
    required double railFrac,
    required double railTop,
    required double railBot,
    required int railIcons,
    required double botFrac,
  }) {
    final Paint chromeFill = Paint()..color = chromeColor;
    final Paint iconFill = Paint()..color = Colors.white.withValues(alpha: 0.28);
    final Paint safeStroke = Paint()
      ..color = strokeColor.withValues(alpha: 0.55)
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.0;

    canvas.drawRect(Rect.fromLTWH(0, 0, s.width, s.height * topFrac), chromeFill);
    final double railW = s.width * railFrac;
    final double railX = s.width - railW;
    canvas.drawRect(
      Rect.fromLTWH(railX, s.height * railTop, railW, s.height * (railBot - railTop)),
      chromeFill,
    );
    final double iconCx = railX + railW * 0.5;
    final double iconR = math.max(3.5, railW * 0.23);
    final double stepY = (railBot - railTop) / (railIcons + 0.5);
    for (int i = 0; i < railIcons; i++) {
      canvas.drawCircle(Offset(iconCx, s.height * (railTop + (i + 0.65) * stepY)), iconR, iconFill);
    }
    final double botH = s.height * botFrac;
    canvas.drawRect(Rect.fromLTWH(0, s.height - botH, s.width, botH), chromeFill);
    _drawPill(canvas, Rect.fromLTWH(s.width * 0.05, s.height * 0.855, s.width * 0.34, 5), iconFill);
    _drawPill(canvas, Rect.fromLTWH(s.width * 0.05, s.height * 0.90, s.width * 0.64, 5), iconFill);
    _drawPill(canvas, Rect.fromLTWH(s.width * 0.05, s.height * 0.94, s.width * 0.48, 4.5), iconFill);

    final Rect safeRect = Rect.fromLTRB(
      s.width * 0.05,
      s.height * (topFrac + 0.01),
      s.width - railW - 4,
      s.height - botH - 4,
    );
    _drawDashedRect(canvas, safeRect, safeStroke);
    _paintTag(canvas, tag, Offset(safeRect.left + 4, safeRect.top + 3), strokeColor);
  }

  void _paintSmpte(Canvas canvas, Size s) {
    final Rect actionSafe = Rect.fromLTRB(s.width * 0.05, s.height * 0.05, s.width * 0.95, s.height * 0.95);
    final Paint actionPaint = Paint()
      ..color = StudioTokens.accentCyan.withValues(alpha: 0.68)
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.0;
    _drawDashedRect(canvas, actionSafe, actionPaint, dash: 7, gap: 4);
    _paintTag(canvas, '90% ACTION SAFE', Offset(actionSafe.left + 4, actionSafe.top + 3), StudioTokens.accentCyan);

    final Rect titleSafe = Rect.fromLTRB(s.width * 0.10, s.height * 0.10, s.width * 0.90, s.height * 0.90);
    final Paint titlePaint = Paint()
      ..color = StudioTokens.accentAmber.withValues(alpha: 0.72)
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.0;
    _drawDashedRect(canvas, titleSafe, titlePaint, dash: 5, gap: 4);
    _paintTag(canvas, '80% TITLE SAFE', Offset(titleSafe.left + 4, titleSafe.top + 3), StudioTokens.accentAmber);

    final Offset c = Offset(s.width * 0.5, s.height * 0.5);
    final Paint crossPaint = Paint()..color = Colors.white.withValues(alpha: 0.35)..strokeWidth = 0.9;
    canvas.drawLine(Offset(c.dx - 8, c.dy), Offset(c.dx + 8, c.dy), crossPaint);
    canvas.drawLine(Offset(c.dx, c.dy - 8), Offset(c.dx, c.dy + 8), crossPaint);
  }

  void _drawPill(Canvas canvas, Rect rect, Paint paint) =>
      canvas.drawRRect(RRect.fromRectAndRadius(rect, const Radius.circular(999)), paint);

  void _paintTag(Canvas canvas, String text, Offset offset, Color color) {
    final TextPainter tp = TextPainter(
      text: TextSpan(
        text: text,
        style: TextStyle(color: color.withValues(alpha: 0.88), fontSize: 8.5, fontWeight: FontWeight.w700),
      ),
      textDirection: TextDirection.ltr,
    )..layout();
    tp.paint(canvas, offset);
  }

  void _paintRuleOfThirds(Canvas canvas, Size size) {
    final Paint grid = Paint()..color = Colors.white.withValues(alpha: 0.42)..strokeWidth = 1.0;
    final Paint dot = Paint()..color = StudioTokens.accentCyan.withValues(alpha: 0.85)..style = PaintingStyle.stroke..strokeWidth = 1.3;
    for (int i = 1; i <= 2; i++) {
      final double x = size.width * (i / 3.0);
      final double y = size.height * (i / 3.0);
      canvas.drawLine(Offset(x, 0), Offset(x, size.height), grid);
      canvas.drawLine(Offset(0, y), Offset(size.width, y), grid);
    }
    for (int ix = 1; ix <= 2; ix++) {
      for (int iy = 1; iy <= 2; iy++) {
        canvas.drawCircle(Offset(size.width * (ix / 3.0), size.height * (iy / 3.0)), 4.0, dot);
      }
    }
  }

  @override
  bool shouldRepaint(covariant _SafeZonePainter old) => old.platform != platform;
}

void _drawDashedRect(Canvas canvas, Rect rect, Paint paint, {double dash = 5, double gap = 4}) {
  _drawDashedLine(canvas, rect.topLeft, rect.topRight, paint, dash: dash, gap: gap);
  _drawDashedLine(canvas, rect.topRight, rect.bottomRight, paint, dash: dash, gap: gap);
  _drawDashedLine(canvas, rect.bottomRight, rect.bottomLeft, paint, dash: dash, gap: gap);
  _drawDashedLine(canvas, rect.bottomLeft, rect.topLeft, paint, dash: dash, gap: gap);
}

void _drawDashedLine(Canvas canvas, Offset start, Offset end, Paint paint, {double dash = 5, double gap = 4}) {
  final Offset delta = end - start;
  final double dist = delta.distance;
  if (dist <= 0.001) return;
  final Offset dir = delta / dist;
  double pos = 0;
  while (pos < dist) {
    final double next = math.min(pos + dash, dist);
    canvas.drawLine(start + dir * pos, start + dir * next, paint);
    pos = next + gap;
  }
}
