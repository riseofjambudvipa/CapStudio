// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

part of 'studio_shortcuts.dart';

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
        _ShortcutEntry('Alt + Shift + Space', 'Play In-to-Out Range'),
        _ShortcutEntry('J / K / L', 'Shuttle Reverse / Pause / Forward'),
        _ShortcutEntry(', / .  |  Shift + , / .', 'Nudge ±1f (17ms) / ±5f (83ms)'),
        _ShortcutEntry('← / →  |  Shift + ← / →', 'Step ±100ms / Large ±1000ms'),
        _ShortcutEntry('↑ / ↓', 'Prev / Next Edit Point'),
        _ShortcutEntry('Home / End', 'Jump to Start / End'),
        _ShortcutEntry('M', 'Mute / Unmute Preview'),
        _ShortcutEntry('F', 'Toggle Fullscreen Preview'),
      ],
    ),
    (
      title: 'Editing & Timeline',
      items: <_ShortcutEntry>[
        _ShortcutEntry('S / B / C / ⌘/Ctrl+B / ⌘/Ctrl+K', 'Split / Blade at Playhead'),
        _ShortcutEntry('X / Del / Shift+Del / Backspace', 'Ripple Delete'),
        _ShortcutEntry('Q / W', 'Ripple Trim Start / End to Playhead'),
        _ShortcutEntry(
          'I / [ / O / ] / Shift+I/O / Alt+X / Shift+X',
          'Set / Jump / Clear In-Out',
        ),
        _ShortcutEntry('⌘/Ctrl + Z / ⌘/Ctrl+Shift+Z / ⌘/Ctrl+Y', 'Undo / Redo'),
        _ShortcutEntry('= / + / - / 0 / Shift+Z', 'Zoom In / Out / Fit'),
        _ShortcutEntry('G / N', 'Toggle Timeline Snap'),
        _ShortcutEntry('Shift+G', 'Toggle Safe Zone Grid'),
        _ShortcutEntry('Shift+V / Shift+T', 'Toggle Captions / Timeline Dock'),
        _ShortcutEntry('Shift+S', 'Toggle Clean Audio'),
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
    final StudioGlassTheme glass = StudioGlassTheme.of(context);
    final Color cyanInk = adaptiveAccentInk(context, StudioTokens.accentCyan);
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
                  constraints: const BoxConstraints(maxWidth: 520, maxHeight: 500),
                  child: StudioGlassPanel(
                    radius: 20,
                    padding: const EdgeInsets.all(14),
                    color: glass.windowSurface,
                    borderColor: glass.borderSpecular,
                    glow: true,
                    child: SingleChildScrollView(
                      child: Column(
                        mainAxisSize: MainAxisSize.min,
                        crossAxisAlignment: CrossAxisAlignment.stretch,
                        children: <Widget>[
                          Row(
                            children: <Widget>[
                              Icon(Icons.keyboard_rounded, size: 17, color: cyanInk),
                              const SizedBox(width: 8),
                              Expanded(
                                child: Text(
                                  'Keyboard Shortcuts',
                                  maxLines: 1,
                                  overflow: TextOverflow.ellipsis,
                                  style: TextStyle(
                                    color: glass.textPrimary,
                                    fontSize: 14,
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
                          const SizedBox(height: 10),
                          for (final ({String title, List<_ShortcutEntry> items}) sec in _sections) ...<Widget>[
                            Padding(
                              padding: const EdgeInsets.only(top: 6, bottom: 4),
                              child: Text(
                                sec.title.toUpperCase(),
                                maxLines: 1,
                                overflow: TextOverflow.ellipsis,
                                style: TextStyle(
                                  color: cyanInk,
                                  fontSize: 10,
                                  fontWeight: FontWeight.w700,
                                  letterSpacing: 0.8,
                                ),
                              ),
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
                                      style: TextStyle(
                                        color: glass.textSecondary,
                                        fontSize: 11.5,
                                        fontWeight: FontWeight.w500,
                                      ),
                                    ),
                                    Container(
                                      padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 2.5),
                                      decoration: BoxDecoration(
                                        color: glass.elevatedSurface,
                                        borderRadius: BorderRadius.circular(7),
                                        border: Border.all(color: glass.borderSpecular, width: 0.8),
                                      ),
                                      child: Text(
                                        item.keys,
                                        style: TextStyle(
                                          color: glass.textPrimary,
                                          fontSize: 10,
                                          fontWeight: FontWeight.w600,
                                          fontFeatures: const <FontFeature>[
                                            FontFeature.tabularFigures(),
                                          ],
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
        ),
      ),
    );
  }
}
