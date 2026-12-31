// SPDX-License-Identifier: Apache-2.0

import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

/// Psychological progression curve for the retention progress bar.
enum RetentionBarCurve {
  /// Constant 1:1 progression from start to finish.
  linear('Linear'),

  /// Advances faster in the first 30% to maximize Shorts/Reels watch-time.
  fastStartEased('Fast-Start Eased'),

  /// Logarithmic hook curve with strong early momentum and smooth tail.
  logarithmicHook('Logarithmic Hook');

  const RetentionBarCurve(this.label);

  /// Human-readable curve label.
  final String label;
}

/// Edge placement for the retention progress bar overlay.
enum RetentionBarEdge {
  /// Anchored flush to the top edge of the video viewport.
  top,

  /// Anchored flush to the bottom edge of the video viewport.
  bottom,
}

/// Pure deterministic evaluation of visual retention progress in `[0.0, 1.0]`.
///
/// Guarantees exact endpoints (`0.0 -> 0.0`, `1.0 -> 1.0`), strict monotonicity,
/// and NaN/out-of-range safety. For [RetentionBarCurve.fastStartEased], the bar
/// advances faster in the opening 30% (`evaluate(0.25) > 0.25`).
double evaluateRetentionProgress(double rawProgress, RetentionBarCurve curve) {
  if (rawProgress.isNaN || rawProgress <= 0.0) {
    return 0.0;
  }
  if (rawProgress >= 1.0) {
    return 1.0;
  }

  final double t = rawProgress.clamp(0.0, 1.0).toDouble();
  final double mapped = switch (curve) {
    RetentionBarCurve.linear => t,
    RetentionBarCurve.fastStartEased => 1.0 - math.pow(1.0 - t, 2.2).toDouble(),
    RetentionBarCurve.logarithmicHook =>
      math.log(1.0 + 9.0 * t) / math.ln10,
  };
  return mapped.clamp(0.0, 1.0).toDouble();
}

/// Immutable configuration for [RetentionProgressBarOverlay].
class RetentionProgressBarConfig {
  /// Creates a retention progress bar configuration.
  const RetentionProgressBarConfig({
    this.enabled = true,
    this.heightPx = 5.0,
    this.edge = RetentionBarEdge.bottom,
    this.gradientStartColor = const Color(0xFFFF2E4C),
    this.gradientEndColor = const Color(0xFFFFE600),
    this.trackColor = const Color(0x44000000),
    this.glowIntensity = 0.45,
    this.curve = RetentionBarCurve.fastStartEased,
  });

  /// Minimum supported bar thickness in logical pixels.
  static const double minHeightPx = 2.0;

  /// Maximum supported bar thickness in logical pixels.
  static const double maxHeightPx = 16.0;

  /// Whether the retention bar is rendered.
  final bool enabled;

  /// Requested bar thickness in logical pixels (clamped to `2..16`).
  final double heightPx;

  /// Top or bottom edge alignment.
  final RetentionBarEdge edge;

  /// Leading gradient color on the left side of the progress fill.
  final Color gradientStartColor;

  /// Trailing gradient color at the active progress tip.
  final Color gradientEndColor;

  /// Background track color spanning the full viewport width.
  final Color trackColor;

  /// Glow bloom strength in `0.0..1.0`.
  final double glowIntensity;

  /// Progression curve mapping raw playback progress to visual fill ratio.
  final RetentionBarCurve curve;

  /// Bar height clamped safely within `[minHeightPx, maxHeightPx]`.
  double get effectiveHeightPx {
    if (heightPx.isNaN || !heightPx.isFinite) {
      return minHeightPx;
    }
    return heightPx.clamp(minHeightPx, maxHeightPx).toDouble();
  }

  /// Glow intensity clamped safely within `[0.0, 1.0]`.
  double get effectiveGlowIntensity {
    if (glowIntensity.isNaN || !glowIntensity.isFinite) {
      return 0.0;
    }
    return glowIntensity.clamp(0.0, 1.0).toDouble();
  }

  /// Returns a copy with selectively updated fields.
  RetentionProgressBarConfig copyWith({
    bool? enabled,
    double? heightPx,
    RetentionBarEdge? edge,
    Color? gradientStartColor,
    Color? gradientEndColor,
    Color? trackColor,
    double? glowIntensity,
    RetentionBarCurve? curve,
  }) {
    return RetentionProgressBarConfig(
      enabled: enabled ?? this.enabled,
      heightPx: heightPx ?? this.heightPx,
      edge: edge ?? this.edge,
      gradientStartColor: gradientStartColor ?? this.gradientStartColor,
      gradientEndColor: gradientEndColor ?? this.gradientEndColor,
      trackColor: trackColor ?? this.trackColor,
      glowIntensity: glowIntensity ?? this.glowIntensity,
      curve: curve ?? this.curve,
    );
  }

  @override
  bool operator ==(Object other) {
    if (identical(this, other)) {
      return true;
    }
    return other is RetentionProgressBarConfig &&
        other.enabled == enabled &&
        other.heightPx == heightPx &&
        other.edge == edge &&
        other.gradientStartColor == gradientStartColor &&
        other.gradientEndColor == gradientEndColor &&
        other.trackColor == trackColor &&
        other.glowIntensity == glowIntensity &&
        other.curve == curve;
  }

  @override
  int get hashCode => Object.hash(
        enabled,
        heightPx,
        edge,
        gradientStartColor,
        gradientEndColor,
        trackColor,
        glowIntensity,
        curve,
      );
}

/// GPU-isolated retention progress bar overlay (`RepaintBoundary` + `CustomPaint`).
///
/// Renders cleanly with zero overflow across viewports from `120x240` to `4K`.
class RetentionProgressBarOverlay extends StatelessWidget {
  /// Creates a retention progress bar overlay.
  const RetentionProgressBarOverlay({
    super.key,
    required this.progress,
    this.config = const RetentionProgressBarConfig(),
    this.child,
  });

  /// Raw playback progress in `[0.0, 1.0]`.
  final double progress;

  /// Visual and curve configuration.
  final RetentionProgressBarConfig config;

  /// Optional underlying canvas or video preview widget.
  final Widget? child;

  @override
  Widget build(BuildContext context) {
    if (!config.enabled) {
      return child ?? const SizedBox.shrink();
    }

    final Widget barLayer = IgnorePointer(
      child: RepaintBoundary(
        child: CustomPaint(
          painter: _RetentionProgressBarPainter(
            visualProgress: evaluateRetentionProgress(progress, config.curve),
            config: config,
            textDirection: Directionality.of(context),
          ),
          child: const SizedBox.expand(),
        ),
      ),
    );

    if (child == null) {
      return barLayer;
    }

    return Stack(
      fit: StackFit.expand,
      children: <Widget>[
        child!,
        Positioned.fill(child: barLayer),
      ],
    );
  }
}

class _RetentionProgressBarPainter extends CustomPainter {
  const _RetentionProgressBarPainter({
    required this.visualProgress,
    required this.config,
    required this.textDirection,
  });

  final double visualProgress;
  final RetentionProgressBarConfig config;
  final TextDirection textDirection;

  @override
  void paint(Canvas canvas, Size size) {
    if (size.width <= 0.0 || size.height <= 0.0) {
      return;
    }

    final double barHeight =
        math.min(config.effectiveHeightPx, size.height).clamp(0.0, size.height);
    final double topY = config.edge == RetentionBarEdge.top
        ? 0.0
        : (size.height - barHeight);

    final Rect trackRect = Rect.fromLTWH(0.0, topY, size.width, barHeight);
    final Paint trackPaint = Paint()
      ..color = config.trackColor
      ..style = PaintingStyle.fill;
    canvas.drawRect(trackRect, trackPaint);

    final double fillWidth =
        (size.width * visualProgress).clamp(0.0, size.width).toDouble();
    if (fillWidth <= 0.0) {
      return;
    }

    final Rect fillRect = Rect.fromLTWH(0.0, topY, fillWidth, barHeight);
    final double glow = config.effectiveGlowIntensity;
    if (glow > 0.0) {
      final double sigma = (barHeight * 0.85 * glow).clamp(0.5, 14.0);
      final Paint glowPaint = Paint()
        ..color = config.gradientEndColor.withValues(alpha: 0.55 * glow)
        ..maskFilter = MaskFilter.blur(BlurStyle.normal, sigma);
      canvas.drawRect(fillRect, glowPaint);
    }

    final Paint fillPaint = Paint()
      ..style = PaintingStyle.fill
      ..shader = LinearGradient(
        begin: AlignmentDirectional.centerStart,
        end: AlignmentDirectional.centerEnd,
        colors: <Color>[
          config.gradientStartColor,
          config.gradientEndColor,
        ],
      ).createShader(fillRect, textDirection: textDirection);
    canvas.drawRect(fillRect, fillPaint);
  }

  @override
  bool shouldRepaint(covariant _RetentionProgressBarPainter oldDelegate) {
    return oldDelegate.visualProgress != visualProgress ||
        oldDelegate.config != config ||
        oldDelegate.textDirection != textDirection;
  }
}
