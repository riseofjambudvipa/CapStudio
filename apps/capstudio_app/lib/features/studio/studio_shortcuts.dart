// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Desktop NLE Keyboard Shortcut Engine & Liquid Glass '?' Overlay
// Module:      apps/capstudio_app/lib/features/studio/studio_shortcuts.dart
// Purpose:     Declarative Shortcuts/Actions host for Space, J/K/L shuttle,
//              Arrow step, Cmd/Ctrl+Z/Y Undo/Redo, Shift+Z timeline fit, and
//              '?' Liquid Glass keyboard shortcuts cheat-sheet modal.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; strictly <500 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';

class TogglePlayPauseIntent extends Intent {
  const TogglePlayPauseIntent();
}

class ShuttleReverseIntent extends Intent {
  const ShuttleReverseIntent();
}

class ShuttlePauseIntent extends Intent {
  const ShuttlePauseIntent();
}

class ShuttleForwardIntent extends Intent {
  const ShuttleForwardIntent();
}

class StepBackwardIntent extends Intent {
  const StepBackwardIntent();
}

class StepForwardIntent extends Intent {
  const StepForwardIntent();
}

class StudioUndoIntent extends Intent {
  const StudioUndoIntent();
}

class StudioRedoIntent extends Intent {
  const StudioRedoIntent();
}

class ZoomTimelineToFitIntent extends Intent {
  const ZoomTimelineToFitIntent();
}

class ToggleShortcutsOverlayIntent extends Intent {
  const ToggleShortcutsOverlayIntent();
}

class DismissShortcutsOverlayIntent extends Intent {
  const DismissShortcutsOverlayIntent();
}

/// Wraps the Pro Studio workspace with desktop NLE keyboard shortcuts.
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

  static bool _isTextInputFocused() {
    final BuildContext? ctx = FocusManager.instance.primaryFocus?.context;
    return ctx?.widget is EditableText;
  }

  static final Map<ShortcutActivator, Intent> _shortcutMap = <ShortcutActivator, Intent>{
    const SingleActivator(LogicalKeyboardKey.space): const TogglePlayPauseIntent(),
    const SingleActivator(LogicalKeyboardKey.keyJ): const ShuttleReverseIntent(),
    const SingleActivator(LogicalKeyboardKey.keyK): const ShuttlePauseIntent(),
    const SingleActivator(LogicalKeyboardKey.keyL): const ShuttleForwardIntent(),
    const SingleActivator(LogicalKeyboardKey.arrowLeft): const StepBackwardIntent(),
    const SingleActivator(LogicalKeyboardKey.arrowRight): const StepForwardIntent(),
    const SingleActivator(LogicalKeyboardKey.keyZ, control: true): const StudioUndoIntent(),
    const SingleActivator(LogicalKeyboardKey.keyZ, meta: true): const StudioUndoIntent(),
    const SingleActivator(LogicalKeyboardKey.keyY, control: true): const StudioRedoIntent(),
    const SingleActivator(LogicalKeyboardKey.keyY, meta: true): const StudioRedoIntent(),
    const SingleActivator(LogicalKeyboardKey.keyZ, control: true, shift: true): const StudioRedoIntent(),
    const SingleActivator(LogicalKeyboardKey.keyZ, meta: true, shift: true): const StudioRedoIntent(),
    const SingleActivator(LogicalKeyboardKey.keyZ, shift: true): const ZoomTimelineToFitIntent(),
    const SingleActivator(LogicalKeyboardKey.slash, shift: true): const ToggleShortcutsOverlayIntent(),
    const SingleActivator(LogicalKeyboardKey.question): const ToggleShortcutsOverlayIntent(),
    const SingleActivator(LogicalKeyboardKey.question, shift: true): const ToggleShortcutsOverlayIntent(),
    const SingleActivator(LogicalKeyboardKey.escape): const DismissShortcutsOverlayIntent(),
  };

  CallbackAction<T> _guarded<T extends Intent>(VoidCallback callback, {bool allowInText = false}) {
    return CallbackAction<T>(
      onInvoke: (T _) {
        if (!allowInText && _isTextInputFocused()) return null;
        callback();
        return null;
      },
    );
  }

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
          StudioUndoIntent: _guarded<StudioUndoIntent>(onUndo, allowInText: true),
          StudioRedoIntent: _guarded<StudioRedoIntent>(onRedo, allowInText: true),
          ZoomTimelineToFitIntent: _guarded<ZoomTimelineToFitIntent>(onZoomTimelineToFit),
          ToggleShortcutsOverlayIntent: _guarded<ToggleShortcutsOverlayIntent>(onToggleShortcutsOverlay),
          DismissShortcutsOverlayIntent: CallbackAction<DismissShortcutsOverlayIntent>(
            onInvoke: (DismissShortcutsOverlayIntent _) {
              if (isShortcutsOverlayOpen) onDismissShortcutsOverlay();
              return null;
            },
          ),
        },
        child: Focus(
          focusNode: focusNode,
          autofocus: true,
          child: child,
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
        _ShortcutEntry('J', 'Shuttle Reverse (-1× / -2× / -4×)'),
        _ShortcutEntry('K', 'Shuttle Pause'),
        _ShortcutEntry('L', 'Shuttle Forward (1× / 2× / 4×)'),
        _ShortcutEntry('← / →', 'Step Backward / Forward'),
      ],
    ),
    (
      title: 'Editing & Timeline',
      items: <_ShortcutEntry>[
        _ShortcutEntry('⌘/Ctrl + Z', 'Undo'),
        _ShortcutEntry('⌘/Ctrl + Y · ⇧+⌘/Ctrl+Z', 'Redo'),
        _ShortcutEntry('Shift + Z', 'Zoom Timeline to Fit'),
        _ShortcutEntry('?', 'Toggle Keyboard Shortcuts'),
      ],
    ),
  ];

  @override
  Widget build(BuildContext context) {
    return Positioned.fill(
      key: const ValueKey<String>('studio_shortcuts_overlay'),
      child: GestureDetector(
        onTap: onClose,
        child: Container(
          color: Colors.black.withValues(alpha: 0.56),
          alignment: Alignment.center,
          padding: const EdgeInsets.all(20),
          child: GestureDetector(
            onTap: () {},
            child: ConstrainedBox(
              constraints: const BoxConstraints(maxWidth: 520, maxHeight: 460),
              child: StudioGlassPanel(
                radius: 22,
                padding: const EdgeInsets.all(18),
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
                          const Icon(Icons.keyboard_rounded, size: 18, color: StudioTokens.accentCyan),
                          const SizedBox(width: 8),
                          const Expanded(
                            child: Text(
                              'Keyboard Shortcuts',
                              style: TextStyle(
                                color: StudioTokens.textPrimary,
                                fontSize: 15,
                                fontWeight: FontWeight.w700,
                              ),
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
                      const SizedBox(height: 12),
                      for (final ({String title, List<_ShortcutEntry> items}) sec in _sections) ...<Widget>[
                        Padding(
                          padding: const EdgeInsets.only(top: 6, bottom: 6),
                          child: Text(
                            sec.title.toUpperCase(),
                            style: const TextStyle(
                              color: StudioTokens.accentCyan,
                              fontSize: 10,
                              fontWeight: FontWeight.w700,
                              letterSpacing: 0.8,
                            ),
                          ),
                        ),
                        for (final _ShortcutEntry item in sec.items)
                          Padding(
                            padding: const EdgeInsets.symmetric(vertical: 4),
                            child: Row(
                              children: <Widget>[
                                Expanded(
                                  child: Text(
                                    item.description,
                                    style: const TextStyle(
                                      color: StudioTokens.textSecondary,
                                      fontSize: 12,
                                      fontWeight: FontWeight.w500,
                                    ),
                                  ),
                                ),
                                const SizedBox(width: 10),
                                Container(
                                  padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
                                  decoration: BoxDecoration(
                                    color: Colors.white.withValues(alpha: 0.08),
                                    borderRadius: BorderRadius.circular(7),
                                    border: Border.all(color: StudioTokens.borderSpecular, width: 0.8),
                                  ),
                                  child: Text(
                                    item.keys,
                                    style: const TextStyle(
                                      color: StudioTokens.textPrimary,
                                      fontSize: 10.5,
                                      fontWeight: FontWeight.w600,
                                      fontFeatures: <FontFeature>[FontFeature.tabularFigures()],
                                    ),
                                  ),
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
    );
  }
}
