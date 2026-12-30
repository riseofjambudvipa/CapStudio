// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Interactive Before/After Color-Grade Split-Screen Wipe
// Module:      apps/capstudio_app/lib/features/studio/stage_compare_wipe.dart
// Purpose:     Renders a draggable vertical Before/After split-screen compare
//              wipe over the preview stage canvas whenever color grading is
//              active, with WCAG-AA badges and screen-reader slider semantics.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; strictly <200 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';

/// Wraps [child] with [colorFilter] and an optional interactive Before/After
/// vertical split-screen wipe handle when [compareEnabled] is true.
class StageColorCompareWipe extends StatelessWidget {
  const StageColorCompareWipe({
    super.key,
    required this.child,
    this.colorFilter,
    this.compareEnabled = false,
    this.splitFraction = 0.5,
    this.onSplitChanged,
  });

  final Widget child;
  final ColorFilter? colorFilter;
  final bool compareEnabled;
  final double splitFraction;
  final ValueChanged<double>? onSplitChanged;

  @override
  Widget build(BuildContext context) {
    final ColorFilter? cf = colorFilter;
    if (cf == null) return child;
    final Widget graded = ColorFiltered(
      key: const ValueKey<String>('stage_color_filter'),
      colorFilter: cf,
      child: child,
    );
    if (!compareEnabled) return graded;

    final double frac = splitFraction.clamp(0.05, 0.95);
    final bool isRtl = Directionality.of(context) == TextDirection.rtl;
    return LayoutBuilder(
      builder: (BuildContext _, BoxConstraints box) {
        final double w = box.maxWidth;
        final double splitX = w * frac;
        final bool showLabels = w >= 150;
        return Stack(
          key: const ValueKey<String>('stage_compare_wipe_stack'),
          fit: StackFit.expand,
          children: <Widget>[
            // Start side (ungraded "Before" reference).
            child,
            // End side (graded "After" preview clipped at splitFraction).
            ClipRect(
              clipper: _RightSplitClipper(frac, isRtl: isRtl),
              child: graded,
            ),
            // Vertical split divider line.
            PositionedDirectional(
              start: (splitX - 1.0).clamp(0.0, w),
              top: 0,
              bottom: 0,
              child: IgnorePointer(
                child: Container(
                  width: 2.0,
                  decoration: BoxDecoration(
                    color: Colors.white.withValues(alpha: 0.92),
                    boxShadow: const <BoxShadow>[
                      BoxShadow(color: Color(0x99000000), blurRadius: 6),
                    ],
                  ),
                ),
              ),
            ),
            if (showLabels) ...<Widget>[
              const PositionedDirectional(
                top: 36,
                start: 10,
                child: _CompareLabelBadge(
                  key: ValueKey<String>('stage_compare_before_label'),
                  text: 'Before',
                ),
              ),
              const PositionedDirectional(
                top: 36,
                end: 10,
                child: _CompareLabelBadge(
                  key: ValueKey<String>('stage_compare_after_label'),
                  text: 'After',
                  accent: StudioTokens.accentAmber,
                ),
              ),
            ],
            // Interactive drag handle centered on the split line.
            PositionedDirectional(
              start: (splitX - 18.0).clamp(0.0, (w - 36.0).clamp(0.0, w)),
              top: 0,
              bottom: 0,
              width: 36,
              child: Semantics(
                slider: true,
                label: 'Color grade before and after split wipe',
                value: '${(frac * 100).round()}%',
                increasedValue: '${((frac + 0.05).clamp(0.05, 0.95) * 100).round()}%',
                decreasedValue: '${((frac - 0.05).clamp(0.05, 0.95) * 100).round()}%',
                onIncrease: onSplitChanged == null
                    ? null
                    : () => onSplitChanged!((frac + 0.05).clamp(0.05, 0.95)),
                onDecrease: onSplitChanged == null
                    ? null
                    : () => onSplitChanged!((frac - 0.05).clamp(0.05, 0.95)),
                child: GestureDetector(
                  key: const ValueKey<String>('stage_compare_wipe_handle'),
                  behavior: HitTestBehavior.opaque,
                  onHorizontalDragUpdate: (DragUpdateDetails d) {
                    if (w <= 0 || onSplitChanged == null) return;
                    final double delta = isRtl ? -d.delta.dx : d.delta.dx;
                    final double next =
                        ((splitX + delta) / w).clamp(0.05, 0.95);
                    onSplitChanged!(next);
                  },
                  onDoubleTap: () => onSplitChanged?.call(0.5),
                  child: Center(
                    child: Container(
                      width: 28,
                      height: 28,
                      decoration: BoxDecoration(
                        color: const Color(0xE6141418),
                        shape: BoxShape.circle,
                        border: Border.all(
                          color: Colors.white.withValues(alpha: 0.9),
                          width: 1.4,
                        ),
                        boxShadow: const <BoxShadow>[
                          BoxShadow(color: Color(0x88000000), blurRadius: 8),
                        ],
                      ),
                      child: const Icon(
                        Icons.compare_arrows_rounded,
                        size: 16,
                        color: Colors.white,
                      ),
                    ),
                  ),
                ),
              ),
            ),
          ],
        );
      },
    );
  }
}

class _CompareLabelBadge extends StatelessWidget {
  const _CompareLabelBadge({super.key, required this.text, this.accent});
  final String text;
  final Color? accent;

  @override
  Widget build(BuildContext context) => IgnorePointer(
        child: Container(
          padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 2.5),
          decoration: BoxDecoration(
            color: const Color(0xCC121216),
            borderRadius: BorderRadius.circular(999),
            border: Border.all(
              color: (accent ?? Colors.white).withValues(alpha: 0.65),
              width: 0.8,
            ),
          ),
          child: Text(
            text,
            style: TextStyle(
              color: accent ?? Colors.white,
              fontSize: 9.5,
              fontWeight: FontWeight.w800,
              letterSpacing: 0.3,
            ),
          ),
        ),
      );
}

class _RightSplitClipper extends CustomClipper<Rect> {
  const _RightSplitClipper(this.fraction, {this.isRtl = false});
  final double fraction;
  final bool isRtl;

  @override
  Rect getClip(Size size) => isRtl
      ? Rect.fromLTRB(0, 0, size.width * (1.0 - fraction), size.height)
      : Rect.fromLTRB(size.width * fraction, 0, size.width, size.height);

  @override
  bool shouldReclip(_RightSplitClipper oldClipper) =>
      oldClipper.fraction != fraction || oldClipper.isRtl != isRtl;
}
