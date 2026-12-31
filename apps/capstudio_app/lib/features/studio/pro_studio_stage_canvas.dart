// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Preview Stage Canvas Frame Layer
// Module:      apps/capstudio_app/lib/features/studio/pro_studio_stage_canvas.dart
// Purpose:     Renders the clipped aspect-ratio preview frame including the
//              color-graded Rust RGBA frame or ambient orbs, progress bar,
//              optional brand overlay layer, safe zones, magnetic snap guides,
//              HUD pills, status badges, and interactive caption overlay.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; strictly <200 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'dart:math' as math;
import 'dart:ui' as ui;

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';
import '../editor/editor_studio_controller.dart';
import 'caption_style_cards.dart';
import 'pro_stage_tool_popovers.dart';
import 'pro_studio_stage_overlay.dart';
import 'safe_zone_overlay.dart';
import 'stage_compare_wipe.dart';

/// Stateless preview canvas frame rendered inside the stage aspect ratio box.
class ProStageCanvasFrame extends StatelessWidget {
  const ProStageCanvasFrame({
    super.key,
    required this.progress,
    required this.resolutionLabel,
    required this.phrase,
    required this.activeEmoji,
    required this.activePhraseIdx,
    required this.emojiScale,
    required this.emojiLift,
    required this.isLiveRust,
    required this.rustFrameImage,
    required this.videoFit,
    required this.activeSafeZone,
    required this.selectedPreset,
    required this.captionX,
    required this.captionY,
    required this.isDraggingCaption,
    required this.snappedX,
    required this.snappedY,
    required this.isCaptionsVisible,
    required this.cleanAudioEnabled,
    required this.colorAdjustments,
    required this.onStartCaptionDrag,
    required this.onUpdateCaptionDrag,
    required this.onEndCaptionDrag,
    this.brandOverlayLayer,
    this.compareSplitEnabled = false,
    this.compareSplitFraction = 0.5,
    this.onCompareSplitChanged,
    this.onToggleCompareSplit,
  });

  final double progress, emojiScale, emojiLift, captionX, captionY;
  final String resolutionLabel, activeEmoji;
  final List<CaptionWord> phrase;
  final int activePhraseIdx;
  final bool isLiveRust, isDraggingCaption, snappedX, snappedY, isCaptionsVisible, cleanAudioEnabled;
  final ui.Image? rustFrameImage;
  final BoxFit videoFit;
  final SafeZonePlatform activeSafeZone;
  final ProCaptionStylePreset selectedPreset;
  final StageColorAdjustments colorAdjustments;
  final VoidCallback onStartCaptionDrag, onEndCaptionDrag;
  final void Function(DragUpdateDetails details, Size canvasSize) onUpdateCaptionDrag;
  final Widget? brandOverlayLayer;
  final bool compareSplitEnabled;
  final double compareSplitFraction;
  final ValueChanged<double>? onCompareSplitChanged;
  final VoidCallback? onToggleCompareSplit;

  @override
  Widget build(BuildContext context) {
    final List<String> displayWords = phrase.isEmpty
        ? const <String>['Build', 'viral', 'captions']
        : phrase.map((CaptionWord w) => w.text).toList(growable: false);

    return Container(
      decoration: BoxDecoration(
        gradient: StudioTokens.stageBackdrop,
        borderRadius: BorderRadius.circular(22),
        border: Border.all(color: StudioTokens.borderSpecular, width: 1.1),
        boxShadow: const <BoxShadow>[
          BoxShadow(color: Color(0x52000000), blurRadius: 34, offset: Offset(0, 14)),
        ],
      ),
      child: ClipRRect(
        borderRadius: BorderRadius.circular(21),
        child: LayoutBuilder(builder: (BuildContext _, BoxConstraints box) {
          final double w = box.maxWidth;
          final double h = box.maxHeight;
          final double overlayTop = (captionY * h - 48).clamp(24.0, math.max(24.0, h - 108.0));
          final double horizShift = (captionX - 0.5) * w * 0.65;
          final Widget modePill = isDraggingCaption
              ? Semantics(
                  excludeSemantics: true,
                  label: 'Caption position X ${(captionX * 100).round()}% Y ${(captionY * 100).round()}%',
                  child: StageHudPill(
                    label:
                        'X ${(captionX * 100).round()}% · Y ${(captionY * 100).round()}%${(snappedX || snappedY) ? ' · SNAP' : ''}',
                  ),
                )
              : Semantics(
                  excludeSemantics: true,
                  label: 'Renderer mode: ${isLiveRust ? 'Rust GPU' : 'Fallback'}',
                  child: StageHudPill(
                    key: const ValueKey<String>('stage_render_mode_badge'),
                    label: isLiveRust ? 'Rust GPU' : 'Fallback',
                    dotColor: isLiveRust ? StudioTokens.accentMint : StudioTokens.accentAmber,
                  ),
                );
          return Stack(fit: StackFit.expand, children: <Widget>[
            _wrapColorGrade(isLiveRust
                ? RawImage(
                    key: const ValueKey<String>('stage_rust_preview_image'),
                    image: rustFrameImage,
                    fit: videoFit,
                    filterQuality: FilterQuality.medium,
                  )
                : Stack(fit: StackFit.expand, children: <Widget>[
                    StageAmbientOrb(top: -40, right: -30, size: 170, color: StudioTokens.accentAmber.withValues(alpha: 0.14)),
                    StageAmbientOrb(bottom: -50, left: -30, size: 190, color: StudioTokens.accentViolet.withValues(alpha: 0.10)),
                  ])),
            PositionedDirectional(
              top: 0, start: 0, end: 0,
              child: Semantics(
                label: 'Playback progress',
                child: LinearProgressIndicator(
                  value: progress, minHeight: 2.5, backgroundColor: Colors.white12,
                  valueColor: const AlwaysStoppedAnimation<Color>(StudioTokens.accentAmber),
                ),
              ),
            ),
            ?brandOverlayLayer,
            SafeZoneOverlay(platform: activeSafeZone),
            MagneticSnapGuidesOverlay(
              showVerticalCenter: isDraggingCaption && snappedX,
              showHorizontalCenter: isDraggingCaption && snappedY,
            ),
            PositionedDirectional(
              top: 10, start: 10, end: 10,
              child: w < 230
                  ? SingleChildScrollView(
                      scrollDirection: Axis.horizontal,
                      child: Row(mainAxisSize: MainAxisSize.min, children: <Widget>[
                        StageHudPill(label: resolutionLabel),
                        const SizedBox(width: 4),
                        modePill,
                      ]),
                    )
                  : Row(mainAxisAlignment: MainAxisAlignment.spaceBetween, children: <Widget>[
                      StageHudPill(label: resolutionLabel),
                      modePill,
                    ]),
            ),
            PositionedDirectional(
              bottom: 10, start: 10, end: 10,
              child: StageAudioColorStatusBadges(
                cleanAudioEnabled: cleanAudioEnabled,
                colorAdjustments: colorAdjustments,
                compareSplitEnabled: compareSplitEnabled,
                onToggleCompareSplit: onToggleCompareSplit,
              ),
            ),
            if (isCaptionsVisible)
              PositionedDirectional(
                start: 10, end: 10, top: overlayTop,
                child: Transform.translate(
                  offset: Offset(horizShift, 0),
                  child: ProStageCaptionOverlay(
                    selectedPreset: selectedPreset,
                    displayWords: displayWords,
                    activeEmoji: activeEmoji,
                    activePhraseIdx: activePhraseIdx,
                    emojiScale: emojiScale,
                    emojiLift: emojiLift,
                    isDragging: isDraggingCaption,
                    onPanStart: (_) => onStartCaptionDrag(),
                    onPanUpdate: (DragUpdateDetails d) => onUpdateCaptionDrag(d, Size(w, h)),
                    onPanEnd: (_) => onEndCaptionDrag(),
                    onPanCancel: onEndCaptionDrag,
                  ),
                ),
              ),
          ]);
        }),
      ),
    );
  }

  Widget _wrapColorGrade(Widget child) => StageColorCompareWipe(
        colorFilter: colorAdjustments.toColorFilter(),
        compareEnabled: compareSplitEnabled,
        splitFraction: compareSplitFraction,
        onSplitChanged: onCompareSplitChanged,
        child: child,
      );
}
