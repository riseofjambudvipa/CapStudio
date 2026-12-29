// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../../core/theme/studio_glass.dart';

/// Descriptor for one of the 7 v1.0-parity Emoji Style Packs.
class EmojiStylePackSpec {
  const EmojiStylePackSpec({
    required this.id,
    required this.label,
    required this.downloadable,
  });

  final String id;
  final String label;
  final bool downloadable;
}

/// Exact 7 v1.0-parity emoji style packs (5 downloadable GitHub Release packs +
/// System Default + Noto Color Emoji Fallback).
const List<EmojiStylePackSpec> kEmojiStylePacks = <EmojiStylePackSpec>[
  EmojiStylePackSpec(id: 'systemDefault', label: 'System Default', downloadable: false),
  EmojiStylePackSpec(id: 'emoji_noto_animated', label: 'Google Noto 3D (Animated)', downloadable: true),
  EmojiStylePackSpec(id: 'emoji_noto_static', label: 'Google Noto Flat (Static)', downloadable: true),
  EmojiStylePackSpec(id: 'emoji_fluent_animated', label: 'Microsoft Fluent 3D (Animated)', downloadable: true),
  EmojiStylePackSpec(id: 'emoji_fluent_static', label: 'Microsoft Fluent Flat (Static)', downloadable: true),
  EmojiStylePackSpec(id: 'emoji_openmoji_static', label: 'OpenMoji Color (Static)', downloadable: true),
  EmojiStylePackSpec(id: 'notoColorEmoji', label: 'Noto Color Emoji (Fallback)', downloadable: false),
];

/// Category tab inside [EmojiPackPickerDialog].
enum EmojiPickerCategory {
  recent('Recent', '🕒'),
  favorites('Favorites', '⭐'),
  smileys('Smileys', '😀'),
  gestures('People', '👍'),
  animals('Animals', '🦁'),
  food('Food', '🍔'),
  activities('Activities', '⚽'),
  travel('Travel', '🚗'),
  objects('Objects', '💡'),
  symbols('Symbols', '✨');

  const EmojiPickerCategory(this.label, this.badge);
  final String label;
  final String badge;
}

class _EmojiTile {
  const _EmojiTile(this.glyph, this.keywords, this.category);
  final String glyph;
  final String keywords;
  final EmojiPickerCategory category;
}

const List<_EmojiTile> _kEmojiCatalog = <_EmojiTile>[
  _EmojiTile('😂', 'laugh joy tears funny lol', EmojiPickerCategory.smileys),
  _EmojiTile('😀', 'smile happy grin', EmojiPickerCategory.smileys),
  _EmojiTile('😃', 'smile joy happy', EmojiPickerCategory.smileys),
  _EmojiTile('😈', 'devil purple smirk', EmojiPickerCategory.smileys),
  _EmojiTile('😉', 'wink flirt', EmojiPickerCategory.smileys),
  _EmojiTile('😊', 'blush happy warm', EmojiPickerCategory.smileys),
  _EmojiTile('😋', 'yum delicious tasty', EmojiPickerCategory.smileys),
  _EmojiTile('😎', 'cool sunglasses boss', EmojiPickerCategory.smileys),
  _EmojiTile('😏', 'smirk clever', EmojiPickerCategory.smileys),
  _EmojiTile('😐', 'neutral deadpan', EmojiPickerCategory.smileys),
  _EmojiTile('🔥', 'fire lit viral aag trending', EmojiPickerCategory.symbols),
  _EmojiTile('💯', '100 hundred perfect', EmojiPickerCategory.symbols),
  _EmojiTile('✨', 'sparkle magic shine', EmojiPickerCategory.symbols),
  _EmojiTile('⚡', 'lightning fast energy zap', EmojiPickerCategory.symbols),
  _EmojiTile('❤️', 'heart love red pyar', EmojiPickerCategory.symbols),
  _EmojiTile('🚀', 'rocket launch growth fast', EmojiPickerCategory.travel),
  _EmojiTile('🚗', 'car drive road trip', EmojiPickerCategory.travel),
  _EmojiTile('✈️', 'plane flight travel', EmojiPickerCategory.travel),
  _EmojiTile('🎯', 'target bullseye goal', EmojiPickerCategory.activities),
  _EmojiTile('⚽', 'soccer football sport', EmojiPickerCategory.activities),
  _EmojiTile('🎬', 'clapper movie video film', EmojiPickerCategory.activities),
  _EmojiTile('👍', 'thumbs up yes good ok', EmojiPickerCategory.gestures),
  _EmojiTile('👏', 'clap applause bravo', EmojiPickerCategory.gestures),
  _EmojiTile('🙌', 'celebrate hands yay', EmojiPickerCategory.gestures),
  _EmojiTile('🍔', 'burger food fastfood', EmojiPickerCategory.food),
  _EmojiTile('🍕', 'pizza food slice', EmojiPickerCategory.food),
  _EmojiTile('☕', 'coffee cafe morning', EmojiPickerCategory.food),
  _EmojiTile('💡', 'idea lightbulb smart', EmojiPickerCategory.objects),
  _EmojiTile('💰', 'money bag paisa rich', EmojiPickerCategory.objects),
  _EmojiTile('🎙️', 'mic podcast audio studio', EmojiPickerCategory.objects),
  _EmojiTile('🦁', 'lion king bold', EmojiPickerCategory.animals),
  _EmojiTile('🐶', 'dog puppy cute', EmojiPickerCategory.animals),
];

const List<(String, String)> _kLangOptions = <(String, String)>[
  ('auto', 'AUTO'),
  ('en', 'EN'),
  ('hi', 'HI'),
  ('hi-Latn', 'HINGLISH'),
  ('es', 'ES'),
  ('ar', 'AR'),
  ('ja', 'JA'),
];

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
    for (final (String code, String badge) in _kLangOptions) {
      if (code == _selectedLang) return badge;
    }
    return 'AUTO';
  }

  List<_EmojiTile> get _filteredTiles {
    final String q = _searchQuery.trim().toLowerCase();
    if (q.isNotEmpty) {
      return _kEmojiCatalog
          .where((_EmojiTile t) => t.keywords.contains(q) || t.glyph == q)
          .toList(growable: false);
    }
    if (_category == EmojiPickerCategory.recent) {
      return _recent
          .map((String g) => _EmojiTile(g, '', EmojiPickerCategory.recent))
          .toList(growable: false);
    }
    if (_category == EmojiPickerCategory.favorites) {
      return _favorites
          .map((String g) => _EmojiTile(g, '', EmojiPickerCategory.favorites))
          .toList(growable: false);
    }
    return _kEmojiCatalog
        .where((_EmojiTile t) => t.category == _category)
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
    final Color amber = StudioTokens.accentAmber;
    final List<_EmojiTile> tiles = _filteredTiles;

    return Dialog(
      key: const ValueKey<String>('emoji_pack_picker_dialog'),
      backgroundColor: const Color(0xFF141418),
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(16),
        side: const BorderSide(color: StudioTokens.borderGlass),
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
                  const Expanded(
                    child: Text(
                      'SELECT EMOJI',
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        color: StudioTokens.textPrimary,
                        fontSize: 13.5,
                        fontWeight: FontWeight.w900,
                        letterSpacing: 0.9,
                      ),
                    ),
                  ),
                  PopupMenuButton<String>(
                    key: const ValueKey<String>('emoji_picker_lang_btn'),
                    onSelected: (String code) => setState(() => _selectedLang = code),
                    itemBuilder: (BuildContext _) => _kLangOptions
                        .map(
                          ((String, String) l) => PopupMenuItem<String>(
                            value: l.$1,
                            child: Text('${l.$2} (${l.$1})'),
                          ),
                        )
                        .toList(growable: false),
                    child: Container(
                      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                      decoration: BoxDecoration(
                        color: StudioTokens.bgWindow,
                        borderRadius: BorderRadius.circular(6),
                        border: Border.all(color: StudioTokens.borderGlass),
                      ),
                      child: Row(
                        mainAxisSize: MainAxisSize.min,
                        children: <Widget>[
                          const Icon(Icons.translate_rounded, size: 13, color: StudioTokens.accentCyan),
                          const SizedBox(width: 4),
                          Text(
                            _activeLangBadge,
                            style: const TextStyle(
                              color: StudioTokens.textPrimary,
                              fontSize: 10.5,
                              fontWeight: FontWeight.w800,
                            ),
                          ),
                        ],
                      ),
                    ),
                  ),
                  const SizedBox(width: 6),
                  InkWell(
                    key: const ValueKey<String>('emoji_picker_close_btn'),
                    onTap: () => Navigator.of(context).pop(),
                    borderRadius: BorderRadius.circular(6),
                    child: const Padding(
                      padding: EdgeInsets.all(4),
                      child: Icon(Icons.close_rounded, size: 18, color: StudioTokens.textSecondary),
                    ),
                  ),
                ],
              ),
              const SizedBox(height: 12),
              const Text(
                'STYLE PACK',
                style: TextStyle(
                  color: StudioTokens.textMuted,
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
                          color: StudioTokens.bgWindow,
                          borderRadius: BorderRadius.circular(8),
                          border: Border.all(color: StudioTokens.borderGlass),
                        ),
                        child: Row(
                          children: <Widget>[
                            Expanded(
                              child: Text(
                                _activePack.label,
                                maxLines: 1,
                                overflow: TextOverflow.ellipsis,
                                style: const TextStyle(
                                  color: StudioTokens.textPrimary,
                                  fontSize: 11.5,
                                  fontWeight: FontWeight.w700,
                                ),
                              ),
                            ),
                            const Icon(Icons.arrow_drop_down_rounded, size: 18, color: StudioTokens.textSecondary),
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
                        style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 12),
                        decoration: InputDecoration(
                          isDense: true,
                          hintText: 'Search...',
                          hintStyle: const TextStyle(color: StudioTokens.textMuted, fontSize: 11.5),
                          prefixIcon: const Icon(Icons.search_rounded, size: 15, color: StudioTokens.textMuted),
                          filled: true,
                          fillColor: StudioTokens.bgWindow,
                          contentPadding: const EdgeInsets.symmetric(horizontal: 8, vertical: 8),
                          border: OutlineInputBorder(
                            borderRadius: BorderRadius.circular(8),
                            borderSide: const BorderSide(color: StudioTokens.borderGlass),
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
                      padding: const EdgeInsets.only(right: 5),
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
                            color: active ? amber.withValues(alpha: 0.16) : StudioTokens.bgWindow,
                            borderRadius: BorderRadius.circular(7),
                            border: Border.all(
                              color: active ? amber : StudioTokens.borderGlass,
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
                    ? const Center(
                        child: Text(
                          'No matching emojis',
                          style: TextStyle(color: StudioTokens.textMuted, fontSize: 12),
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
                          final _EmojiTile tile = tiles[i];
                          final bool fav = _favorites.contains(tile.glyph);
                          return InkWell(
                            key: ValueKey<String>('emoji_tile_${tile.glyph}'),
                            onTap: () => Navigator.of(context).pop(tile.glyph),
                            borderRadius: BorderRadius.circular(10),
                            child: Container(
                              decoration: BoxDecoration(
                                color: StudioTokens.bgWindow,
                                borderRadius: BorderRadius.circular(10),
                                border: Border.all(color: StudioTokens.borderGlass),
                              ),
                              child: Stack(
                                children: <Widget>[
                                  Center(
                                    child: Text(tile.glyph, style: const TextStyle(fontSize: 22)),
                                  ),
                                  Positioned(
                                    top: 3,
                                    left: 3,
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
                                        color: fav ? amber : StudioTokens.textMuted,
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
