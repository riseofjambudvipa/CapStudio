// SPDX-License-Identifier: Apache-2.0

import 'package:material_ui/material_ui.dart';

import 'caption_style_registry.dart';
import 'editor_studio_controller.dart';

/// Animated emoji badge driven by the active [CaptionAnimationPreset].
///
/// Uses a finite [TweenAnimationBuilder] keyed by [emoji] and [wordId] so
/// every word transition triggers kinetic motion while settling cleanly.
class EmojiMotionAnimator extends StatelessWidget {
  /// Creates an animated emoji badge for a caption overlay.
  const EmojiMotionAnimator({
    super.key,
    required this.emoji,
    required this.wordId,
    required this.preset,
    required this.size,
  });

  /// Emoji glyph to render (renders nothing when empty).
  final String emoji;

  /// Active word identifier used to re-trigger entrance motion.
  final String wordId;

  /// Motion preset determining scale, slide, and tilt physics.
  final CaptionAnimationPreset preset;

  /// Target icon font size in logical pixels.
  final double size;

  @override
  Widget build(BuildContext context) {
    if (emoji.trim().isEmpty) {
      return const SizedBox.shrink();
    }

    final Curve curve = switch (preset) {
      CaptionAnimationPreset.popBounce ||
      CaptionAnimationPreset.elasticScale =>
        Curves.easeOutBack,
      CaptionAnimationPreset.wordSlam => Curves.easeOutExpo,
      CaptionAnimationPreset.slideUp => Curves.easeOutCubic,
      _ => Curves.easeOut,
    };

    return TweenAnimationBuilder<double>(
      key: ValueKey<String>('emoji_${wordId}_$emoji'),
      tween: Tween<double>(begin: 0.0, end: 1.0),
      duration: const Duration(milliseconds: 240),
      curve: curve,
      builder: (BuildContext context, double t, Widget? child) {
        final double scale = switch (preset) {
          CaptionAnimationPreset.wordSlam => 1.35 - (0.35 * t),
          CaptionAnimationPreset.fadeGlow => 0.92 + (0.08 * t),
          _ => 0.55 + (0.45 * t),
        };
        final double dy = switch (preset) {
          CaptionAnimationPreset.slideUp => (1.0 - t) * 8.0,
          CaptionAnimationPreset.popBounce => (1.0 - t) * -4.0,
          _ => 0.0,
        };
        final double angle = switch (preset) {
          CaptionAnimationPreset.elasticScale => (1.0 - t) * -0.18,
          CaptionAnimationPreset.neonPulse => (1.0 - t) * 0.12,
          _ => 0.0,
        };

        return Opacity(
          opacity: t.clamp(0.0, 1.0),
          child: Transform.translate(
            offset: Offset(0, dy),
            child: Transform.rotate(
              angle: angle,
              child: Transform.scale(
                scale: scale.clamp(0.4, 1.6),
                child: child,
              ),
            ),
          ),
        );
      },
      child: Text(
        emoji,
        key: const Key('caption_overlay_emoji_badge'),
        maxLines: 1,
        style: TextStyle(fontSize: size.clamp(10.0, 44.0)),
      ),
    );
  }
}

/// Safe-zone kinetic caption overlay that renders active-word highlights,
/// outline stroke/shadow, and [EmojiMotionAnimator] without overflowing even
/// on `120px` micro viewports.
class CaptionOverlay extends StatelessWidget {
  /// Creates a caption overlay for the preview canvas.
  const CaptionOverlay({
    super.key,
    required this.words,
    required this.activeWordId,
    required this.style,
    this.fontScale = 1.0,
    this.strokeWidth,
    this.uppercase,
    this.safeZoneAlignment = const Alignment(0.0, 0.72),
  });

  /// Words in the current visible caption phrase.
  final List<CaptionWord> words;

  /// Identifier of the currently spoken word.
  final String? activeWordId;

  /// Active kinetic caption style from the 120-style catalog.
  final KineticCaptionStyle style;

  /// Font size scale multiplier from the Style Customizer.
  final double fontScale;

  /// Optional stroke width override from the Style Customizer.
  final double? strokeWidth;

  /// Optional uppercase override from the Style Customizer.
  final bool? uppercase;

  /// Normalized safe-zone alignment inside the preview viewport.
  final Alignment safeZoneAlignment;

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (BuildContext context, BoxConstraints constraints) {
        final double width = constraints.maxWidth.isFinite
            ? constraints.maxWidth
            : 320.0;
        final double height = constraints.maxHeight.isFinite
            ? constraints.maxHeight
            : 180.0;
        final bool isMicro = width < 220.0;

        final double baseFontSize =
            ((width * 0.068).clamp(9.0, 32.0) * fontScale).clamp(8.0, 48.0);
        final double effectiveStroke =
            (strokeWidth ?? style.strokeWidth).clamp(0.0, 8.0);
        final bool useUpper = uppercase ?? style.uppercaseDefault;

        final CaptionWord? activeWord = _findActiveWord();
        final double safePadX = isMicro ? 4.0 : 12.0;
        final double safePadY = isMicro ? 4.0 : 10.0;

        return Padding(
          padding: EdgeInsets.symmetric(
            horizontal: safePadX,
            vertical: safePadY,
          ),
          child: Align(
            alignment: safeZoneAlignment,
            child: ConstrainedBox(
              constraints: BoxConstraints(
                maxWidth: (width - (safePadX * 2)).clamp(40.0, 1200.0),
                maxHeight: (height - (safePadY * 2)).clamp(24.0, 800.0),
              ),
              child: FittedBox(
                fit: BoxFit.scaleDown,
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  children: <Widget>[
                    if (activeWord != null && activeWord.emoji.isNotEmpty)
                      Padding(
                        padding: EdgeInsets.only(bottom: isMicro ? 2.0 : 4.0),
                        child: EmojiMotionAnimator(
                          emoji: activeWord.emoji,
                          wordId: activeWord.id,
                          preset: style.animationPreset,
                          size: baseFontSize * 1.15,
                        ),
                      ),
                    Container(
                      key: const Key('caption_overlay_plate'),
                      padding: EdgeInsets.symmetric(
                        horizontal: isMicro ? 6.0 : 12.0,
                        vertical: isMicro ? 3.0 : 6.0,
                      ),
                      decoration: BoxDecoration(
                        color: style.backgroundColor,
                        borderRadius: BorderRadius.circular(isMicro ? 6.0 : 10.0),
                      ),
                      child: words.isEmpty
                          ? Text(
                              'No captions',
                              style: TextStyle(
                                color: style.fillColor,
                                fontSize: baseFontSize,
                                fontWeight: style.fontWeight,
                              ),
                            )
                          : Wrap(
                              alignment: WrapAlignment.center,
                              crossAxisAlignment: WrapCrossAlignment.center,
                              spacing: isMicro ? 4.0 : 8.0,
                              runSpacing: isMicro ? 2.0 : 4.0,
                              children: <Widget>[
                                for (final CaptionWord word in words)
                                  _buildWordToken(
                                    word: word,
                                    isActive: word.id == activeWordId,
                                    fontSize: baseFontSize,
                                    strokeWidth: effectiveStroke,
                                    useUpper: useUpper,
                                  ),
                              ],
                            ),
                    ),
                  ],
                ),
              ),
            ),
          ),
        );
      },
    );
  }

  CaptionWord? _findActiveWord() {
    if (words.isEmpty) {
      return null;
    }
    for (final CaptionWord w in words) {
      if (w.id == activeWordId) {
        return w;
      }
    }
    return words.first;
  }

  Widget _buildWordToken({
    required CaptionWord word,
    required bool isActive,
    required double fontSize,
    required double strokeWidth,
    required bool useUpper,
  }) {
    final String label = useUpper ? word.text.toUpperCase() : word.text;
    final Color textColor = isActive ? style.highlightColor : style.fillColor;
    final double scale = isActive ? 1.08 : 1.0;

    return AnimatedScale(
      scale: scale,
      duration: const Duration(milliseconds: 140),
      curve: Curves.easeOutCubic,
      child: Stack(
        alignment: Alignment.center,
        children: <Widget>[
          if (strokeWidth > 0.0)
            Text(
              label,
              maxLines: 1,
              softWrap: false,
              style: TextStyle(
                fontSize: fontSize,
                fontWeight: style.fontWeight,
                letterSpacing: style.letterSpacing,
                foreground: Paint()
                  ..style = PaintingStyle.stroke
                  ..strokeWidth = strokeWidth
                  ..strokeJoin = StrokeJoin.round
                  ..color = style.strokeColor,
              ),
            ),
          Text(
            label,
            key: isActive ? const Key('caption_overlay_active_word') : null,
            maxLines: 1,
            softWrap: false,
            style: TextStyle(
              color: textColor,
              fontSize: fontSize,
              fontWeight: style.fontWeight,
              letterSpacing: style.letterSpacing,
              shadows: <Shadow>[
                Shadow(
                  color: Colors.black.withValues(alpha: 0.75),
                  offset: const Offset(0, 1.5),
                  blurRadius: isActive ? 6.0 : 3.0,
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}
