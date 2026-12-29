// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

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

/// Category tab inside the 5-Pack Emoji Picker dialog.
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

/// Single searchable emoji entry for the 5-Pack Emoji Picker grid.
class EmojiCatalogTile {
  const EmojiCatalogTile(this.glyph, this.keywords, this.category);
  final String glyph;
  final String keywords;
  final EmojiPickerCategory category;
}

/// Curated multilingual emoji catalog for offline instant search.
const List<EmojiCatalogTile> kEmojiPackCatalog = <EmojiCatalogTile>[
  EmojiCatalogTile('😂', 'laugh joy tears funny lol', EmojiPickerCategory.smileys),
  EmojiCatalogTile('😀', 'smile happy grin', EmojiPickerCategory.smileys),
  EmojiCatalogTile('😃', 'smile joy happy', EmojiPickerCategory.smileys),
  EmojiCatalogTile('😈', 'devil purple smirk', EmojiPickerCategory.smileys),
  EmojiCatalogTile('😉', 'wink flirt', EmojiPickerCategory.smileys),
  EmojiCatalogTile('😊', 'blush happy warm', EmojiPickerCategory.smileys),
  EmojiCatalogTile('😋', 'yum delicious tasty', EmojiPickerCategory.smileys),
  EmojiCatalogTile('😎', 'cool sunglasses boss', EmojiPickerCategory.smileys),
  EmojiCatalogTile('😏', 'smirk clever', EmojiPickerCategory.smileys),
  EmojiCatalogTile('😐', 'neutral deadpan', EmojiPickerCategory.smileys),
  EmojiCatalogTile('🔥', 'fire lit viral aag trending', EmojiPickerCategory.symbols),
  EmojiCatalogTile('💯', '100 hundred perfect', EmojiPickerCategory.symbols),
  EmojiCatalogTile('✨', 'sparkle magic shine', EmojiPickerCategory.symbols),
  EmojiCatalogTile('⚡', 'lightning fast energy zap', EmojiPickerCategory.symbols),
  EmojiCatalogTile('❤️', 'heart love red pyar', EmojiPickerCategory.symbols),
  EmojiCatalogTile('🚀', 'rocket launch growth fast', EmojiPickerCategory.travel),
  EmojiCatalogTile('🚗', 'car drive road trip', EmojiPickerCategory.travel),
  EmojiCatalogTile('✈️', 'plane flight travel', EmojiPickerCategory.travel),
  EmojiCatalogTile('🎯', 'target bullseye goal', EmojiPickerCategory.activities),
  EmojiCatalogTile('⚽', 'soccer football sport', EmojiPickerCategory.activities),
  EmojiCatalogTile('🎬', 'clapper movie video film', EmojiPickerCategory.activities),
  EmojiCatalogTile('👍', 'thumbs up yes good ok', EmojiPickerCategory.gestures),
  EmojiCatalogTile('👏', 'clap applause bravo', EmojiPickerCategory.gestures),
  EmojiCatalogTile('🙌', 'celebrate hands yay', EmojiPickerCategory.gestures),
  EmojiCatalogTile('🍔', 'burger food fastfood', EmojiPickerCategory.food),
  EmojiCatalogTile('🍕', 'pizza food slice', EmojiPickerCategory.food),
  EmojiCatalogTile('☕', 'coffee cafe morning', EmojiPickerCategory.food),
  EmojiCatalogTile('💡', 'idea lightbulb smart', EmojiPickerCategory.objects),
  EmojiCatalogTile('💰', 'money bag paisa rich', EmojiPickerCategory.objects),
  EmojiCatalogTile('🎙️', 'mic podcast audio studio', EmojiPickerCategory.objects),
  EmojiCatalogTile('🦁', 'lion king bold', EmojiPickerCategory.animals),
  EmojiCatalogTile('🐶', 'dog puppy cute', EmojiPickerCategory.animals),
];

/// Supported quick-switch emoji search locales in the picker header.
const List<(String, String)> kEmojiLangOptions = <(String, String)>[
  ('auto', 'AUTO'),
  ('en', 'EN'),
  ('hi', 'HI'),
  ('hi-Latn', 'HINGLISH'),
  ('es', 'ES'),
  ('ar', 'AR'),
  ('ja', 'JA'),
];
