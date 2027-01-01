// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Creator NLE Keyboard Shortcut Engine, Hint Bar & '?' Overlay
// Module:      apps/capstudio_app/lib/features/studio/studio_shortcuts.dart
// Purpose:     Declarative Shortcuts/Actions host for Space, J/K/L shuttle,
//              Arrow/Shift+Arrow step, Cmd/Ctrl+Z/Y/S/F/E, S/X/I/O/Home/End/F,
//              modal-safe input guarding, compact hint bar, and '?' overlay.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; strictly <500 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';

part 'studio_shortcuts_overlay.dart';

class TogglePlayPauseIntent extends Intent { const TogglePlayPauseIntent(); }
class ShuttleReverseIntent extends Intent { const ShuttleReverseIntent(); }
class ShuttlePauseIntent extends Intent { const ShuttlePauseIntent(); }
class ShuttleForwardIntent extends Intent { const ShuttleForwardIntent(); }
class StepBackwardIntent extends Intent { const StepBackwardIntent(); }
class StepForwardIntent extends Intent { const StepForwardIntent(); }
class StepLargeBackwardIntent extends Intent { const StepLargeBackwardIntent(); }
class StepLargeForwardIntent extends Intent { const StepLargeForwardIntent(); }
class StudioUndoIntent extends Intent { const StudioUndoIntent(); }
class StudioRedoIntent extends Intent { const StudioRedoIntent(); }
class ZoomTimelineToFitIntent extends Intent { const ZoomTimelineToFitIntent(); }
class ZoomTimelineInIntent extends Intent { const ZoomTimelineInIntent(); }
class ZoomTimelineOutIntent extends Intent { const ZoomTimelineOutIntent(); }
class ToggleSnapIntent extends Intent { const ToggleSnapIntent(); }
class ToggleSafeZoneIntent extends Intent { const ToggleSafeZoneIntent(); }
class ToggleShortcutsOverlayIntent extends Intent { const ToggleShortcutsOverlayIntent(); }
class DismissShortcutsOverlayIntent extends Intent { const DismissShortcutsOverlayIntent(); }
class SaveProjectIntent extends Intent { const SaveProjectIntent(); }
class FindInStudioIntent extends Intent { const FindInStudioIntent(); }
class ExportProjectIntent extends Intent { const ExportProjectIntent(); }
class SplitAtPlayheadIntent extends Intent { const SplitAtPlayheadIntent(); }
class RippleDeleteIntent extends Intent { const RippleDeleteIntent(); }
class SetInPointIntent extends Intent { const SetInPointIntent(); }
class SetOutPointIntent extends Intent { const SetOutPointIntent(); }
class JumpStartIntent extends Intent { const JumpStartIntent(); }
class JumpEndIntent extends Intent { const JumpEndIntent(); }
class NudgeFrameBackwardIntent extends Intent { const NudgeFrameBackwardIntent(); } class NudgeFrameForwardIntent extends Intent { const NudgeFrameForwardIntent(); }
class JumpToInPointIntent extends Intent { const JumpToInPointIntent(); } class JumpToOutPointIntent extends Intent { const JumpToOutPointIntent(); }
class JumpPrevEditIntent extends Intent { const JumpPrevEditIntent(); }
class JumpNextEditIntent extends Intent { const JumpNextEditIntent(); }
class ToggleFullscreenIntent extends Intent { const ToggleFullscreenIntent(); }
class ToggleMuteIntent extends Intent { const ToggleMuteIntent(); }
class ClearRangeMarkersIntent extends Intent { const ClearRangeMarkersIntent(); }
class NudgeFiveFramesBackwardIntent extends Intent { const NudgeFiveFramesBackwardIntent(); }
class NudgeFiveFramesForwardIntent extends Intent { const NudgeFiveFramesForwardIntent(); }
class PlayInToOutIntent extends Intent { const PlayInToOutIntent(); }
class ToggleCaptionsVisibilityIntent extends Intent { const ToggleCaptionsVisibilityIntent(); }
class ToggleTimelineVisibilityIntent extends Intent { const ToggleTimelineVisibilityIntent(); }
class RippleTrimStartIntent extends Intent { const RippleTrimStartIntent(); }
class RippleTrimEndIntent extends Intent { const RippleTrimEndIntent(); }
class ToggleCleanAudioIntent extends Intent { const ToggleCleanAudioIntent(); }

/// Wraps the Pro Studio workspace with creator NLE keyboard shortcuts.
class StudioShortcutHost extends StatelessWidget {
  const StudioShortcutHost({
    super.key,
    required this.child,
    required this.focusNode,
    required this.onTogglePlayPause,
    required this.onShuttleReverse,
    required this.onShuttlePause,
    required this.onShuttleForward,
    required this.onStepBackward,
    required this.onStepForward,
    required this.onUndo,
    required this.onRedo,
    required this.onZoomTimelineToFit,
    required this.onToggleShortcutsOverlay,
    required this.onDismissShortcutsOverlay,
    required this.isShortcutsOverlayOpen,
    this.onSave,
    this.onFind,
    this.onExport,
    this.onSplitAtPlayhead,
    this.onRippleDelete,
    this.onSetInPoint,
    this.onSetOutPoint,
    this.onJumpStart,
    this.onJumpEnd,
    this.onNudgeFrameBackward, this.onNudgeFrameForward,
    this.onJumpToInPoint, this.onJumpToOutPoint,
    this.onJumpPrevEdit,
    this.onJumpNextEdit,
    this.onStepLarge,
    this.onToggleFullscreen,
    this.onZoomTimelineIn,
    this.onZoomTimelineOut,
    this.onToggleSnap,
    this.onToggleSafeZone,
    this.onToggleMute,
    this.onClearRangeMarkers,
    this.onNudgeFrameLarge,
    this.onPlayInToOut,
    this.onToggleCaptionsVisible,
    this.onToggleTimeline,
    this.onRippleTrimStart,
    this.onRippleTrimEnd,
    this.onToggleCleanAudio,
  });

  final Widget child;
  final FocusNode focusNode;
  final VoidCallback onTogglePlayPause;
  final VoidCallback onShuttleReverse;
  final VoidCallback onShuttlePause;
  final VoidCallback onShuttleForward;
  final VoidCallback onStepBackward;
  final VoidCallback onStepForward;
  final VoidCallback onUndo;
  final VoidCallback onRedo;
  final VoidCallback onZoomTimelineToFit;
  final VoidCallback onToggleShortcutsOverlay;
  final VoidCallback onDismissShortcutsOverlay;
  final bool isShortcutsOverlayOpen;
  final VoidCallback? onSave;
  final VoidCallback? onFind;
  final VoidCallback? onExport;
  final VoidCallback? onSplitAtPlayhead;
  final VoidCallback? onRippleDelete;
  final VoidCallback? onSetInPoint;
  final VoidCallback? onSetOutPoint;
  final VoidCallback? onJumpStart;
  final VoidCallback? onJumpEnd;
  final VoidCallback? onNudgeFrameBackward, onNudgeFrameForward, onJumpToInPoint, onJumpToOutPoint;
  final VoidCallback? onJumpPrevEdit;
  final VoidCallback? onJumpNextEdit;
  final ValueChanged<int>? onStepLarge;
  final VoidCallback? onToggleFullscreen;
  final VoidCallback? onZoomTimelineIn;
  final VoidCallback? onZoomTimelineOut;
  final VoidCallback? onToggleSnap;
  final VoidCallback? onToggleSafeZone;
  final VoidCallback? onToggleMute;
  final VoidCallback? onClearRangeMarkers;
  final ValueChanged<int>? onNudgeFrameLarge;
  final VoidCallback? onPlayInToOut;
  final VoidCallback? onToggleCaptionsVisible;
  final VoidCallback? onToggleTimeline;
  final VoidCallback? onRippleTrimStart;
  final VoidCallback? onRippleTrimEnd;
  final VoidCallback? onToggleCleanAudio;

  static bool _isTextInputFocused() {
    final BuildContext? ctx = FocusManager.instance.primaryFocus?.context;
    if (ctx == null) return false;
    if (ctx.widget is EditableText) return true;
    if (ctx.findAncestorWidgetOfExactType<EditableText>() != null) return true;
    if (ctx.findAncestorWidgetOfExactType<Dialog>() != null) return true;
    return ModalRoute.of(ctx) is PopupRoute<dynamic>;
  }

  static final Map<ShortcutActivator, Intent> _shortcutMap = <ShortcutActivator, Intent>{
    const SingleActivator(LogicalKeyboardKey.space, includeRepeats: false): const TogglePlayPauseIntent(),
    const SingleActivator(LogicalKeyboardKey.keyJ, includeRepeats: false): const ShuttleReverseIntent(),
    const SingleActivator(LogicalKeyboardKey.keyK, includeRepeats: false): const ShuttlePauseIntent(),
    const SingleActivator(LogicalKeyboardKey.keyL, includeRepeats: false): const ShuttleForwardIntent(),
    const SingleActivator(LogicalKeyboardKey.arrowLeft): const StepBackwardIntent(),
    const SingleActivator(LogicalKeyboardKey.arrowRight): const StepForwardIntent(),
    const SingleActivator(LogicalKeyboardKey.arrowLeft, shift: true): const StepLargeBackwardIntent(),
    const SingleActivator(LogicalKeyboardKey.arrowRight, shift: true): const StepLargeForwardIntent(),
    const SingleActivator(LogicalKeyboardKey.comma): const NudgeFrameBackwardIntent(),
    const SingleActivator(LogicalKeyboardKey.period): const NudgeFrameForwardIntent(),
    const SingleActivator(LogicalKeyboardKey.comma, shift: true): const NudgeFiveFramesBackwardIntent(),
    const SingleActivator(LogicalKeyboardKey.period, shift: true): const NudgeFiveFramesForwardIntent(),
    const SingleActivator(LogicalKeyboardKey.space, alt: true, shift: true, includeRepeats: false): const PlayInToOutIntent(),
    const SingleActivator(LogicalKeyboardKey.keyV, shift: true, includeRepeats: false): const ToggleCaptionsVisibilityIntent(),
    const SingleActivator(LogicalKeyboardKey.keyT, shift: true, includeRepeats: false): const ToggleTimelineVisibilityIntent(),
    const SingleActivator(LogicalKeyboardKey.keyS, shift: true, includeRepeats: false): const ToggleCleanAudioIntent(),
    const SingleActivator(LogicalKeyboardKey.keyI, shift: true, includeRepeats: false): const JumpToInPointIntent(),
    const SingleActivator(LogicalKeyboardKey.keyO, shift: true, includeRepeats: false): const JumpToOutPointIntent(),
    const SingleActivator(LogicalKeyboardKey.arrowUp): const JumpPrevEditIntent(),
    const SingleActivator(LogicalKeyboardKey.arrowDown): const JumpNextEditIntent(),
    const SingleActivator(LogicalKeyboardKey.keyZ, control: true, includeRepeats: false): const StudioUndoIntent(),
    const SingleActivator(LogicalKeyboardKey.keyZ, meta: true, includeRepeats: false): const StudioUndoIntent(),
    const SingleActivator(LogicalKeyboardKey.keyY, control: true, includeRepeats: false): const StudioRedoIntent(),
    const SingleActivator(LogicalKeyboardKey.keyY, meta: true, includeRepeats: false): const StudioRedoIntent(),
    const SingleActivator(LogicalKeyboardKey.keyZ, control: true, shift: true, includeRepeats: false): const StudioRedoIntent(),
    const SingleActivator(LogicalKeyboardKey.keyZ, meta: true, shift: true, includeRepeats: false): const StudioRedoIntent(),
    const SingleActivator(LogicalKeyboardKey.keyZ, shift: true, includeRepeats: false): const ZoomTimelineToFitIntent(),
    const SingleActivator(LogicalKeyboardKey.digit0, includeRepeats: false): const ZoomTimelineToFitIntent(),
    const SingleActivator(LogicalKeyboardKey.numpad0, includeRepeats: false): const ZoomTimelineToFitIntent(),
    const SingleActivator(LogicalKeyboardKey.equal): const ZoomTimelineInIntent(),
    const SingleActivator(LogicalKeyboardKey.equal, shift: true): const ZoomTimelineInIntent(),
    const SingleActivator(LogicalKeyboardKey.add): const ZoomTimelineInIntent(),
    const SingleActivator(LogicalKeyboardKey.numpadAdd): const ZoomTimelineInIntent(),
    const SingleActivator(LogicalKeyboardKey.minus): const ZoomTimelineOutIntent(),
    const SingleActivator(LogicalKeyboardKey.numpadSubtract): const ZoomTimelineOutIntent(),
    const SingleActivator(LogicalKeyboardKey.keyG, includeRepeats: false): const ToggleSnapIntent(),
    const SingleActivator(LogicalKeyboardKey.keyN, includeRepeats: false): const ToggleSnapIntent(),
    const SingleActivator(LogicalKeyboardKey.keyG, shift: true, includeRepeats: false): const ToggleSafeZoneIntent(),
    const SingleActivator(LogicalKeyboardKey.keyS, control: true, includeRepeats: false): const SaveProjectIntent(),
    const SingleActivator(LogicalKeyboardKey.keyS, meta: true, includeRepeats: false): const SaveProjectIntent(),
    const SingleActivator(LogicalKeyboardKey.keyF, control: true, includeRepeats: false): const FindInStudioIntent(),
    const SingleActivator(LogicalKeyboardKey.keyF, meta: true, includeRepeats: false): const FindInStudioIntent(),
    const SingleActivator(LogicalKeyboardKey.keyE, control: true, includeRepeats: false): const ExportProjectIntent(),
    const SingleActivator(LogicalKeyboardKey.keyE, meta: true, includeRepeats: false): const ExportProjectIntent(),
    const SingleActivator(LogicalKeyboardKey.keyS, includeRepeats: false): const SplitAtPlayheadIntent(),
    const SingleActivator(LogicalKeyboardKey.keyB, includeRepeats: false): const SplitAtPlayheadIntent(),
    const SingleActivator(LogicalKeyboardKey.keyC, includeRepeats: false): const SplitAtPlayheadIntent(),
    const SingleActivator(LogicalKeyboardKey.keyB, control: true, includeRepeats: false): const SplitAtPlayheadIntent(),
    const SingleActivator(LogicalKeyboardKey.keyB, meta: true, includeRepeats: false): const SplitAtPlayheadIntent(),
    const SingleActivator(LogicalKeyboardKey.keyK, control: true, includeRepeats: false): const SplitAtPlayheadIntent(),
    const SingleActivator(LogicalKeyboardKey.keyK, meta: true, includeRepeats: false): const SplitAtPlayheadIntent(),
    const SingleActivator(LogicalKeyboardKey.keyQ, includeRepeats: false): const RippleTrimStartIntent(),
    const SingleActivator(LogicalKeyboardKey.keyW, includeRepeats: false): const RippleTrimEndIntent(),
    const SingleActivator(LogicalKeyboardKey.keyX, includeRepeats: false): const RippleDeleteIntent(),
    const SingleActivator(LogicalKeyboardKey.delete, includeRepeats: false): const RippleDeleteIntent(),
    const SingleActivator(LogicalKeyboardKey.delete, shift: true, includeRepeats: false): const RippleDeleteIntent(),
    const SingleActivator(LogicalKeyboardKey.backspace, includeRepeats: false): const RippleDeleteIntent(),
    const SingleActivator(LogicalKeyboardKey.keyI, includeRepeats: false): const SetInPointIntent(),
    const SingleActivator(LogicalKeyboardKey.bracketLeft, includeRepeats: false): const SetInPointIntent(),
    const SingleActivator(LogicalKeyboardKey.keyO, includeRepeats: false): const SetOutPointIntent(),
    const SingleActivator(LogicalKeyboardKey.bracketRight, includeRepeats: false): const SetOutPointIntent(),
    const SingleActivator(LogicalKeyboardKey.home, includeRepeats: false): const JumpStartIntent(),
    const SingleActivator(LogicalKeyboardKey.end, includeRepeats: false): const JumpEndIntent(),
    const SingleActivator(LogicalKeyboardKey.keyF, includeRepeats: false): const ToggleFullscreenIntent(),
    const SingleActivator(LogicalKeyboardKey.keyM, includeRepeats: false): const ToggleMuteIntent(),
    const SingleActivator(LogicalKeyboardKey.keyX, alt: true, includeRepeats: false): const ClearRangeMarkersIntent(),
    const SingleActivator(LogicalKeyboardKey.keyX, shift: true, includeRepeats: false): const ClearRangeMarkersIntent(),
    const SingleActivator(LogicalKeyboardKey.slash, shift: true, includeRepeats: false): const ToggleShortcutsOverlayIntent(),
    const SingleActivator(LogicalKeyboardKey.question, includeRepeats: false): const ToggleShortcutsOverlayIntent(),
    const SingleActivator(LogicalKeyboardKey.question, shift: true, includeRepeats: false): const ToggleShortcutsOverlayIntent(),
    const SingleActivator(LogicalKeyboardKey.escape, includeRepeats: false): const DismissShortcutsOverlayIntent(),
  };

  Action<T> _guarded<T extends Intent>(VoidCallback? callback, {bool allowInText = false, bool allowWhenOverlayOpen = false}) =>
      _GuardedStudioAction<T>(
        callback: callback,
        canRun: () => callback != null && (allowWhenOverlayOpen || !isShortcutsOverlayOpen) && (allowInText || !_isTextInputFocused()),
      );

  @override
  Widget build(BuildContext context) {
    return Shortcuts(
      shortcuts: _shortcutMap,
      child: Actions(
        actions: <Type, Action<Intent>>{
          TogglePlayPauseIntent: _guarded<TogglePlayPauseIntent>(onTogglePlayPause),
          ShuttleReverseIntent: _guarded<ShuttleReverseIntent>(onShuttleReverse),
          ShuttlePauseIntent: _guarded<ShuttlePauseIntent>(onShuttlePause),
          ShuttleForwardIntent: _guarded<ShuttleForwardIntent>(onShuttleForward),
          StepBackwardIntent: _guarded<StepBackwardIntent>(onStepBackward),
          StepForwardIntent: _guarded<StepForwardIntent>(onStepForward),
          StepLargeBackwardIntent: _guarded<StepLargeBackwardIntent>(onStepLarge == null ? null : () => onStepLarge!(-1)),
          StepLargeForwardIntent: _guarded<StepLargeForwardIntent>(onStepLarge == null ? null : () => onStepLarge!(1)),
          StudioUndoIntent: _guarded<StudioUndoIntent>(onUndo),
          StudioRedoIntent: _guarded<StudioRedoIntent>(onRedo),
          ZoomTimelineToFitIntent: _guarded<ZoomTimelineToFitIntent>(onZoomTimelineToFit),
          ZoomTimelineInIntent: _guarded<ZoomTimelineInIntent>(onZoomTimelineIn),
          ZoomTimelineOutIntent: _guarded<ZoomTimelineOutIntent>(onZoomTimelineOut),
          ToggleSnapIntent: _guarded<ToggleSnapIntent>(onToggleSnap),
          ToggleSafeZoneIntent: _guarded<ToggleSafeZoneIntent>(onToggleSafeZone),
          SaveProjectIntent: _guarded<SaveProjectIntent>(onSave),
          FindInStudioIntent: _guarded<FindInStudioIntent>(onFind),
          ExportProjectIntent: _guarded<ExportProjectIntent>(onExport),
          SplitAtPlayheadIntent: _guarded<SplitAtPlayheadIntent>(onSplitAtPlayhead),
          RippleDeleteIntent: _guarded<RippleDeleteIntent>(onRippleDelete),
          SetInPointIntent: _guarded<SetInPointIntent>(onSetInPoint),
          SetOutPointIntent: _guarded<SetOutPointIntent>(onSetOutPoint),
          JumpStartIntent: _guarded<JumpStartIntent>(onJumpStart),
          JumpEndIntent: _guarded<JumpEndIntent>(onJumpEnd),
          NudgeFrameBackwardIntent: _guarded<NudgeFrameBackwardIntent>(onNudgeFrameBackward),
          NudgeFrameForwardIntent: _guarded<NudgeFrameForwardIntent>(onNudgeFrameForward),
          JumpToInPointIntent: _guarded<JumpToInPointIntent>(onJumpToInPoint),
          JumpToOutPointIntent: _guarded<JumpToOutPointIntent>(onJumpToOutPoint),
          JumpPrevEditIntent: _guarded<JumpPrevEditIntent>(onJumpPrevEdit),
          JumpNextEditIntent: _guarded<JumpNextEditIntent>(onJumpNextEdit),
          ToggleFullscreenIntent: _guarded<ToggleFullscreenIntent>(onToggleFullscreen),
          ToggleMuteIntent: _guarded<ToggleMuteIntent>(onToggleMute),
          ClearRangeMarkersIntent: _guarded<ClearRangeMarkersIntent>(onClearRangeMarkers),
          NudgeFiveFramesBackwardIntent: _guarded<NudgeFiveFramesBackwardIntent>(onNudgeFrameLarge == null ? null : () => onNudgeFrameLarge!(-1)),
          NudgeFiveFramesForwardIntent: _guarded<NudgeFiveFramesForwardIntent>(onNudgeFrameLarge == null ? null : () => onNudgeFrameLarge!(1)),
          PlayInToOutIntent: _guarded<PlayInToOutIntent>(onPlayInToOut),
          ToggleCaptionsVisibilityIntent: _guarded<ToggleCaptionsVisibilityIntent>(onToggleCaptionsVisible),
          ToggleTimelineVisibilityIntent: _guarded<ToggleTimelineVisibilityIntent>(onToggleTimeline),
          RippleTrimStartIntent: _guarded<RippleTrimStartIntent>(onRippleTrimStart),
          RippleTrimEndIntent: _guarded<RippleTrimEndIntent>(onRippleTrimEnd),
          ToggleCleanAudioIntent: _guarded<ToggleCleanAudioIntent>(onToggleCleanAudio),
          ToggleShortcutsOverlayIntent: _guarded<ToggleShortcutsOverlayIntent>(onToggleShortcutsOverlay, allowWhenOverlayOpen: true),
          DismissShortcutsOverlayIntent: CallbackAction<DismissShortcutsOverlayIntent>(onInvoke: (_) {
            if (!_isTextInputFocused()) onDismissShortcutsOverlay();
            return null;
          }),
        },
        child: Focus(focusNode: focusNode, autofocus: true, child: child),
      ),
    );
  }
}

/// Returns `'⌘'` on Apple platforms and `'Ctrl+'` on Linux/Windows/Android/Web.
String studioPrimaryModLabel(BuildContext context) {
  final TargetPlatform p = Theme.of(context).platform;
  return (p == TargetPlatform.macOS || p == TargetPlatform.iOS) ? '⌘' : 'Ctrl+';
}

/// Compact Liquid Glass status strip displaying Saved/Unsaved state and NLE shortcut hints.
class StudioShortcutHintBar extends StatelessWidget {
  const StudioShortcutHintBar({super.key, this.isUnsaved = false, this.onOpenShortcuts});

  final bool isUnsaved;
  final VoidCallback? onOpenShortcuts;

  @override
  Widget build(BuildContext context) {
    final String mod = studioPrimaryModLabel(context);
    final List<({String keys, String label})> topHints = <({String keys, String label})>[
      (keys: 'Space', label: 'Play'),
      (keys: 'S', label: 'Split'),
      (keys: 'X', label: 'Ripple'),
      (keys: 'I/O', label: 'In/Out'),
      (keys: '${mod}S', label: 'Save'),
      (keys: '${mod}E', label: 'Export'),
      (keys: 'F', label: 'Full'),
    ];
    final StudioGlassTheme glass = StudioGlassTheme.of(context);
    final Color statusColor = adaptiveAccentInk(
      context,
      isUnsaved ? StudioTokens.accentAmber : StudioTokens.accentMint,
    );
    return Container(
      key: const ValueKey<String>('studio_shortcut_hint_bar'),
      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
      decoration: BoxDecoration(
        color: glass.cardSurface,
        borderRadius: BorderRadius.circular(12),
        border: Border.all(color: glass.borderGlass, width: 0.85),
      ),
      child: SingleChildScrollView(
        scrollDirection: Axis.horizontal,
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: <Widget>[
            Container(
              key: const ValueKey<String>('studio_save_status_dot'),
              width: 7,
              height: 7,
              decoration: BoxDecoration(
                color: statusColor,
                shape: BoxShape.circle,
                boxShadow: <BoxShadow>[BoxShadow(color: statusColor.withValues(alpha: 0.45), blurRadius: 6)],
              ),
            ),
            const SizedBox(width: 6),
            Text(
              isUnsaved ? 'Unsaved' : 'Saved',
              style: TextStyle(color: statusColor, fontSize: 10.5, fontWeight: FontWeight.w700),
            ),
            const SizedBox(width: 10),
            for (final ({String keys, String label}) hint in topHints) ...<Widget>[
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 5, vertical: 1.5),
                decoration: BoxDecoration(
                  color: glass.elevatedSurface,
                  borderRadius: BorderRadius.circular(5),
                  border: Border.all(color: glass.borderSpecular, width: 0.6),
                ),
                child: Text(
                  hint.keys,
                  style: TextStyle(color: glass.textPrimary, fontSize: 9.5, fontWeight: FontWeight.w700),
                ),
              ),
              const SizedBox(width: 4),
              Text(
                hint.label,
                style: TextStyle(color: glass.textSecondary, fontSize: 10, fontWeight: FontWeight.w500),
              ),
              const SizedBox(width: 8),
            ],
            if (onOpenShortcuts != null)
              StudioGlassActionChip(
                key: const ValueKey<String>('studio_hint_bar_help_btn'),
                icon: Icons.keyboard_rounded,
                label: '?',
                tooltip: 'Keyboard Shortcuts (?)',
                onTap: onOpenShortcuts,
              ),
          ],
        ),
      ),
    );
  }
}


class _GuardedStudioAction<T extends Intent> extends Action<T> {
  _GuardedStudioAction({required this.callback, required this.canRun});

  final VoidCallback? callback;
  final bool Function() canRun;

  @override
  bool isEnabled(T intent) => canRun();

  @override
  Object? invoke(T intent) {
    if (!canRun()) return null;
    callback?.call();
    return null;
  }
}
