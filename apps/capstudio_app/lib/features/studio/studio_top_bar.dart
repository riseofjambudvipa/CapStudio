// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:ui' show ImageFilter;

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass_theme.dart';
import '../../core/theme/studio_palettes.dart';
import 'studio_ai_title_dialog.dart';
import 'studio_top_bar_nav.dart';

enum _TopBarAction {
  toggleMode,
  toggleTransparency,
  settings,
  diagnostics,
  export,
}

/// Native minimal-chrome macOS Liquid Glass grouped top toolbar.
class StudioTopBar extends StatelessWidget {
  const StudioTopBar({
    super.key,
    required this.inEditor,
    required this.onModeChanged,
    required this.projectTitle,
    required this.hasUnsavedChanges,
    required this.onProjectTitleChanged,
    required this.activePaletteId,
    required this.onPaletteChanged,
    required this.reduceTransparency,
    required this.onReduceTransparencyChanged,
    this.onOpenSettings,
    required this.onOpenDiagnostics,
    required this.onExport,
    this.onSave,
    this.activeHomeTab = StudioHomeNavTab.projects,
    this.onHomeTabSelected,
    this.captionWords = const <String>[],
  });

  final bool inEditor;
  final ValueChanged<bool> onModeChanged;
  final String projectTitle;
  final bool hasUnsavedChanges;
  final ValueChanged<String> onProjectTitleChanged;
  final StudioPaletteId activePaletteId;
  final ValueChanged<StudioPaletteId> onPaletteChanged;
  final bool reduceTransparency;
  final ValueChanged<bool> onReduceTransparencyChanged;
  final VoidCallback? onOpenSettings;
  final VoidCallback onOpenDiagnostics;
  final VoidCallback onExport;
  final VoidCallback? onSave;
  final StudioHomeNavTab activeHomeTab;
  final ValueChanged<StudioHomeNavTab>? onHomeTabSelected;
  final List<String> captionWords;

  @override
  Widget build(BuildContext context) {
    final StudioGlassTheme g = StudioGlassTheme.of(context);
    return LayoutBuilder(
      builder: (BuildContext context, BoxConstraints c) {
        final double w = c.maxWidth;
        final bool micro = w < 260;
        final bool compact = w < 600;
        final double r = micro ? 10.0 : 16.0;
        final Widget body = Container(
          height: micro ? 40 : 50,
          padding: EdgeInsets.symmetric(horizontal: micro ? 6 : (compact ? 8 : 10)),
          decoration: g.surfaceDecoration(radius: r),
          child: micro
              ? _microRow(g, r)
              : (compact ? _compactRow(g, r, w) : _expandedRow(context, g, r, w)),
        );
        final Widget bar = ClipRRect(
          borderRadius: BorderRadius.circular(r),
          child: !g.reduceTransparency && g.blurSigma > 0
              ? BackdropFilter(filter: ImageFilter.blur(sigmaX: g.blurSigma, sigmaY: g.blurSigma), child: body)
              : body,
        );
        return Padding(
          padding: EdgeInsets.fromLTRB(micro ? 4 : (compact ? 8 : 12), micro ? 4 : 8, micro ? 4 : (compact ? 8 : 12), 0),
          child: bar,
        );
      },
    );
  }

  Widget _microRow(StudioGlassTheme g, double r) => Row(children: <Widget>[
    _brandMark(18, concentricRadius(r, 4), g),
    const SizedBox(width: 5),
    Expanded(child: _brandText(g, 11.5)),
    _overflowMenu(g, includeMode: true),
  ]);

  Widget _compactRow(StudioGlassTheme g, double r, double w) => Row(children: <Widget>[
    _brandMark(22, concentricRadius(r, 8), g),
    const SizedBox(width: 5),
    Flexible(flex: 2, child: _brandText(g, 12.5)),
    const SizedBox(width: 5),
    Expanded(
      flex: 3,
      child: Align(
        alignment: Alignment.center,
        child: SingleChildScrollView(
          scrollDirection: Axis.horizontal,
          child: _modeSwitcher(g, compact: true, iconOnly: w < 420),
        ),
      ),
    ),
    const SizedBox(width: 4),
    _paletteMenu(g),
    if (w >= 480) ...<Widget>[
      const SizedBox(width: 2),
      _actionIcon(const Key('top_bar_reduce_transparency_btn'), reduceTransparency ? 'Reduce Transparency: On' : 'Reduce Transparency: Off', reduceTransparency ? Icons.contrast_rounded : Icons.blur_on_rounded, reduceTransparency ? g.accent : g.textSecondary, g, () => onReduceTransparencyChanged(!reduceTransparency), active: reduceTransparency),
      if (onOpenSettings != null) ...<Widget>[
        const SizedBox(width: 2),
        _actionIcon(const Key('top_bar_settings_btn'), 'Studio Settings', Icons.settings_outlined, g.textSecondary, g, onOpenSettings!),
      ],
      const SizedBox(width: 2),
      _actionIcon(const Key('top_bar_diagnostics_btn'), 'Diagnostics & Bug Report', Icons.bug_report_outlined, g.textSecondary, g, onOpenDiagnostics),
    ],
    const SizedBox(width: 4),
    _exportBtn(g, compact: true, iconOnly: true),
    if (w < 480) ...<Widget>[
      const SizedBox(width: 2),
      _overflowMenu(g, includeMode: false),
    ],
  ]);

  Widget _expandedRow(BuildContext context, StudioGlassTheme g, double r, double w) {
    final double innerR = concentricRadius(r, 6);
    final bool wide = w >= 960;
    final bool showProjectPill = w >= 760;
    return Row(children: <Widget>[
      _brandMark(wide ? 26 : 24, concentricRadius(r, 9), g),
      SizedBox(width: wide ? 8 : 6),
      _brandText(g, wide ? 14 : 13),
      if (showProjectPill) ...<Widget>[
        SizedBox(width: wide ? 10 : 6),
        Container(width: 1, height: 18, color: g.divider),
        SizedBox(width: wide ? 10 : 6),
        Flexible(
          flex: 2,
          child: _projectTitlePill(context, g, innerR),
        ),
        if (inEditor && w >= 980) ...<Widget>[
          const SizedBox(width: 6),
          StudioAiTitlePill(compact: w < 1160, onTap: () => _openAiTitleDialog(context)),
        ],
      ],
      SizedBox(width: wide ? 8 : 6),
      Expanded(
        flex: 5,
        child: Center(
          child: SingleChildScrollView(
            scrollDirection: Axis.horizontal,
            child: Row(mainAxisSize: MainAxisSize.min, children: <Widget>[
              _modeSwitcher(g, compact: !wide, iconOnly: false),
              if (!inEditor && onHomeTabSelected != null && w >= 900) ...<Widget>[
                const SizedBox(width: 6),
                StudioHomeNavTabs(
                  activeTab: activeHomeTab,
                  onTabSelected: onHomeTabSelected!,
                  compact: w < 1500,
                ),
              ],
            ]),
          ),
        ),
      ),
      SizedBox(width: wide ? 8 : 6),
      Container(
        padding: EdgeInsets.symmetric(horizontal: wide ? 4 : 3, vertical: 3),
        decoration: BoxDecoration(color: g.elevatedSurface, borderRadius: BorderRadius.circular(innerR), border: Border.all(color: g.borderGlass, width: 0.8)),
        child: Row(mainAxisSize: MainAxisSize.min, children: <Widget>[
          _paletteMenu(g),
          const SizedBox(width: 2),
          _actionIcon(const Key('top_bar_reduce_transparency_btn'), reduceTransparency ? 'Reduce Transparency: On' : 'Reduce Transparency: Off', reduceTransparency ? Icons.contrast_rounded : Icons.blur_on_rounded, reduceTransparency ? g.accent : g.textSecondary, g, () => onReduceTransparencyChanged(!reduceTransparency), active: reduceTransparency),
          if (onOpenSettings != null) ...<Widget>[
            const SizedBox(width: 2),
            _actionIcon(const Key('top_bar_settings_btn'), 'Studio Settings', Icons.settings_outlined, g.textSecondary, g, onOpenSettings!),
          ],
          const SizedBox(width: 2),
          _actionIcon(const Key('top_bar_diagnostics_btn'), 'Diagnostics & Bug Report', Icons.bug_report_outlined, g.textSecondary, g, onOpenDiagnostics),
        ]),
      ),
      if (onSave != null && inEditor && w >= 860) ...<Widget>[
        SizedBox(width: wide ? 8 : 6),
        _saveBtn(g, compact: !wide),
      ],
      SizedBox(width: wide ? 8 : 6),
      _exportBtn(g, compact: !wide, iconOnly: false),
    ]);
  }

  Widget _saveBtn(StudioGlassTheme g, {required bool compact}) {
    final bool dirty = hasUnsavedChanges;
    return Tooltip(
      message: dirty ? 'Save Project (Ctrl+S)' : 'All changes saved',
      child: InkWell(
        key: const Key('top_bar_save_btn'),
        onTap: dirty ? onSave : null,
        borderRadius: BorderRadius.circular(10),
        child: Container(
          padding: EdgeInsets.symmetric(horizontal: compact ? 8 : 11, vertical: 6),
          decoration: BoxDecoration(
            color: dirty ? g.accent.withValues(alpha: 0.16) : g.elevatedSurface,
            borderRadius: BorderRadius.circular(10),
            border: Border.all(color: dirty ? g.accent.withValues(alpha: 0.6) : g.borderGlass, width: 0.9),
          ),
          child: Row(mainAxisSize: MainAxisSize.min, children: <Widget>[
            Icon(dirty ? Icons.save_rounded : Icons.check_rounded, size: 13.5, color: dirty ? g.accent : g.textMuted),
            const SizedBox(width: 5),
            Text(dirty ? 'Save' : 'Saved', style: TextStyle(color: dirty ? g.textPrimary : g.textMuted, fontSize: 11.5, fontWeight: FontWeight.w700)),
          ]),
        ),
      ),
    );
  }

  Widget _brandText(StudioGlassTheme g, double size) => Text('CapStudio', maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: g.textPrimary, fontWeight: FontWeight.w700, fontSize: size, letterSpacing: -0.2));

  Widget _brandMark(double size, double r, StudioGlassTheme g) => Container(
    width: size,
    height: size,
    decoration: BoxDecoration(borderRadius: BorderRadius.circular(r), border: Border.all(color: g.borderSpecular, width: 0.9)),
    child: ClipRRect(
      borderRadius: BorderRadius.circular(concentricRadius(r, 0.5)),
      child: Image.asset(
        'assets/branding/capstudio_logo.png',
        width: size,
        height: size,
        fit: BoxFit.cover,
        errorBuilder: (BuildContext _, Object _, StackTrace? _) => Image.asset(
          'assets/logo/capstudio_logo.png',
          width: size,
          height: size,
          fit: BoxFit.cover,
          errorBuilder: (BuildContext _, Object _, StackTrace? _) => Container(color: g.accent, child: Icon(Icons.graphic_eq_rounded, size: size * 0.62, color: g.onAccent)),
        ),
      ),
    ),
  );

  Widget _projectTitlePill(BuildContext context, StudioGlassTheme g, double r) => Tooltip(
    message: 'Click to rename project',
    child: InkWell(
      key: const Key('top_bar_project_title_btn'),
      onTap: () => _showRenameDialog(context),
      borderRadius: BorderRadius.circular(r),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 9, vertical: 4.5),
        decoration: BoxDecoration(color: g.elevatedSurface, borderRadius: BorderRadius.circular(r), border: Border.all(color: g.borderGlass, width: 0.8)),
        child: Row(mainAxisSize: MainAxisSize.min, children: <Widget>[
          if (hasUnsavedChanges) ...<Widget>[
            Container(key: const Key('top_bar_unsaved_dot'), width: 6.5, height: 6.5, decoration: BoxDecoration(color: g.accent, shape: BoxShape.circle)),
            const SizedBox(width: 6),
          ],
          Flexible(child: Text(projectTitle, maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: g.textSecondary, fontSize: 11.5, fontWeight: FontWeight.w600))),
          const SizedBox(width: 4),
          Icon(Icons.edit_outlined, size: 11.5, color: g.textMuted),
        ]),
      ),
    ),
  );

  Widget _modeSwitcher(StudioGlassTheme g, {required bool compact, required bool iconOnly}) {
    Widget seg(Key key, String label, IconData icon, bool active, VoidCallback onTap) => Tooltip(
      message: label,
      child: Semantics(
        button: true,
        selected: active,
        label: label,
        child: InkWell(
      key: key,
      onTap: onTap,
      borderRadius: BorderRadius.circular(999),
      child: Container(
        padding: EdgeInsets.symmetric(horizontal: iconOnly ? 7 : (compact ? 8 : 11), vertical: compact ? 4 : 5),
        decoration: BoxDecoration(
          color: active ? g.accent.withValues(alpha: 0.18) : Colors.transparent,
          borderRadius: BorderRadius.circular(999),
          border: Border.all(color: active ? g.accent.withValues(alpha: 0.55) : Colors.transparent, width: 0.8),
        ),
        child: Row(mainAxisSize: MainAxisSize.min, children: <Widget>[
          Icon(icon, size: compact ? 12 : 13, color: active ? g.accent : g.textMuted),
          if (!iconOnly) ...<Widget>[
            const SizedBox(width: 4),
            Text(label, maxLines: 1, softWrap: false, overflow: TextOverflow.ellipsis, style: TextStyle(color: active ? g.textPrimary : g.textMuted, fontSize: compact ? 10.5 : 11.5, fontWeight: active ? FontWeight.w700 : FontWeight.w500)),
          ],
        ]),
      ),
    )));
    return Container(
      padding: const EdgeInsets.all(2.5),
      decoration: BoxDecoration(color: g.elevatedSurface, borderRadius: BorderRadius.circular(999), border: Border.all(color: g.borderGlass, width: 0.85)),
      child: Row(mainAxisSize: MainAxisSize.min, children: <Widget>[
        seg(const Key('top_bar_mode_home'), 'Home', Icons.grid_view_rounded, !inEditor, () => onModeChanged(false)),
        seg(const Key('top_bar_mode_editor'), 'Editor', Icons.movie_creation_outlined, inEditor, () => onModeChanged(true)),
      ]),
    );
  }

  Widget _paletteMenu(StudioGlassTheme g) => PopupMenuButton<StudioPaletteId>(
    key: const Key('top_bar_palette_menu'),
    tooltip: 'Studio Palette (${StudioPalettes.byId(activePaletteId).name})',
    initialValue: activePaletteId,
    onSelected: onPaletteChanged,
    color: g.asOpaque().elevatedSurface,
    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12), side: BorderSide(color: g.borderGlass)),
    itemBuilder: (BuildContext _) => StudioPalettes.all.map((StudioPalette p) {
      final bool selected = p.id == activePaletteId;
      return PopupMenuItem<StudioPaletteId>(
        key: Key('palette_option_${p.id.name}'),
        value: p.id,
        child: Row(mainAxisSize: MainAxisSize.min, children: <Widget>[
          Container(width: 12, height: 12, decoration: BoxDecoration(color: p.accent, shape: BoxShape.circle, border: Border.all(color: p.onSurface))),
          const SizedBox(width: 8),
          Flexible(child: Text(p.name, maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: g.textPrimary, fontSize: 12.5, fontWeight: selected ? FontWeight.w700 : FontWeight.w500))),
          if (selected) ...<Widget>[const SizedBox(width: 6), Icon(Icons.check_rounded, size: 15, color: g.accent)],
        ]),
      );
    }).toList(growable: false),
    child: _iconPill(Icons.palette_outlined, g.accent, g, active: false),
  );

  Widget _actionIcon(Key key, String tip, IconData icon, Color color, StudioGlassTheme g, VoidCallback onTap, {bool active = false}) => Tooltip(
    message: tip,
    child: InkWell(key: key, onTap: onTap, borderRadius: BorderRadius.circular(999), child: _iconPill(icon, color, g, active: active)),
  );

  Widget _iconPill(IconData icon, Color color, StudioGlassTheme g, {required bool active}) => Container(
    width: 28,
    height: 28,
    alignment: Alignment.center,
    decoration: BoxDecoration(
      color: active ? g.accent.withValues(alpha: 0.16) : Colors.transparent,
      borderRadius: BorderRadius.circular(999),
      border: Border.all(color: active ? g.accent.withValues(alpha: 0.55) : Colors.transparent, width: 0.8),
    ),
    child: Icon(icon, size: 15, color: color),
  );

  Widget _exportBtn(StudioGlassTheme g, {required bool compact, required bool iconOnly}) {
    final Color fg = highContrastInkFor(g.accent);
    return Tooltip(
      message: 'Export',
      child: Material(
        color: Colors.transparent,
        child: InkWell(
          key: const Key('top_bar_export_btn'),
          onTap: onExport,
          borderRadius: BorderRadius.circular(999),
          child: Ink(
            padding: EdgeInsets.symmetric(horizontal: iconOnly ? 8 : (compact ? 10 : 12), vertical: compact ? 5 : 6),
            decoration: BoxDecoration(
              color: g.accent,
              borderRadius: BorderRadius.circular(999),
              border: Border.all(color: fg.withValues(alpha: 0.22), width: 0.8),
            ),
            child: Row(mainAxisSize: MainAxisSize.min, children: <Widget>[
              Icon(Icons.ios_share_rounded, size: 13.5, color: fg),
              if (!iconOnly) ...<Widget>[
                const SizedBox(width: 5),
                Text(
                  'Export',
                  maxLines: 1,
                  softWrap: false,
                  style: TextStyle(color: fg, fontSize: compact ? 11 : 12, fontWeight: FontWeight.w700),
                ),
              ],
            ]),
          ),
        ),
      ),
    );
  }

  Widget _overflowMenu(StudioGlassTheme g, {required bool includeMode}) => PopupMenuButton<_TopBarAction>(
    key: const Key('top_bar_overflow_menu'),
    tooltip: 'Studio Menu',
    padding: EdgeInsets.zero,
    iconSize: 16,
    constraints: const BoxConstraints(minWidth: 24, minHeight: 24),
    icon: Icon(Icons.more_horiz_rounded, size: 16, color: g.textPrimary),
    onSelected: (_TopBarAction a) => switch (a) {
      _TopBarAction.toggleMode => onModeChanged(!inEditor),
      _TopBarAction.toggleTransparency => onReduceTransparencyChanged(!reduceTransparency),
      _TopBarAction.settings => onOpenSettings?.call(),
      _TopBarAction.diagnostics => onOpenDiagnostics(),
      _TopBarAction.export => onExport(),
    },
    itemBuilder: (BuildContext _) => <PopupMenuEntry<_TopBarAction>>[
      if (includeMode) PopupMenuItem<_TopBarAction>(value: _TopBarAction.toggleMode, child: Text(inEditor ? 'Switch to Home' : 'Switch to Editor')),
      PopupMenuItem<_TopBarAction>(value: _TopBarAction.toggleTransparency, child: Text(reduceTransparency ? 'Disable Reduce Transparency' : 'Enable Reduce Transparency')),
      if (onOpenSettings != null) const PopupMenuItem<_TopBarAction>(value: _TopBarAction.settings, child: Text('Studio Settings')),
      const PopupMenuItem<_TopBarAction>(value: _TopBarAction.diagnostics, child: Text('Diagnostics & Bug Report')),
      const PopupMenuItem<_TopBarAction>(value: _TopBarAction.export, child: Text('Export Project')),
    ],
  );

  Future<void> _openAiTitleDialog(BuildContext context) async {
    final String? updated = await showStudioAiTitleDialog(
      context,
      currentTitle: projectTitle,
      captionWords: captionWords,
    );
    if (updated != null && updated.isNotEmpty && updated != projectTitle) {
      onProjectTitleChanged(updated);
    }
  }

  Future<void> _showRenameDialog(BuildContext context) async {
    final TextEditingController ctrl = TextEditingController(text: projectTitle);
    final String? updated = await showDialog<String>(
      context: context,
      builder: (BuildContext ctx) => AlertDialog(
        title: const Text('Rename Project'),
        content: TextField(key: const Key('project_title_input'), controller: ctrl, autofocus: true, decoration: const InputDecoration(labelText: 'Project Title', border: OutlineInputBorder(), isDense: true), onSubmitted: (String v) => Navigator.of(ctx).pop(v)),
        actions: <Widget>[
          TextButton(onPressed: () => Navigator.of(ctx).pop(), child: const Text('Cancel')),
          FilledButton(onPressed: () => Navigator.of(ctx).pop(ctrl.text.trim()), child: const Text('Save')),
        ],
      ),
    );
    ctrl.dispose();
    if (updated != null && updated.isNotEmpty && updated != projectTitle) onProjectTitleChanged(updated);
  }
}
