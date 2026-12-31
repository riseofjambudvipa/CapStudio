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

  static bool _isTextInputFocused() {
    final BuildContext? ctx = FocusManager.instance.primaryFocus?.context;
    if (ctx == null) return false;
    if (ctx.widget is EditableText) return true;
    if (ctx.findAncestorWidgetOfExactType<EditableText>() != null) return true;
    if (ctx.findAncestorWidgetOfExactType<Dialog>() != null) return true;
    return ModalRoute.of(ctx) is PopupRoute<dynamic>;
  }

  static final Map<ShortcutActivator, Intent> _shortcutMap = <ShortcutActivator, Intent>{
    const SingleActivator(LogicalKeyboardKey.space): const TogglePlayPauseIntent(),
    const SingleActivator(LogicalKeyboardKey.keyJ): const ShuttleReverseIntent(),
    const SingleActivator(LogicalKeyboardKey.keyK): const ShuttlePauseIntent(),
    const SingleActivator(LogicalKeyboardKey.keyL): const ShuttleForwardIntent(),
    const SingleActivator(LogicalKeyboardKey.arrowLeft): const StepBackwardIntent(),
    const SingleActivator(LogicalKeyboardKey.arrowRight): const StepForwardIntent(),
    const SingleActivator(LogicalKeyboardKey.arrowLeft, shift: true): const StepLargeBackwardIntent(),
    const SingleActivator(LogicalKeyboardKey.arrowRight, shift: true): const StepLargeForwardIntent(),
    const SingleActivator(LogicalKeyboardKey.comma): const NudgeFrameBackwardIntent(),
    const SingleActivator(LogicalKeyboardKey.period): const NudgeFrameForwardIntent(),
    const SingleActivator(LogicalKeyboardKey.keyI, shift: true): const JumpToInPointIntent(),
    const SingleActivator(LogicalKeyboardKey.keyO, shift: true): const JumpToOutPointIntent(),
    const SingleActivator(LogicalKeyboardKey.arrowUp): const JumpPrevEditIntent(),
    const SingleActivator(LogicalKeyboardKey.arrowDown): const JumpNextEditIntent(),
    const SingleActivator(LogicalKeyboardKey.keyZ, control: true): const StudioUndoIntent(),
    const SingleActivator(LogicalKeyboardKey.keyZ, meta: true): const StudioUndoIntent(),
    const SingleActivator(LogicalKeyboardKey.keyY, control: true): const StudioRedoIntent(),
    const SingleActivator(LogicalKeyboardKey.keyY, meta: true): const StudioRedoIntent(),
    const SingleActivator(LogicalKeyboardKey.keyZ, control: true, shift: true): const StudioRedoIntent(),
    const SingleActivator(LogicalKeyboardKey.keyZ, meta: true, shift: true): const StudioRedoIntent(),
    const SingleActivator(LogicalKeyboardKey.keyZ, shift: true): const ZoomTimelineToFitIntent(),
    const SingleActivator(LogicalKeyboardKey.digit0): const ZoomTimelineToFitIntent(),
    const SingleActivator(LogicalKeyboardKey.numpad0): const ZoomTimelineToFitIntent(),
    const SingleActivator(LogicalKeyboardKey.equal): const ZoomTimelineInIntent(),
    const SingleActivator(LogicalKeyboardKey.equal, shift: true): const ZoomTimelineInIntent(),
    const SingleActivator(LogicalKeyboardKey.add): const ZoomTimelineInIntent(),
    const SingleActivator(LogicalKeyboardKey.numpadAdd): const ZoomTimelineInIntent(),
    const SingleActivator(LogicalKeyboardKey.minus): const ZoomTimelineOutIntent(),
    const SingleActivator(LogicalKeyboardKey.numpadSubtract): const ZoomTimelineOutIntent(),
    const SingleActivator(LogicalKeyboardKey.keyG): const ToggleSnapIntent(),
    const SingleActivator(LogicalKeyboardKey.keyN): const ToggleSnapIntent(),
    const SingleActivator(LogicalKeyboardKey.keyG, shift: true): const ToggleSafeZoneIntent(),
    const SingleActivator(LogicalKeyboardKey.keyS, control: true): const SaveProjectIntent(),
    const SingleActivator(LogicalKeyboardKey.keyS, meta: true): const SaveProjectIntent(),
    const SingleActivator(LogicalKeyboardKey.keyF, control: true): const FindInStudioIntent(),
    const SingleActivator(LogicalKeyboardKey.keyF, meta: true): const FindInStudioIntent(),
    const SingleActivator(LogicalKeyboardKey.keyE, control: true): const ExportProjectIntent(),
    const SingleActivator(LogicalKeyboardKey.keyE, meta: true): const ExportProjectIntent(),
    const SingleActivator(LogicalKeyboardKey.keyS): const SplitAtPlayheadIntent(),
    const SingleActivator(LogicalKeyboardKey.keyB): const SplitAtPlayheadIntent(),
    const SingleActivator(LogicalKeyboardKey.keyC): const SplitAtPlayheadIntent(),
    const SingleActivator(LogicalKeyboardKey.keyX): const RippleDeleteIntent(),
    const SingleActivator(LogicalKeyboardKey.delete): const RippleDeleteIntent(),
    const SingleActivator(LogicalKeyboardKey.delete, shift: true): const RippleDeleteIntent(),
    const SingleActivator(LogicalKeyboardKey.backspace): const RippleDeleteIntent(),
    const SingleActivator(LogicalKeyboardKey.keyI): const SetInPointIntent(),
    const SingleActivator(LogicalKeyboardKey.bracketLeft): const SetInPointIntent(),
    const SingleActivator(LogicalKeyboardKey.keyO): const SetOutPointIntent(),
    const SingleActivator(LogicalKeyboardKey.bracketRight): const SetOutPointIntent(),
    const SingleActivator(LogicalKeyboardKey.home): const JumpStartIntent(),
    const SingleActivator(LogicalKeyboardKey.end): const JumpEndIntent(),
    const SingleActivator(LogicalKeyboardKey.keyF): const ToggleFullscreenIntent(),
    const SingleActivator(LogicalKeyboardKey.keyM): const ToggleMuteIntent(),
    const SingleActivator(LogicalKeyboardKey.keyX, alt: true): const ClearRangeMarkersIntent(),
    const SingleActivator(LogicalKeyboardKey.keyX, shift: true): const ClearRangeMarkersIntent(),
    const SingleActivator(LogicalKeyboardKey.slash, shift: true): const ToggleShortcutsOverlayIntent(),
    const SingleActivator(LogicalKeyboardKey.question): const ToggleShortcutsOverlayIntent(),
    const SingleActivator(LogicalKeyboardKey.question, shift: true): const ToggleShortcutsOverlayIntent(),
    const SingleActivator(LogicalKeyboardKey.escape): const DismissShortcutsOverlayIntent(),
  };

  CallbackAction<T> _guarded<T extends Intent>(VoidCallback? callback, {bool allowInText = false, bool allowWhenOverlayOpen = false}) =>
      CallbackAction<T>(onInvoke: (T _) {
        if (callback == null || (!allowWhenOverlayOpen && isShortcutsOverlayOpen) || (!allowInText && _isTextInputFocused())) return null;
        callback();
        return null;
      });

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
    final Color statusColor = isUnsaved ? StudioTokens.accentAmber : StudioTokens.accentMint;
    return Container(
      key: const ValueKey<String>('studio_shortcut_hint_bar'),
      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
      decoration: BoxDecoration(
        color: StudioTokens.bgWindow,
        borderRadius: BorderRadius.circular(12),
        border: Border.all(color: StudioTokens.borderGlass, width: 0.85),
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
                boxShadow: <BoxShadow>[BoxShadow(color: statusColor.withValues(alpha: 0.55), blurRadius: 6)],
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
                  color: Colors.white.withValues(alpha: 0.08),
                  borderRadius: BorderRadius.circular(5),
                  border: Border.all(color: StudioTokens.borderSpecular, width: 0.6),
                ),
                child: Text(
                  hint.keys,
                  style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 9.5, fontWeight: FontWeight.w700),
                ),
              ),
              const SizedBox(width: 4),
              Text(
                hint.label,
                style: const TextStyle(color: StudioTokens.textMuted, fontSize: 10, fontWeight: FontWeight.w500),
              ),
              const SizedBox(width: 8),
            ],
            if (onOpenShortcuts != null)
              StudioGlassActionChip(
                key: const ValueKey<String>('studio_hint_bar_help_btn'),
                icon: Icons.keyboard_rounded,
                label: '?',
                onTap: onOpenShortcuts,
              ),
          ],
        ),
      ),
    );
  }
}

class _ShortcutEntry {
  const _ShortcutEntry(this.keys, this.description);
  final String keys;
  final String description;
}

/// Clean Liquid Glass modal cheat-sheet listing all Pro Studio shortcuts.
class StudioShortcutsOverlay extends StatelessWidget {
  const StudioShortcutsOverlay({super.key, required this.onClose});

  final VoidCallback onClose;

  static const List<({String title, List<_ShortcutEntry> items})> _sections =
      <({String title, List<_ShortcutEntry> items})>[
    (
      title: 'Playback & Shuttle',
      items: <_ShortcutEntry>[
        _ShortcutEntry('Space', 'Play / Pause'),
        _ShortcutEntry('J / K / L', 'Shuttle Reverse / Pause / Forward'),
        _ShortcutEntry(', / .  |  ← / →', 'Nudge ±1f (17ms) / Step ±100ms'),
        _ShortcutEntry('Shift + ← / →', 'Large Step ±1000ms'),
        _ShortcutEntry('↑ / ↓', 'Prev / Next Edit Point'),
        _ShortcutEntry('Home / End', 'Jump to Start / End'),
        _ShortcutEntry('M', 'Mute / Unmute Preview'),
        _ShortcutEntry('F', 'Toggle Fullscreen Preview'),
      ],
    ),
    (
      title: 'Editing & Timeline',
      items: <_ShortcutEntry>[
        _ShortcutEntry('S / B / C', 'Split / Blade at Playhead'),
        _ShortcutEntry('X / Del / Shift+Del / Backspace', 'Ripple Delete'),
        _ShortcutEntry('I / [ / O / ] / Shift+I/O / Shift+X', 'Set / Jump / Clear In-Out'),
        _ShortcutEntry('⌘/Ctrl + Z / ⌘/Ctrl+Shift+Z / ⌘/Ctrl+Y', 'Undo / Redo'),
        _ShortcutEntry('= / + / - / 0 / Shift+Z', 'Zoom In / Out / Fit'),
        _ShortcutEntry('G / N / Shift+G', 'Toggle Snap / Safe Zone'),
      ],
    ),
    (
      title: 'Project & Export',
      items: <_ShortcutEntry>[
        _ShortcutEntry('⌘/Ctrl + S', 'Save Project'),
        _ShortcutEntry('⌘/Ctrl + F', 'Find in Transcript'),
        _ShortcutEntry('⌘/Ctrl + E', 'Open Export Studio'),
        _ShortcutEntry('? / Esc', 'Shortcuts / Close / Exit Fullscreen'),
      ],
    ),
  ];

  @override
  Widget build(BuildContext context) {
    return Positioned.fill(
      key: const ValueKey<String>('studio_shortcuts_overlay'),
      child: Semantics(
        scopesRoute: true,
        explicitChildNodes: true,
        namesRoute: true,
        label: 'Keyboard Shortcuts',
        child: FocusScope(
          autofocus: true,
          child: GestureDetector(
            onTap: onClose,
            child: Container(
              color: Colors.black.withValues(alpha: 0.56),
              alignment: Alignment.center,
              padding: const EdgeInsets.all(12),
              child: GestureDetector(
                onTap: () {},
                child: ConstrainedBox(
              constraints: const BoxConstraints(maxWidth: 520, maxHeight: 480),
              child: StudioGlassPanel(
                radius: 20,
                padding: const EdgeInsets.all(14),
                color: StudioTokens.bgWindow,
                borderColor: StudioTokens.borderSpecular,
                glow: true,
                child: SingleChildScrollView(
                  child: Column(
                    mainAxisSize: MainAxisSize.min,
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: <Widget>[
                      Row(
                        children: <Widget>[
                          const Icon(Icons.keyboard_rounded, size: 17, color: StudioTokens.accentCyan),
                          const SizedBox(width: 8),
                          const Expanded(
                            child: Text(
                              'Keyboard Shortcuts',
                              maxLines: 1,
                              overflow: TextOverflow.ellipsis,
                              style: TextStyle(color: StudioTokens.textPrimary, fontSize: 14, fontWeight: FontWeight.w700),
                            ),
                          ),
                          StudioGlassActionChip(
                            key: const ValueKey<String>('studio_shortcuts_close_btn'),
                            icon: Icons.close_rounded,
                            tooltip: 'Close Shortcuts',
                            onTap: onClose,
                          ),
                        ],
                      ),
                      const SizedBox(height: 10),
                      for (final ({String title, List<_ShortcutEntry> items}) sec in _sections) ...<Widget>[
                        Padding(
                          padding: const EdgeInsets.only(top: 6, bottom: 4),
                          child: Text(sec.title.toUpperCase(), maxLines: 1, overflow: TextOverflow.ellipsis,
                              style: const TextStyle(color: StudioTokens.accentCyan, fontSize: 10, fontWeight: FontWeight.w700, letterSpacing: 0.8)),
                        ),
                        for (final _ShortcutEntry item in sec.items)
                          Padding(
                            padding: const EdgeInsets.symmetric(vertical: 3),
                            child: Wrap(
                              alignment: WrapAlignment.spaceBetween,
                              crossAxisAlignment: WrapCrossAlignment.center,
                              spacing: 8,
                              runSpacing: 4,
                              children: <Widget>[
                                Text(
                                  item.description,
                                  style: const TextStyle(color: StudioTokens.textSecondary, fontSize: 11.5, fontWeight: FontWeight.w500),
                                ),
                                Container(
                                  padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 2.5),
                                  decoration: BoxDecoration(
                                    color: Colors.white.withValues(alpha: 0.08),
                                    borderRadius: BorderRadius.circular(7),
                                    border: Border.all(color: StudioTokens.borderSpecular, width: 0.8),
                                  ),
                                  child: Text(item.keys,
                                      style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 10, fontWeight: FontWeight.w600, fontFeatures: <FontFeature>[FontFeature.tabularFigures()])),
                                ),
                              ],
                            ),
                          ),
                      ],
                    ],
                  ),
                ),
              ),
            ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}
