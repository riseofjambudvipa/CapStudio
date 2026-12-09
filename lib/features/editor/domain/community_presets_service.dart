import 'dart:convert';
import 'package:collection/collection.dart';
import 'package:shared_preferences/shared_preferences.dart';
import '../../../core/logger/logger_service.dart';
import 'style_templates.dart';

/// Represents a curated pack of community/viral creator caption presets.
class CommunityPresetPack {
  final String id;
  final String title;
  final String creator;
  final String description;
  final List<String> tags;
  final String? badge;
  final int downloads;
  final List<StyleTemplate> presets;

  const CommunityPresetPack({
    required this.id,
    required this.title,
    required this.creator,
    required this.description,
    required this.tags,
    this.badge,
    required this.downloads,
    required this.presets,
  });
}

/// Service providing curated, viral community caption presets and packs.
/// Allows creators to discover, preview, and 1-click install style packs into their saved presets.
class CommunityPresetsService {
  CommunityPresetsService._();
  static final CommunityPresetsService instance = CommunityPresetsService._();

  /// Curated CapStudio signature preset packs organized by creator workflow.
  final List<CommunityPresetPack> packs = [
    CommunityPresetPack(
      id: 'cap_retention_popular',
      title: 'Viral Retention Titans',
      creator: 'CapStudio Signature',
      description: 'High-retention creator presets including Popular 1, Text Box Animation, Border Progress, and Pro Stamp.',
      tags: const ['Trending', 'Shorts', 'TikTok', 'YouTube'],
      badge: 'POPULAR 15',
      downloads: 120000,
      presets: allTemplates.where((t) => kPopularTemplateIds.contains(t.id)).toList(),
    ),
    CommunityPresetPack(
      id: 'cap_dynamic_multiline',
      title: 'Dynamic Multi-Line Studio',
      creator: 'CapStudio Signature',
      description: 'All 28 multi-line animated painter styles including Fire & Gold, Ember Soft Glow, Midnight Gold, and Liquid Morph.',
      tags: const ['Trending', 'Shorts', 'YouTube'],
      badge: 'DYNAMIC 28',
      downloads: 95400,
      presets: allTemplates.where((t) => kDynamicTemplateIds.contains(t.id)).toList(),
    ),
    CommunityPresetPack(
      id: 'cap_podcast_music',
      title: 'Thought Leader & Podcast Studio',
      creator: 'CapStudio Signature',
      description: 'All 17 rhythmic Music Equalizer styles and 8 Progress Bar overlays for podcasts, interviews, and explainers.',
      tags: const ['Podcast', 'YouTube', 'TikTok'],
      badge: 'MUSIC & PROGRESS',
      downloads: 84300,
      presets: allTemplates.where((t) => kMusicTemplateIds.contains(t.id) || kProgressTemplateIds.contains(t.id)).toList(),
    ),
    CommunityPresetPack(
      id: 'cap_cinema_gaming',
      title: 'Gaming & Streamer Hype',
      creator: 'CapStudio Signature',
      description: 'Cinema, Fantasy, and Text Effect templates including Dramatic Overlay, Impact Glow, Gamer Glitch, and 3D Shadow.',
      tags: const ['Gaming', 'Documentary', 'Shorts'],
      badge: 'CINEMA & FX',
      downloads: 76900,
      presets: allTemplates.where((t) => kCinemaTemplateIds.contains(t.id) || kFantasyTemplateIds.contains(t.id) || kTextEffectTemplateIds.contains(t.id)).toList(),
    ),
  ];

  List<CommunityPresetPack> searchPacks({String? query, String? tag}) {
    return packs.where((pack) {
      if (tag != null && tag.isNotEmpty && tag != 'All') {
        if (!pack.tags.any((t) => t.toLowerCase() == tag.toLowerCase())) {
          return false;
        }
      }
      if (query != null && query.trim().isNotEmpty) {
        final q = query.trim().toLowerCase();
        final matchTitle = pack.title.toLowerCase().contains(q);
        final matchCreator = pack.creator.toLowerCase().contains(q);
        final matchDesc = pack.description.toLowerCase().contains(q);
        final matchTag = pack.tags.any((t) => t.toLowerCase().contains(q));
        final matchPreset = pack.presets.any((p) => p.name.toLowerCase().contains(q));
        return matchTitle || matchCreator || matchDesc || matchTag || matchPreset;
      }
      return true;
    }).toList();
  }

  /// Checks if all presets in this pack are already saved in the user's custom presets.
  Future<bool> isPackInstalled(String packId) async {
    final pack = packs.firstWhereOrNull((p) => p.id == packId) ?? (packs.isNotEmpty ? packs.first : null);
    if (pack == null) return false;
    final prefs = await SharedPreferences.getInstance();
    final list = prefs.getStringList('custom_presets') ?? [];

    final installedIds = <String>{};
    for (final item in list) {
      try {
        final decoded = jsonDecode(item);
        if (decoded is Map) {
          final id = decoded['id']?.toString();
          if (id != null && id.isNotEmpty) installedIds.add(id);
        }
      } catch (e) {
        LoggerService.instance.debug('CommunityPresetsService: Failed to decode custom preset in isPackInstalled: $e');
      }
    }

    return pack.presets.every((preset) => installedIds.contains(preset.id));
  }

  /// Installs all presets from this pack into the user's custom presets with deduplication.
  /// Returns the number of newly added presets.
  Future<int> installPack(CommunityPresetPack pack) async {
    final prefs = await SharedPreferences.getInstance();
    final list = prefs.getStringList('custom_presets') ?? [];

    final existingIds = <String>{};
    for (final item in list) {
      try {
        final decoded = jsonDecode(item);
        if (decoded is Map) {
          final id = decoded['id']?.toString();
          if (id != null && id.isNotEmpty) existingIds.add(id);
        }
      } catch (e) {
        LoggerService.instance.debug('CommunityPresetsService: Failed to decode custom preset in installPack: $e');
      }
    }

    final toAdd = <String>[];
    for (final preset in pack.presets) {
      if (!existingIds.contains(preset.id)) {
        toAdd.add(jsonEncode(preset.toJson()));
      }
    }

    if (toAdd.isNotEmpty) {
      await prefs.setStringList('custom_presets', [...list, ...toAdd]);
    }

    return toAdd.length;
  }
}
