// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../../core/theme/studio_glass.dart';
import '../../../core/theme/studio_glass_theme.dart';
import '../editor_studio_controller.dart';

/// Compact search, collapsible Find & Replace, and bulk timing shift bar.
class WordPanelSearchBar extends StatefulWidget {
  /// Creates a [WordPanelSearchBar] bound to [controller].
  const WordPanelSearchBar({
    super.key = const ValueKey<String>('word_panel_search_bar'),
    required this.controller,
    this.isMicro = false,
    this.onQueryChanged,
    this.onMutated,
  });

  final EditorStudioController controller;
  final bool isMicro;
  final ValueChanged<String>? onQueryChanged;
  final ValueChanged<String>? onMutated;

  @override
  State<WordPanelSearchBar> createState() => _WordPanelSearchBarState();
}

class _WordPanelSearchBarState extends State<WordPanelSearchBar> {
  final TextEditingController _searchController = TextEditingController();
  final TextEditingController _replaceController = TextEditingController();
  bool _showReplace = false;

  String get _query => _searchController.text.trim();

  @override
  void dispose() {
    _searchController.dispose();
    _replaceController.dispose();
    super.dispose();
  }

  int _countMatches(List<CaptionWord> words) {
    final String q = _query.toLowerCase();
    return q.isEmpty
        ? words.length
        : words.where((CaptionWord w) => w.text.toLowerCase().contains(q)).length;
  }

  void _replaceAll() {
    final String query = _query;
    if (query.isEmpty) return;
    final RegExp pattern = RegExp(RegExp.escape(query), caseSensitive: false);
    final String replacement = _replaceController.text;
    int replaced = 0;
    for (final CaptionWord w in widget.controller.words) {
      if (!pattern.hasMatch(w.text)) continue;
      final String updated = w.text.replaceAll(pattern, replacement).trim();
      if (updated.isEmpty || updated == w.text) continue;
      if (widget.controller.updateWord(w.id, text: updated)) replaced++;
    }
    widget.onMutated?.call(replaced > 0
        ? 'Replaced "$query" in $replaced words.'
        : 'No matching words replaced for "$query".');
    setState(() {});
  }

  void _shiftAllTimings(int deltaMs) {
    int shifted = 0;
    for (final CaptionWord w in widget.controller.words) {
      final int nextStart = (w.startMs + deltaMs).clamp(0, 3600000);
      final int nextEnd = (w.endMs + deltaMs).clamp(nextStart + 50, 3600000);
      if (nextStart == w.startMs && nextEnd == w.endMs) continue;
      if (widget.controller.updateWord(w.id, startMs: nextStart, endMs: nextEnd)) {
        shifted++;
      }
    }
    final String sign = deltaMs >= 0 ? '+$deltaMs' : '$deltaMs';
    widget.onMutated?.call('Shifted $shifted word timestamps by ${sign}ms.');
    setState(() {});
  }

  InputDecoration _dec(StudioGlassTheme g, String hint, {bool icon = false}) => InputDecoration(
        isDense: true,
        hintText: hint,
        hintStyle: TextStyle(color: g.textMuted, fontSize: 11.5),
        prefixIcon: icon ? Icon(Icons.search_rounded, size: 15, color: g.textMuted) : null,
        prefixIconConstraints: const BoxConstraints(minWidth: 28, minHeight: 28),
        contentPadding: const EdgeInsets.symmetric(horizontal: 8, vertical: 6),
        border: OutlineInputBorder(
          borderRadius: BorderRadius.circular(7),
          borderSide: BorderSide(color: g.borderGlass),
        ),
      );

  @override
  Widget build(BuildContext context) {
    final StudioGlassTheme g = StudioGlassTheme.of(context);
    final Color cyanInk = adaptiveAccentInk(context, StudioTokens.accentCyan);
    final Color amberInk = adaptiveAccentInk(context, StudioTokens.accentAmber);
    final bool micro = widget.isMicro;
    final List<CaptionWord> allWords = widget.controller.words;
    final int matchCount = _countMatches(allWords);
    final bool hasQuery = _query.isNotEmpty;

    return Container(
      padding: EdgeInsets.symmetric(horizontal: micro ? 6 : 10, vertical: micro ? 5 : 8),
      decoration: BoxDecoration(
        color: g.elevatedSurface,
        borderRadius: BorderRadius.circular(10),
        border: Border.all(color: g.borderGlass, width: 0.9),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        mainAxisSize: MainAxisSize.min,
        children: <Widget>[
          Wrap(
            spacing: 6,
            runSpacing: 6,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: <Widget>[
              SizedBox(
                width: micro ? double.infinity : 200,
                height: 32,
                child: TextField(
                  key: const ValueKey<String>('word_panel_search_input'),
                  controller: _searchController,
                  onChanged: (String v) {
                    widget.onQueryChanged?.call(v);
                    setState(() {});
                  },
                  style: TextStyle(color: g.textPrimary, fontSize: 12),
                  decoration: _dec(g, micro ? 'Search' : 'Search words...', icon: true),
                ),
              ),
              if (!micro) ...<Widget>[
                Container(
                  padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 4),
                  decoration: BoxDecoration(
                    color: hasQuery ? cyanInk.withValues(alpha: 0.14) : g.borderGlass,
                    borderRadius: BorderRadius.circular(6),
                  ),
                  child: Text(
                    hasQuery ? '$matchCount/${allWords.length}' : '${allWords.length}w',
                    style: TextStyle(
                      color: hasQuery ? cyanInk : g.textMuted,
                      fontSize: 10.5,
                      fontWeight: FontWeight.w700,
                    ),
                  ),
                ),
                _chip(g, amberInk, const ValueKey<String>('word_panel_replace_toggle'), 'Replace',
                    active: _showReplace, onTap: () => setState(() => _showReplace = !_showReplace)),
                _chip(g, amberInk, const ValueKey<String>('word_panel_shift_minus_100'), '-100ms',
                    onTap: () => _shiftAllTimings(-100)),
                _chip(g, amberInk, const ValueKey<String>('word_panel_shift_plus_100'), '+100ms',
                    onTap: () => _shiftAllTimings(100)),
              ],
            ],
          ),
          if (!micro && _showReplace) ...<Widget>[
            const SizedBox(height: 6),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: <Widget>[
                ConstrainedBox(
                  constraints: const BoxConstraints(maxWidth: 200),
                  child: SizedBox(
                    height: 30,
                    child: TextField(
                    key: const ValueKey<String>('word_panel_replace_input'),
                    controller: _replaceController,
                    style: TextStyle(color: g.textPrimary, fontSize: 12),
                    decoration: _dec(g, 'Replace with...'),
                  ),
                  ),
                ),
                FilledButton.tonal(
                  key: const ValueKey<String>('word_panel_replace_all_btn'),
                  onPressed: hasQuery ? _replaceAll : null,
                  style: FilledButton.styleFrom(
                    minimumSize: const Size(0, 30),
                    padding: const EdgeInsets.symmetric(horizontal: 10),
                  ),
                  child: const Text('Replace All', style: TextStyle(fontSize: 11.5)),
                ),
              ],
            ),
          ],
        ],
      ),
    );
  }

  Widget _chip(StudioGlassTheme g, Color amberInk, Key key, String label, {bool active = false, required VoidCallback onTap}) {
    final Color fg = active ? amberInk : g.textSecondary;
    return InkWell(
      key: key,
      onTap: onTap,
      borderRadius: BorderRadius.circular(6),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 5),
        decoration: BoxDecoration(
          color: active ? fg.withValues(alpha: 0.14) : Colors.transparent,
          borderRadius: BorderRadius.circular(6),
          border: Border.all(color: active ? fg.withValues(alpha: 0.5) : g.borderGlass, width: 0.8),
        ),
        child: Text(label, style: TextStyle(color: fg, fontSize: 10.5, fontWeight: FontWeight.w700)),
      ),
    );
  }
}
