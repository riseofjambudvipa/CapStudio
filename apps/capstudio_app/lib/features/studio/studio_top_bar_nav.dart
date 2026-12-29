// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';

/// Top-bar navigation tabs matching the CapStudio home shell.
enum StudioHomeNavTab { projects, tools, integrations }

/// Horizontal pill navigation bar with the `LOCAL OFFLINE` status badge.
class StudioHomeNavTabs extends StatelessWidget {
  const StudioHomeNavTabs({
    super.key,
    required this.activeTab,
    required this.onTabSelected,
    this.compact = false,
  });

  final StudioHomeNavTab activeTab;
  final ValueChanged<StudioHomeNavTab> onTabSelected;
  final bool compact;

  static const Color _green = Color(0xFF34D399);
  static const Color _amber = Color(0xFFF97316);
  static const Color _surface = Color(0xFF1C1C22);
  static const Color _border = Color(0x24FFFFFF);
  static const Color _ink = Color(0xFFFAFAFC);
  static const Color _muted = Color(0xFFA1A1AA);

  @override
  Widget build(BuildContext context) {
    final StudioGlassTheme g = StudioGlassTheme.of(context);
    final Color greenFg = g.isLight ? ensureLightContrast(_green, g.windowSurface) : _green;
    final Color pillSurface = g.isLight ? g.elevatedSurface : _surface;
    final Color pillBorder = g.isLight ? g.borderGlass : _border;
    return SingleChildScrollView(
      scrollDirection: Axis.horizontal,
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: <Widget>[
          Container(
            padding: EdgeInsets.symmetric(horizontal: compact ? 7 : 9, vertical: compact ? 4 : 5),
            decoration: BoxDecoration(
              color: greenFg.withValues(alpha: g.isLight ? 0.12 : 0.14),
              borderRadius: BorderRadius.circular(999),
              border: Border.all(color: greenFg.withValues(alpha: 0.45), width: 0.9),
            ),
            child: Row(mainAxisSize: MainAxisSize.min, children: <Widget>[
              Container(width: 6, height: 6, decoration: BoxDecoration(color: greenFg, shape: BoxShape.circle)),
              const SizedBox(width: 5),
              Text(
                'LOCAL OFFLINE',
                style: TextStyle(color: greenFg, fontSize: compact ? 9.5 : 10, fontWeight: FontWeight.w800, letterSpacing: 0.5),
              ),
            ]),
          ),
          SizedBox(width: compact ? 6 : 8),
          Container(
            padding: const EdgeInsets.all(3),
            decoration: BoxDecoration(
              color: pillSurface,
              borderRadius: BorderRadius.circular(999),
              border: Border.all(color: pillBorder, width: 0.9),
            ),
            child: Row(mainAxisSize: MainAxisSize.min, children: <Widget>[
              _tabPill(g, const Key('top_bar_tab_projects'), 'Projects', StudioHomeNavTab.projects),
              _tabPill(g, const Key('top_bar_tab_tools'), '16 Tools', StudioHomeNavTab.tools),
              _tabPill(g, const Key('top_bar_tab_integrations'), 'API & MCP', StudioHomeNavTab.integrations),
            ]),
          ),
        ],
      ),
    );
  }

  Widget _tabPill(StudioGlassTheme g, Key key, String label, StudioHomeNavTab tab) {
    final bool selected = activeTab == tab;
    final Color activeBorder = g.isLight ? ensureLightContrast(_amber, g.elevatedSurface) : _amber;
    return Semantics(
      button: true,
      selected: selected,
      label: label,
      child: Material(
        color: Colors.transparent,
        child: InkWell(
          key: key,
          onTap: () => onTabSelected(tab),
          borderRadius: BorderRadius.circular(999),
          child: AnimatedContainer(
            duration: const Duration(milliseconds: 140),
            padding: EdgeInsets.symmetric(horizontal: compact ? 8 : 11, vertical: compact ? 4 : 5),
            decoration: BoxDecoration(
              color: selected ? _amber.withValues(alpha: g.isLight ? 0.16 : 0.22) : Colors.transparent,
              borderRadius: BorderRadius.circular(999),
              border: Border.all(color: selected ? activeBorder.withValues(alpha: 0.65) : Colors.transparent, width: 0.8),
            ),
            child: Text(
              label,
              style: TextStyle(
                color: selected ? (g.isLight ? g.textPrimary : _ink) : (g.isLight ? g.textMuted : _muted),
                fontSize: compact ? 11 : 12,
                fontWeight: selected ? FontWeight.w700 : FontWeight.w500,
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// Amber-tinted `AI title` pill trigger for the studio top bar.
class StudioAiTitlePill extends StatelessWidget {
  const StudioAiTitlePill({
    super.key = const Key('top_bar_ai_title_btn'),
    required this.onTap,
    this.compact = false,
  });

  final VoidCallback onTap;
  final bool compact;

  static const Color _amber = Color(0xFFF97316);
  static const Color _amberSoft = Color(0xFFFB923C);

  @override
  Widget build(BuildContext context) {
    final StudioGlassTheme g = StudioGlassTheme.of(context);
    final Color fg = g.isLight ? ensureLightContrast(_amber, g.windowSurface) : _amberSoft;
    return Semantics(
      button: true,
      label: 'Generate AI title',
      child: Material(
        color: fg.withValues(alpha: g.isLight ? 0.12 : 0.14),
        shape: StadiumBorder(side: BorderSide(color: fg.withValues(alpha: 0.48), width: 0.9)),
        child: InkWell(
          onTap: onTap,
          customBorder: const StadiumBorder(),
          child: Padding(
            padding: EdgeInsets.symmetric(horizontal: compact ? 8 : 10, vertical: compact ? 4 : 5),
            child: Row(mainAxisSize: MainAxisSize.min, children: <Widget>[
              Icon(Icons.auto_awesome_rounded, size: compact ? 13 : 14, color: fg),
              const SizedBox(width: 4),
              Flexible(
                child: Text(
                  'AI title',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(color: fg, fontSize: compact ? 11 : 11.5, fontWeight: FontWeight.w700),
                ),
              ),
            ]),
          ),
        ),
      ),
    );
  }
}
