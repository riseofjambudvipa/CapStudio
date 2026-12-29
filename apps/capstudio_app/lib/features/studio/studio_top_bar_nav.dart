// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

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
  Widget build(BuildContext context) => SingleChildScrollView(
    scrollDirection: Axis.horizontal,
    child: Row(
      mainAxisSize: MainAxisSize.min,
      children: <Widget>[
        Container(
          padding: EdgeInsets.symmetric(horizontal: compact ? 7 : 9, vertical: compact ? 4 : 5),
          decoration: BoxDecoration(
            color: _green.withValues(alpha: 0.14),
            borderRadius: BorderRadius.circular(999),
            border: Border.all(color: _green.withValues(alpha: 0.45), width: 0.9),
          ),
          child: Row(mainAxisSize: MainAxisSize.min, children: <Widget>[
            Container(width: 6, height: 6, decoration: const BoxDecoration(color: _green, shape: BoxShape.circle)),
            const SizedBox(width: 5),
            Text(
              'LOCAL OFFLINE',
              style: TextStyle(color: _green, fontSize: compact ? 9.5 : 10, fontWeight: FontWeight.w800, letterSpacing: 0.5),
            ),
          ]),
        ),
        SizedBox(width: compact ? 6 : 8),
        Container(
          padding: const EdgeInsets.all(3),
          decoration: BoxDecoration(
            color: _surface,
            borderRadius: BorderRadius.circular(999),
            border: Border.all(color: _border, width: 0.9),
          ),
          child: Row(mainAxisSize: MainAxisSize.min, children: <Widget>[
            _tabPill(const Key('top_bar_tab_projects'), 'Projects', StudioHomeNavTab.projects),
            _tabPill(const Key('top_bar_tab_tools'), '16 Tools', StudioHomeNavTab.tools),
            _tabPill(const Key('top_bar_tab_integrations'), 'API & MCP', StudioHomeNavTab.integrations),
          ]),
        ),
      ],
    ),
  );

  Widget _tabPill(Key key, String label, StudioHomeNavTab tab) {
    final bool selected = activeTab == tab;
    return GestureDetector(
      key: key,
      onTap: () => onTabSelected(tab),
      child: AnimatedContainer(
        duration: const Duration(milliseconds: 140),
        padding: EdgeInsets.symmetric(horizontal: compact ? 8 : 11, vertical: compact ? 4 : 5),
        decoration: BoxDecoration(
          color: selected ? _amber.withValues(alpha: 0.22) : Colors.transparent,
          borderRadius: BorderRadius.circular(999),
          border: Border.all(color: selected ? _amber.withValues(alpha: 0.65) : Colors.transparent, width: 0.8),
        ),
        child: Text(
          label,
          style: TextStyle(
            color: selected ? _ink : _muted,
            fontSize: compact ? 11 : 12,
            fontWeight: selected ? FontWeight.w700 : FontWeight.w500,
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
  Widget build(BuildContext context) => Material(
    color: _amber.withValues(alpha: 0.14),
    shape: StadiumBorder(side: BorderSide(color: _amber.withValues(alpha: 0.48), width: 0.9)),
    child: InkWell(
      onTap: onTap,
      customBorder: const StadiumBorder(),
      child: Padding(
        padding: EdgeInsets.symmetric(horizontal: compact ? 8 : 10, vertical: compact ? 4 : 5),
        child: Row(mainAxisSize: MainAxisSize.min, children: <Widget>[
          Icon(Icons.auto_awesome_rounded, size: compact ? 13 : 14, color: _amberSoft),
          const SizedBox(width: 4),
          Text(
            'AI title',
            style: TextStyle(color: _amberSoft, fontSize: compact ? 11 : 11.5, fontWeight: FontWeight.w700),
          ),
        ]),
      ),
    ),
  );
}
