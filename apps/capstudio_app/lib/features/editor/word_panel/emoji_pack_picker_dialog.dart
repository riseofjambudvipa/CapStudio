// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../../core/theme/studio_glass.dart';
import '../../../core/theme/studio_glass_theme.dart';
import 'emoji_pack_catalog.dart';

export 'emoji_pack_catalog.dart';

/// Opens the v1.0-parity `SELECT EMOJI` modal dialog with 7 Style Packs and
/// 153-language search header.
Future<String?> showEmojiPackPickerDialog(
  BuildContext context, {
  String initialPackId = 'notoColorEmoji',
  Set<String> installedPackIds = const <String>{},
}) {
  return showDialog<String>(
    context: context,
    builder: (BuildContext _) => EmojiPackPickerDialog(
      initialPackId: initialPackId,
      installedPackIds: installedPackIds,
    ),
  );
}

/// Clean-room v1.0-parity `SELECT EMOJI` modal dialog.
class EmojiPackPickerDialog extends StatefulWidget {
  const EmojiPackPickerDialog({
    super.key,
    this.initialPackId = 'notoColorEmoji',
    this.installedPackIds = const <String>{},
  });

  final String initialPackId;
  final Set<String> installedPackIds;

  @override
  State<EmojiPackPickerDialog> createState() => _EmojiPackPickerDialogState();
}

class _EmojiPackPickerDialogState extends State<EmojiPackPickerDialog> {
  late String _selectedPackId;
  String _selectedLang = 'auto';
  String _searchQuery = '';
  EmojiPickerCategory _category = EmojiPickerCategory.smileys;
  final Set<String> _favorites = <String>{'🔥', '😂', '🚀', '✨'};
  final List<String> _recent = <String>['🔥', '😂', '🚀', '💯', '⚡', '✨'];
  String _packNotice = '';

  @override
  void initState() {
    super.initState();
    _selectedPackId = widget.initialPackId;
  }

  EmojiStylePackSpec get _activePack {
    for (final EmojiStylePackSpec p in kEmojiStylePacks) {
      if (p.id == _selectedPackId) return p;
    }
    return kEmojiStylePacks.last;
  }

  String get _activeLangBadge {
    for (final (String code, String badge) in kEmojiLangOptions) {
      if (code == _selectedLang) return badge;
    }
    return 'AUTO';
  }

  List<EmojiCatalogTile> get _filteredTiles {
    final String q = _searchQuery.trim().toLowerCase();
    if (q.isNotEmpty) {
      return kEmojiPackCatalog
          .where((EmojiCatalogTile t) => t.keywords.contains(q) || t.glyph == q)
          .toList(growable: false);
    }
    if (_category == EmojiPickerCategory.recent) {
      return _recent
          .map((String g) => EmojiCatalogTile(g, '', EmojiPickerCategory.recent))
          .toList(growable: false);
    }
    if (_category == EmojiPickerCategory.favorites) {
      return _favorites
          .map((String g) => EmojiCatalogTile(g, '', EmojiPickerCategory.favorites))
          .toList(growable: false);
    }
    return kEmojiPackCatalog
        .where((EmojiCatalogTile t) => t.category == _category)
        .toList(growable: false);
  }

  void _selectPack(EmojiStylePackSpec pack) {
    final bool locked =
        pack.downloadable && !widget.installedPackIds.contains(pack.id);
    setState(() {
      if (locked) {
        _packNotice = '${pack.label} is not installed yet — install in Settings → Manage Emoji Packs.';
      } else {
        _selectedPackId = pack.id;
        _packNotice = '';
      }
    });
  }

  @override
  Widget build(BuildContext context) {
    final StudioGlassTheme g = StudioGlassTheme.of(context);
    final Color accentInk = adaptiveAccentInk(context, g.accent);
    final Color amber = adaptiveAccentInk(context, StudioTokens.accentAmber);
    final List<EmojiCatalogTile> tiles = _filteredTiles;

    return Dialog(
      key: const ValueKey<String>('emoji_pack_picker_dialog'),
      backgroundColor: g.windowSurface,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(16),
        side: BorderSide(color: g.borderGlass),
      ),
      child: ConstrainedBox(
        constraints: const BoxConstraints(maxWidth: 460, maxHeight: 540),
        child: Padding(
          padding: const EdgeInsets.all(16),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: <Widget>[
              Row(
                  children: <Widget>[
                    Expanded(
                      child: Text(
                        'SELECT EMOJI',
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(color: g.textPrimary, fontSize: 13.5, fontWeight: FontWeight.w900, letterSpacing: 0.9),
                      ),
                    ),
                    Flexible(
                      flex: 0,
                      child: PopupMenuButton<String>(
                        key: const ValueKey<String>('emoji_picker_lang_btn'),
                        onSelected: (String code) => setState(() => _selectedLang = code),
                        itemBuilder: (BuildContext _) => kEmojiLangOptions
                            .map(((String, String) l) => PopupMenuItem<String>(value: l.$1, child: Text('${l.$2} (${l.$1})')))
                            .toList(growable: false),
                        child: Container(
                          padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 4),
                          decoration: BoxDecoration(color: g.windowSurface, borderRadius: BorderRadius.circular(6), border: Border.all(color: g.borderGlass)),
                          child: Row(
                            mainAxisSize: MainAxisSize.min,
                            children: <Widget>[
                              Icon(Icons.translate_rounded, size: 13, color: accentInk),
                              const SizedBox(width: 4),
                              Flexible(
                                child: Text(_activeLangBadge, maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: g.textPrimary, fontSize: 10.5, fontWeight: FontWeight.w800)),
                              ),
                            ],
                          ),
                        ),
                      ),
                    ),
                    const SizedBox(width: 4),
                    Tooltip(
                      message: 'Close emoji picker',
                      child: Semantics(
                        button: true, label: 'Close emoji picker',
                        child: InkWell(
                          key: const ValueKey<String>('emoji_picker_close_btn'),
                          onTap: () => Navigator.of(context).pop(),
                          borderRadius: BorderRadius.circular(6),
                          child: Padding(padding: const EdgeInsets.all(4), child: Icon(Icons.close_rounded, size: 18, color: g.textSecondary)),
                        ),
                      ),
                    ),
                  ],
                ),
              const SizedBox(height: 12),
              Text(
                'STYLE PACK',
                style: TextStyle(
                  color: g.textMuted,
                  fontSize: 9.5,
                  fontWeight: FontWeight.w800,
                  letterSpacing: 0.7,
                ),
              ),
              const SizedBox(height: 5),
              Row(
                children: <Widget>[
                  Expanded(
                    flex: 6,
                    child: PopupMenuButton<EmojiStylePackSpec>(
                      key: const ValueKey<String>('emoji_picker_style_pack_dropdown'),
                      onSelected: _selectPack,
                      itemBuilder: (BuildContext _) => kEmojiStylePacks
                          .map((EmojiStylePackSpec p) {
                        final bool locked =
                            p.downloadable && !widget.installedPackIds.contains(p.id);
                        return PopupMenuItem<EmojiStylePackSpec>(
                          value: p,
                          child: Row(
                            children: <Widget>[
                              Expanded(
                                child: Text(
                                  p.label,
                                  maxLines: 1,
                                  overflow: TextOverflow.ellipsis,
                                  style: TextStyle(
                                    fontSize: 12,
                                    fontWeight: p.id == _selectedPackId
                                        ? FontWeight.w800
                                        : FontWeight.w500,
                                  ),
                                ),
                              ),
                              if (locked) ...<Widget>[
                                const SizedBox(width: 6),
                                Icon(Icons.lock_rounded, size: 13, color: amber),
                              ],
                            ],
                          ),
                        );
                      }).toList(growable: false),
                      child: Container(
                        height: 36,
                        padding: const EdgeInsets.symmetric(horizontal: 10),
                        decoration: BoxDecoration(
                          color: g.cardSurface,
                          borderRadius: BorderRadius.circular(8),
                          border: Border.all(color: g.borderGlass),
                        ),
                        child: Row(
                          children: <Widget>[
                            Expanded(
                              child: Text(
                                _activePack.label,
                                maxLines: 1,
                                overflow: TextOverflow.ellipsis,
                                style: TextStyle(
                                  color: g.textPrimary,
                                  fontSize: 11.5,
                                  fontWeight: FontWeight.w700,
                                ),
                              ),
                            ),
                            Icon(Icons.arrow_drop_down_rounded, size: 18, color: g.textSecondary),
                          ],
                        ),
                      ),
                    ),
                  ),
                  const SizedBox(width: 8),
                  Expanded(
                    flex: 5,
                    child: SizedBox(
                      height: 36,
                      child: TextField(
                        key: const ValueKey<String>('emoji_picker_search_input'),
                        onChanged: (String v) => setState(() => _searchQuery = v),
                        style: TextStyle(color: g.textPrimary, fontSize: 12),
                        decoration: InputDecoration(
                          isDense: true,
                          hintText: 'Search...',
                          hintStyle: TextStyle(color: g.textMuted, fontSize: 11.5),
                          prefixIcon: Icon(Icons.search_rounded, size: 15, color: g.textMuted),
                          filled: true,
                          fillColor: g.cardSurface,
                          contentPadding: const EdgeInsets.symmetric(horizontal: 8, vertical: 8),
                          border: OutlineInputBorder(
                            borderRadius: BorderRadius.circular(8),
                            borderSide: BorderSide(color: g.borderGlass),
                          ),
                          focusedBorder: OutlineInputBorder(
                            borderRadius: BorderRadius.circular(8),
                            borderSide: BorderSide(color: amber),
                          ),
                        ),
                      ),
                    ),
                  ),
                ],
              ),
              if (_packNotice.isNotEmpty) ...<Widget>[
                const SizedBox(height: 6),
                Text(
                  _packNotice,
                  style: TextStyle(color: amber, fontSize: 10.5, fontWeight: FontWeight.w600),
                ),
              ],
              const SizedBox(height: 10),
              SingleChildScrollView(
                scrollDirection: Axis.horizontal,
                child: Row(
                  children: EmojiPickerCategory.values.map((EmojiPickerCategory c) {
                    final bool active = c == _category && _searchQuery.trim().isEmpty;
                    return Padding(
                      padding: const EdgeInsetsDirectional.only(end: 5),
                      child: InkWell(
                        key: ValueKey<String>('emoji_cat_${c.name}'),
                        onTap: () => setState(() {
                          _searchQuery = '';
                          _category = c;
                        }),
                        borderRadius: BorderRadius.circular(7),
                        child: Container(
                          padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 5),
                          decoration: BoxDecoration(
                            color: active ? amber.withValues(alpha: 0.16) : g.cardSurface,
                            borderRadius: BorderRadius.circular(7),
                            border: Border.all(
                              color: active ? amber : g.borderGlass,
                            ),
                          ),
                          child: Text(c.badge, style: const TextStyle(fontSize: 14)),
                        ),
                      ),
                    );
                  }).toList(growable: false),
                ),
              ),
              const SizedBox(height: 10),
              Expanded(
                child: tiles.isEmpty
                    ? Center(
                        child: Text(
                          'No matching emojis',
                          style: TextStyle(color: g.textMuted, fontSize: 12),
                        ),
                      )
                    : GridView.builder(
                        gridDelegate: const SliverGridDelegateWithMaxCrossAxisExtent(
                          maxCrossAxisExtent: 64,
                          mainAxisSpacing: 8,
                          crossAxisSpacing: 8,
                        ),
                        itemCount: tiles.length,
                        itemBuilder: (BuildContext _, int i) {
                          final EmojiCatalogTile tile = tiles[i];
                          final bool fav = _favorites.contains(tile.glyph);
                          return InkWell(
                            key: ValueKey<String>('emoji_tile_${tile.glyph}'),
                            onTap: () => Navigator.of(context).pop(tile.glyph),
                            borderRadius: BorderRadius.circular(10),
                            child: Container(
                              decoration: BoxDecoration(
                                color: g.cardSurface,
                                borderRadius: BorderRadius.circular(10),
                                border: Border.all(color: g.borderGlass),
                              ),
                              child: Stack(
                                children: <Widget>[
                                  Center(
                                    child: Text(tile.glyph, style: const TextStyle(fontSize: 22)),
                                  ),
                                  PositionedDirectional(
                                    top: 3,
                                    start: 3,
                                    child: Tooltip(
                                      message: fav ? 'Remove from favorites' : 'Add to favorites',
                                      child: Semantics(
                                        button: true,
                                        toggled: fav,
                                        label: fav ? 'Remove ${tile.glyph} from favorites' : 'Add ${tile.glyph} to favorites',
                                        child: GestureDetector(
                                          onTap: () => setState(() {
                                            if (fav) {
                                              _favorites.remove(tile.glyph);
                                            } else {
                                              _favorites.add(tile.glyph);
                                            }
                                          }),
                                          child: Icon(
                                            fav ? Icons.star_rounded : Icons.star_border_rounded,
                                            size: 12,
                                            color: fav ? amber : g.textMuted,
                                          ),
                                        ),
                                      ),
                                    ),
                                  ),
                                ],
                              ),
                            ),
                          );
                        },
                      ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
