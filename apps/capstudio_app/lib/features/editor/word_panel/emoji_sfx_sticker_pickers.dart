// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Offline CLDR Emoji, Studio SFX & Custom Sticker Picker Sheet
// Module:      apps/capstudio_app/lib/features/editor/word_panel/emoji_sfx_sticker_pickers.dart
// Purpose:     3-tab Liquid Glass media picker for 153-language offline CLDR
//              emojis (English/Hindi/Hinglish), 54 categorized studio SFX,
//              and 8 bundled custom PNG stickers.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; strictly <460 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../../../core/assets/cldr_emoji_repository.dart';
import '../../../core/theme/studio_glass.dart';

/// Active tab inside [StudioMediaPickerSheet].
enum StudioMediaPickerTab {
  emojis('CLDR Emojis', Icons.emoji_emotions_rounded),
  sfx('Studio SFX', Icons.graphic_eq_rounded),
  stickers('Stickers', Icons.auto_awesome_rounded);

  const StudioMediaPickerTab(this.label, this.icon);
  final String label;
  final IconData icon;
}

/// Descriptor for one bundled Studio SFX sound.
class StudioSfxItem {
  const StudioSfxItem({required this.id, required this.label, required this.category, required this.assetPath});
  final String id;
  final String label;
  final String category;
  final String assetPath;
}

/// Descriptor for one bundled Custom Sticker PNG.
class StudioStickerItem {
  const StudioStickerItem({required this.id, required this.label, required this.assetPath});
  final String id;
  final String label;
  final String assetPath;
}

/// 8 bundled PNG custom stickers under `assets/custom_stickers/`.
const List<StudioStickerItem> kBundledStudioStickers = <StudioStickerItem>[
  StudioStickerItem(id: 'fire_trending', label: 'Fire Trending', assetPath: 'assets/custom_stickers/fire_trending.png'),
  StudioStickerItem(id: 'hundred_points', label: '100 Points', assetPath: 'assets/custom_stickers/hundred_points.png'),
  StudioStickerItem(id: 'red_arrow_down', label: 'Red Arrow', assetPath: 'assets/custom_stickers/red_arrow_down.png'),
  StudioStickerItem(id: 'sound_wave', label: 'Sound Wave', assetPath: 'assets/custom_stickers/sound_wave.png'),
  StudioStickerItem(id: 'star_sparkle', label: 'Star Sparkle', assetPath: 'assets/custom_stickers/star_sparkle.png'),
  StudioStickerItem(id: 'subscribe_button', label: 'Subscribe', assetPath: 'assets/custom_stickers/subscribe_button.png'),
  StudioStickerItem(id: 'verified_badge', label: 'Verified', assetPath: 'assets/custom_stickers/verified_badge.png'),
  StudioStickerItem(id: 'warning_alert', label: 'Warning Alert', assetPath: 'assets/custom_stickers/warning_alert.png'),
];

const List<(String, String, String)> _kRawSfxSpecs = <(String, String, String)>[
  ('whoosh', 'whoosh.wav', 'Whoosh'), ('whoosh_fast', 'whoosh_fast.wav', 'Whoosh'), ('whoosh_slow', 'whoosh_slow.wav', 'Whoosh'),
  ('swoosh_mp3', 'swoosh.mp3', 'Whoosh'), ('swish_futuristic', 'swish_futuristic.wav', 'Whoosh'), ('swipe_left', 'swipe_left.wav', 'Whoosh'),
  ('swipe_right', 'swipe_right.wav', 'Whoosh'), ('sweep', 'sweep.wav', 'Whoosh'), ('sweep_up', 'sweep_up.wav', 'Whoosh'),
  ('sweep_down', 'sweep_down.wav', 'Whoosh'), ('pop', 'pop.wav', 'Pop'), ('pop_mp3', 'pop.mp3', 'Pop'),
  ('pop_deep', 'pop_deep.wav', 'Pop'), ('bubble_mp3', 'bubble.mp3', 'Pop'), ('boing', 'boing.wav', 'Pop'),
  ('bounce', 'bounce.wav', 'Pop'), ('squeak', 'squeak.wav', 'Pop'), ('blip', 'blip.wav', 'UI'),
  ('blip_mp3', 'blip.mp3', 'UI'), ('click_mp3', 'click.mp3', 'UI'), ('tap_mp3', 'tap.mp3', 'UI'),
  ('type_mp3', 'type.mp3', 'UI'), ('shutter_mp3', 'shutter.mp3', 'UI'), ('ping', 'ping.wav', 'UI'),
  ('ding', 'ding.wav', 'UI'), ('bell', 'bell.wav', 'Chime'), ('chime', 'chime.wav', 'Chime'),
  ('chime_mp3', 'chime.mp3', 'Chime'), ('synth_chime', 'synth_chime.wav', 'Chime'), ('sparkle', 'sparkle.wav', 'Chime'),
  ('sparkle_magical', 'sparkle_magical.wav', 'Chime'), ('coin', 'coin.wav', 'Game'), ('correct', 'correct.wav', 'Game'),
  ('wrong', 'wrong.wav', 'Game'), ('fail', 'fail.wav', 'Game'), ('game_over', 'game_over.wav', 'Game'),
  ('level_up', 'level_up.wav', 'Game'), ('power_up', 'power_up.wav', 'Game'), ('laser_shot', 'laser_shot.wav', 'Game'),
  ('boom', 'boom.wav', 'Impact'), ('heavy_impact', 'heavy_impact.wav', 'Impact'), ('punch', 'punch.wav', 'Impact'),
  ('thud', 'thud.wav', 'Impact'), ('stamp', 'stamp.wav', 'Impact'), ('drop', 'drop.wav', 'Impact'),
  ('drop_bass', 'drop_bass.wav', 'Impact'), ('cymbal_swell', 'cymbal_swell.wav', 'Transition'), ('rise', 'rise.wav', 'Transition'),
  ('reverse', 'reverse.wav', 'Transition'), ('tape_stop', 'tape_stop.wav', 'Transition'), ('tension', 'tension.wav', 'Transition'),
  ('glitch', 'glitch.wav', 'Transition'), ('echo', 'echo.wav', 'Transition'), ('riser_subtle', 'rise.wav', 'Transition'),
];

String _humanizeSfxId(String id) => id
    .replaceAll('_mp3', ' (MP3)')
    .split('_')
    .map((String w) => w.isEmpty ? w : '${w[0].toUpperCase()}${w.substring(1)}')
    .join(' ');

/// Complete catalog of 54 categorized studio SFX sounds.
final List<StudioSfxItem> kStudioSfxCatalog = List<StudioSfxItem>.unmodifiable(
  _kRawSfxSpecs.map(((String, String, String) s) =>
      StudioSfxItem(id: s.$1, label: _humanizeSfxId(s.$1), category: s.$3, assetPath: 'assets/sfx/${s.$2}')),
);

const List<CldrEmojiMatch> _kStarterEmojis = <CldrEmojiMatch>[
  CldrEmojiMatch(codepoint: '1f525', glyph: '🔥', name: 'fire', keywords: <String>['fire'], score: 100),
  CldrEmojiMatch(codepoint: '1f4af', glyph: '💯', name: 'hundred points', keywords: <String>['100'], score: 100),
  CldrEmojiMatch(codepoint: '2728', glyph: '✨', name: 'sparkles', keywords: <String>['sparkle'], score: 100),
  CldrEmojiMatch(codepoint: '1f680', glyph: '🚀', name: 'rocket', keywords: <String>['launch'], score: 100),
  CldrEmojiMatch(codepoint: '1f3af', glyph: '🎯', name: 'bullseye', keywords: <String>['target'], score: 100),
  CldrEmojiMatch(codepoint: '1f44f', glyph: '👏', name: 'clapping hands', keywords: <String>['clap'], score: 100),
  CldrEmojiMatch(codepoint: '2764', glyph: '❤️', name: 'red heart', keywords: <String>['love'], score: 100),
  CldrEmojiMatch(codepoint: '1f602', glyph: '😂', name: 'tears of joy', keywords: <String>['laugh'], score: 100),
  CldrEmojiMatch(codepoint: '1f4a1', glyph: '💡', name: 'light bulb', keywords: <String>['idea'], score: 100),
  CldrEmojiMatch(codepoint: '26a1', glyph: '⚡', name: 'high voltage', keywords: <String>['zap'], score: 100),
  CldrEmojiMatch(codepoint: '1f3ac', glyph: '🎬', name: 'clapper board', keywords: <String>['video'], score: 100),
  CldrEmojiMatch(codepoint: '1f399', glyph: '🎙️', name: 'studio mic', keywords: <String>['mic'], score: 100),
];

/// Liquid Glass 3-tab picker for CLDR Emojis, Studio SFX, and Custom Stickers.
class StudioMediaPickerSheet extends StatefulWidget {
  const StudioMediaPickerSheet({
    super.key,
    this.initialTab = StudioMediaPickerTab.emojis,
    this.emojiRepository,
    this.onSelectEmoji,
    this.onSelectSfx,
    this.onPreviewSfx,
    this.onSelectSticker,
    this.onClose,
  });

  final StudioMediaPickerTab initialTab;
  final CldrEmojiRepository? emojiRepository;
  final ValueChanged<CldrEmojiMatch>? onSelectEmoji;
  final ValueChanged<StudioSfxItem>? onSelectSfx;
  final ValueChanged<StudioSfxItem>? onPreviewSfx;
  final ValueChanged<StudioStickerItem>? onSelectSticker;
  final VoidCallback? onClose;

  @override
  State<StudioMediaPickerSheet> createState() => _StudioMediaPickerSheetState();
}

class _StudioMediaPickerSheetState extends State<StudioMediaPickerSheet> {
  static const List<({String code, String label})> _quickLocales = <({String code, String label})>[
    (code: 'en', label: 'EN'), (code: 'hi', label: 'हिन्दी'), (code: 'hi-Latn', label: 'Hinglish'),
  ];
  static const List<String> _sfxCategories = <String>['All', 'Whoosh', 'Pop', 'UI', 'Chime', 'Game', 'Impact', 'Transition'];

  late final CldrEmojiRepository _emojiRepo;
  late StudioMediaPickerTab _activeTab;
  final TextEditingController _emojiQueryCtrl = TextEditingController();
  final TextEditingController _sfxQueryCtrl = TextEditingController();
  String _emojiLocale = 'en';
  String _sfxCategory = 'All';
  List<CldrEmojiMatch> _emojiResults = _kStarterEmojis;
  bool _emojiLoading = false;
  int _localeCount = 153;
  int _emojiSearchSeq = 0;

  @override
  void initState() {
    super.initState();
    _activeTab = widget.initialTab;
    _emojiRepo = widget.emojiRepository ?? CldrEmojiRepository(byteLoader: _bundleByteLoader);
    _loadLocaleCount();
  }

  @override
  void dispose() {
    _emojiQueryCtrl.dispose();
    _sfxQueryCtrl.dispose();
    super.dispose();
  }

  static Future<Uint8List?> _bundleByteLoader(String assetPath) async {
    try {
      final ByteData data = await rootBundle.load(assetPath);
      return data.buffer.asUint8List(data.offsetInBytes, data.lengthInBytes);
    } catch (_) {
      return null;
    }
  }

  Future<void> _loadLocaleCount() async {
    final List<CldrLocaleInfo> locales = await _emojiRepo.loadLocales();
    if (mounted && locales.isNotEmpty) setState(() => _localeCount = locales.length);
  }

  Future<void> _runEmojiSearch(String rawQuery) async {
    final int seq = ++_emojiSearchSeq;
    final String q = rawQuery.trim();
    if (q.isEmpty) {
      if (mounted) setState(() { _emojiResults = _kStarterEmojis; _emojiLoading = false; });
      return;
    }
    setState(() => _emojiLoading = true);
    final List<CldrEmojiMatch> hits = await _emojiRepo.search(q, localeCode: _emojiLocale, limit: 24);
    if (!mounted || seq != _emojiSearchSeq) return;
    setState(() { _emojiResults = hits; _emojiLoading = false; });
  }

  List<StudioSfxItem> get _filteredSfx {
    final String q = _sfxQueryCtrl.text.trim().toLowerCase();
    return kStudioSfxCatalog.where((StudioSfxItem item) {
      if (_sfxCategory != 'All' && item.category != _sfxCategory) return false;
      return q.isEmpty || item.label.toLowerCase().contains(q) || item.category.toLowerCase().contains(q) || item.id.toLowerCase().contains(q);
    }).toList(growable: false);
  }

  BoxDecoration _tileBox({double radius = 10}) => BoxDecoration(
        color: Colors.white.withValues(alpha: 0.05),
        borderRadius: BorderRadius.circular(radius),
        border: Border.all(color: StudioTokens.borderGlass, width: 0.8),
      );

  @override
  Widget build(BuildContext context) {
    return StudioGlassPanel(
      key: const ValueKey<String>('studio_media_picker_sheet'),
      radius: 20,
      padding: const EdgeInsets.all(10),
      color: StudioTokens.bgWindow,
      borderColor: StudioTokens.borderSpecular,
      glow: true,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          Row(
            children: <Widget>[
              const Icon(Icons.layers_rounded, size: 15, color: StudioTokens.accentCyan),
              const SizedBox(width: 6),
              const Expanded(
                child: Text('Media Picker', maxLines: 1, overflow: TextOverflow.ellipsis,
                    style: TextStyle(color: StudioTokens.textPrimary, fontSize: 13, fontWeight: FontWeight.w700)),
              ),
              if (widget.onClose != null)
                StudioGlassActionChip(key: const ValueKey<String>('media_picker_close_btn'), icon: Icons.close_rounded, tooltip: 'Close Picker', onTap: widget.onClose),
            ],
          ),
          const SizedBox(height: 6),
          SingleChildScrollView(
            scrollDirection: Axis.horizontal,
            child: StudioSegmentedControl<StudioMediaPickerTab>(
              compact: true,
              selected: _activeTab,
              onChanged: (StudioMediaPickerTab t) => setState(() => _activeTab = t),
              items: StudioMediaPickerTab.values
                  .map((StudioMediaPickerTab t) => StudioSegmentItem<StudioMediaPickerTab>(value: t, label: t.label, icon: t.icon))
                  .toList(growable: false),
            ),
          ),
          const SizedBox(height: 6),
          Expanded(
            child: switch (_activeTab) {
              StudioMediaPickerTab.emojis => _buildEmojiTab(),
              StudioMediaPickerTab.sfx => _buildSfxTab(),
              StudioMediaPickerTab.stickers => _buildStickersTab(),
            },
          ),
        ],
      ),
    );
  }

  Widget _buildSearchField(Key key, TextEditingController ctrl, String hint, ValueChanged<String> onChanged) {
    final OutlineInputBorder b = OutlineInputBorder(borderRadius: BorderRadius.circular(10), borderSide: const BorderSide(color: StudioTokens.borderGlass));
    return TextField(
      key: key,
      controller: ctrl,
      onChanged: onChanged,
      style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 11.5),
      decoration: InputDecoration(
        isDense: true,
        hintText: hint,
        hintStyle: const TextStyle(color: StudioTokens.textMuted, fontSize: 11),
        prefixIcon: const Icon(Icons.search_rounded, size: 14, color: StudioTokens.textMuted),
        filled: true,
        fillColor: Colors.white.withValues(alpha: 0.06),
        contentPadding: const EdgeInsets.symmetric(horizontal: 8, vertical: 7),
        border: b,
        enabledBorder: b,
      ),
    );
  }

  Widget _buildEmojiTab() {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        _buildSearchField(const ValueKey<String>('picker_emoji_search_field'), _emojiQueryCtrl, 'Search $_localeCount languages (fire, आग, dil)...', _runEmojiSearch),
        const SizedBox(height: 5),
        SingleChildScrollView(
          scrollDirection: Axis.horizontal,
          child: Row(
            children: <Widget>[
              for (final ({String code, String label}) loc in _quickLocales) ...<Widget>[
                StudioGlassActionChip(
                  key: ValueKey<String>('picker_locale_${loc.code}'),
                  icon: Icons.translate_rounded,
                  label: loc.label,
                  active: _emojiLocale == loc.code,
                  onTap: () { setState(() => _emojiLocale = loc.code); _runEmojiSearch(_emojiQueryCtrl.text); },
                ),
                const SizedBox(width: 5),
              ],
              StudioBadgePill(label: '$_localeCount Languages', accent: StudioTokens.accentViolet),
            ],
          ),
        ),
        const SizedBox(height: 6),
        Expanded(
          child: _emojiLoading
              ? const Center(child: CircularProgressIndicator(strokeWidth: 2))
              : _emojiResults.isEmpty
                  ? const Center(child: Text('No matching emojis', style: TextStyle(color: StudioTokens.textMuted, fontSize: 11)))
                  : LayoutBuilder(
                      builder: (BuildContext _, BoxConstraints c) => GridView.builder(
                        itemCount: _emojiResults.length,
                        gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: (c.maxWidth / 72).floor().clamp(1, 8), mainAxisSpacing: 6, crossAxisSpacing: 6),
                        itemBuilder: (BuildContext _, int i) {
                          final CldrEmojiMatch m = _emojiResults[i];
                          return InkWell(
                            key: ValueKey<String>('picker_emoji_${m.codepoint}'),
                            onTap: () => widget.onSelectEmoji?.call(m),
                            borderRadius: BorderRadius.circular(10),
                            child: Container(
                              padding: const EdgeInsets.all(4),
                              decoration: _tileBox(),
                              child: Column(
                                mainAxisAlignment: MainAxisAlignment.center,
                                children: <Widget>[
                                  Flexible(child: FittedBox(fit: BoxFit.scaleDown, child: Text(m.glyph, style: const TextStyle(fontSize: 22)))),
                                  Text(m.name, maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(color: StudioTokens.textMuted, fontSize: 9)),
                                ],
                              ),
                            ),
                          );
                        },
                      ),
                    ),
        ),
      ],
    );
  }

  Widget _buildSfxTab() {
    final List<StudioSfxItem> items = _filteredSfx;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        _buildSearchField(const ValueKey<String>('picker_sfx_search_field'), _sfxQueryCtrl, 'Filter ${kStudioSfxCatalog.length} studio SFX...', (_) => setState(() {})),
        const SizedBox(height: 5),
        SingleChildScrollView(
          scrollDirection: Axis.horizontal,
          child: Row(
            children: <Widget>[
              for (final String cat in _sfxCategories) ...<Widget>[
                StudioGlassActionChip(key: ValueKey<String>('picker_sfx_cat_$cat'), icon: Icons.music_note_rounded, label: cat, active: _sfxCategory == cat, onTap: () => setState(() => _sfxCategory = cat)),
                const SizedBox(width: 5),
              ],
            ],
          ),
        ),
        const SizedBox(height: 6),
        Expanded(
          child: items.isEmpty
              ? const Center(child: Text('No matching SFX', style: TextStyle(color: StudioTokens.textMuted, fontSize: 11)))
              : ListView.separated(
                  itemCount: items.length,
                  separatorBuilder: (BuildContext _, int _) => const SizedBox(height: 5),
                  itemBuilder: (BuildContext _, int i) {
                    final StudioSfxItem item = items[i];
                    return Container(
                      key: ValueKey<String>('picker_sfx_item_${item.id}'),
                      padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 5),
                      decoration: _tileBox(),
                      child: Row(
                        children: <Widget>[
                          StudioGlassActionChip(key: ValueKey<String>('picker_sfx_preview_${item.id}'), icon: Icons.play_arrow_rounded, tooltip: 'Preview ${item.label}', onTap: () => widget.onPreviewSfx?.call(item)),
                          const SizedBox(width: 6),
                          Expanded(
                            child: Column(
                              crossAxisAlignment: CrossAxisAlignment.start,
                              mainAxisSize: MainAxisSize.min,
                              children: <Widget>[
                                Text(item.label, maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 11, fontWeight: FontWeight.w600)),
                                Text(item.category, maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(color: StudioTokens.textMuted, fontSize: 9)),
                              ],
                            ),
                          ),
                          StudioGlassActionChip(key: ValueKey<String>('picker_sfx_select_${item.id}'), icon: Icons.add_rounded, accent: StudioTokens.accentMint, tooltip: 'Insert ${item.label}', onTap: () => widget.onSelectSfx?.call(item)),
                        ],
                      ),
                    );
                  },
                ),
        ),
      ],
    );
  }

  Widget _buildStickersTab() {
    return LayoutBuilder(
      builder: (BuildContext _, BoxConstraints c) => GridView.builder(
        key: const ValueKey<String>('picker_stickers_grid'),
        itemCount: kBundledStudioStickers.length,
        gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: (c.maxWidth / 100).floor().clamp(1, 4), mainAxisSpacing: 6, crossAxisSpacing: 6, childAspectRatio: 0.92),
        itemBuilder: (BuildContext _, int i) {
          final StudioStickerItem sticker = kBundledStudioStickers[i];
          return InkWell(
            key: ValueKey<String>('picker_sticker_${sticker.id}'),
            onTap: () => widget.onSelectSticker?.call(sticker),
            borderRadius: BorderRadius.circular(12),
            child: Container(
              padding: const EdgeInsets.all(6),
              decoration: _tileBox(radius: 12),
              child: Column(
                mainAxisAlignment: MainAxisAlignment.center,
                children: <Widget>[
                  Expanded(
                    child: Image.asset(
                      sticker.assetPath,
                      fit: BoxFit.contain,
                      errorBuilder: (BuildContext _, Object _, StackTrace? _) => const Icon(Icons.auto_awesome_rounded, color: StudioTokens.accentCyan, size: 22),
                    ),
                  ),
                  const SizedBox(height: 3),
                  Text(sticker.label, maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(color: StudioTokens.textSecondary, fontSize: 9.5, fontWeight: FontWeight.w600)),
                ],
              ),
            ),
          );
        },
      ),
    );
  }
}
