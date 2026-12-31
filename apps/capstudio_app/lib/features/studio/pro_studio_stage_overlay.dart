// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Preview Stage Header, HUD Pills, Ambient Orbs & Caption Overlay
// Module:      apps/capstudio_app/lib/features/studio/pro_studio_stage_overlay.dart
// Purpose:     Presentational overlay and header widgets extracted from
//              pro_studio_stage.dart to keep stage modules strictly < 450 LOC.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; strictly < 450 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';
import 'caption_style_cards.dart';
import 'pro_studio_stage.dart';
import 'safe_zone_overlay.dart';

/// Top header bar for the preview stage with preset badge, aspect switcher,
/// and optional safe-zone platform selector.
class ProStageHeaderBar extends StatelessWidget {
  const ProStageHeaderBar({
    super.key,
    required this.selectedPreset,
    required this.aspectRatio,
    required this.activeSafeZone,
    required this.onSelectAspectRatio,
    this.onToggleSafeZone,
    this.onSelectSafeZonePlatform,
    this.floatingToolsRow,
  });

  final ProCaptionStylePreset selectedPreset;
  final StudioAspectRatio aspectRatio;
  final SafeZonePlatform activeSafeZone;
  final ValueChanged<StudioAspectRatio> onSelectAspectRatio;
  final VoidCallback? onToggleSafeZone;
  final ValueChanged<SafeZonePlatform>? onSelectSafeZonePlatform;
  final Widget? floatingToolsRow;

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(builder: (BuildContext _, BoxConstraints c) {
      final bool tight = c.maxWidth < 460;
      final Widget segmented = StudioSegmentedControl<StudioAspectRatio>(
        compact: true,
        selected: aspectRatio,
        onChanged: onSelectAspectRatio,
        items: StudioAspectRatio.values
            .map((StudioAspectRatio r) => StudioSegmentItem<StudioAspectRatio>(value: r, label: r.label))
            .toList(growable: false),
      );
      if (c.maxWidth < 340) {
        return SingleChildScrollView(
          scrollDirection: Axis.horizontal,
          child: Row(mainAxisSize: MainAxisSize.min, children: <Widget>[
            StudioBadgePill(label: selectedPreset.name, accent: StudioTokens.accentCyan, icon: Icons.subtitles_outlined),
            const SizedBox(width: 6),
            segmented,
            const SizedBox(width: 6),
            SafeZoneSelectorButton(
              activeZone: activeSafeZone,
              onSelectPlatform: onSelectSafeZonePlatform,
              onToggleFallback: onToggleSafeZone,
            ),
          ]),
        );
      }
      final Widget mainRow = Row(children: <Widget>[
        Flexible(
          child: StudioBadgePill(
            label: selectedPreset.name,
            accent: StudioTokens.accentCyan,
            icon: Icons.subtitles_outlined,
          ),
        ),
        if (!tight && selectedPreset.hasSfx) ...<Widget>[
          const SizedBox(width: 6),
          const StudioBadgePill(label: 'Auto-SFX', accent: StudioTokens.accentViolet, icon: Icons.graphic_eq_rounded),
        ],
        const Spacer(),
        segmented,
        const SizedBox(width: 6),
        SafeZoneSelectorButton(
          activeZone: activeSafeZone,
          onSelectPlatform: onSelectSafeZonePlatform,
          onToggleFallback: onToggleSafeZone,
        ),
      ]);
      if (floatingToolsRow == null) return mainRow;
      final Widget tools = tight
          ? SingleChildScrollView(scrollDirection: Axis.horizontal, child: floatingToolsRow!)
          : floatingToolsRow!;
      return Column(
        mainAxisSize: MainAxisSize.min,
        children: <Widget>[mainRow, const SizedBox(height: 6), tools],
      );
    });
  }
}

/// Interactive draggable karaoke caption overlay rendered inside the preview frame.
class ProStageCaptionOverlay extends StatelessWidget {
  const ProStageCaptionOverlay({
    super.key,
    required this.selectedPreset,
    required this.displayWords,
    required this.activeEmoji,
    required this.activePhraseIdx,
    required this.emojiScale,
    required this.emojiLift,
    required this.isDragging,
    required this.onPanStart,
    required this.onPanUpdate,
    required this.onPanEnd,
    required this.onPanCancel,
  });

  final ProCaptionStylePreset selectedPreset;
  final List<String> displayWords;
  final String activeEmoji;
  final int activePhraseIdx;
  final double emojiScale;
  final double emojiLift;
  final bool isDragging;
  final GestureDragStartCallback onPanStart;
  final GestureDragUpdateCallback onPanUpdate;
  final GestureDragEndCallback onPanEnd;
  final GestureDragCancelCallback onPanCancel;

  @override
  Widget build(BuildContext context) {
    return Semantics(
      label: 'Caption overlay position',
      hint: 'Drag to reposition captions on stage',
      child: Tooltip(
        message: 'Drag to reposition captions',
        child: GestureDetector(
          key: const ValueKey<String>('stage_caption_drag_target'),
          behavior: HitTestBehavior.opaque,
          onPanStart: onPanStart,
      onPanUpdate: onPanUpdate,
      onPanEnd: onPanEnd,
      onPanCancel: onPanCancel,
      child: AnimatedContainer(
        duration: const Duration(milliseconds: 120),
        padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 6),
        decoration: BoxDecoration(
          color: isDragging ? Colors.white.withValues(alpha: 0.08) : Colors.transparent,
          borderRadius: BorderRadius.circular(14),
          border: Border.all(
            color: isDragging ? StudioTokens.accentCyan.withValues(alpha: 0.7) : Colors.transparent,
            width: 0.9,
          ),
        ),
        child: Column(mainAxisSize: MainAxisSize.min, children: <Widget>[
          Transform.translate(
            offset: Offset(0, emojiLift),
            child: Transform.scale(
              scale: emojiScale,
              child: activeEmoji.isNotEmpty
                  ? Text(
                      activeEmoji,
                      key: const ValueKey<String>('stage_active_emoji'),
                      style: const TextStyle(fontSize: 22),
                    )
                  : Container(
                      padding: const EdgeInsets.all(5),
                      decoration: BoxDecoration(color: Colors.white.withValues(alpha: 0.1), shape: BoxShape.circle),
                      child: const Icon(Icons.auto_awesome_rounded, size: 13, color: StudioTokens.accentAmber),
                    ),
            ),
          ),
          const SizedBox(height: 6),
          LiveStyledCaptionText(
            preset: selectedPreset,
            words: displayWords,
            activeIndex: activePhraseIdx,
            fontSize: 16,
          ),
        ]),
      ),
    ),
    ),
    );
  }
}

/// Decorative radial gradient orb used in the fallback preview canvas backdrop.
class StageAmbientOrb extends StatelessWidget {
  const StageAmbientOrb({
    super.key,
    this.top,
    this.right,
    this.bottom,
    this.left,
    required this.size,
    required this.color,
  });

  final double? top;
  final double? right;
  final double? bottom;
  final double? left;
  final double size;
  final Color color;

  @override
  Widget build(BuildContext context) {
    return PositionedDirectional(
      top: top,
      end: right,
      bottom: bottom,
      start: left,
      child: Container(
        width: size,
        height: size,
        decoration: BoxDecoration(
          shape: BoxShape.circle,
          gradient: RadialGradient(colors: <Color>[color, Colors.transparent]),
        ),
      ),
    );
  }
}

/// Compact pill badge overlaid in the preview canvas HUD corners.
class StageHudPill extends StatelessWidget {
  const StageHudPill({
    super.key,
    required this.label,
    this.dotColor,
  });

  final String label;
  final Color? dotColor;

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 3),
      decoration: BoxDecoration(
        color: Colors.black.withValues(alpha: 0.52),
        borderRadius: BorderRadius.circular(999),
        border: Border.all(color: StudioTokens.borderGlass, width: 0.7),
      ),
      child: Row(mainAxisSize: MainAxisSize.min, children: <Widget>[
        if (dotColor != null) ...<Widget>[
          Container(width: 5, height: 5, decoration: BoxDecoration(color: dotColor, shape: BoxShape.circle)),
          const SizedBox(width: 4),
        ],
        Flexible(
          child: Text(
            label,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: const TextStyle(
              color: StudioTokens.textSecondary,
              fontSize: 9.5,
              fontWeight: FontWeight.w600,
              letterSpacing: 0.3,
            ),
          ),
        ),
      ]),
    );
  }
}
