// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:io';
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:http/http.dart' as http;
import 'package:path/path.dart' as p;
import 'package:shared_preferences/shared_preferences.dart';
import '../logger/logger_service.dart';
import '../utils/app_dirs.dart';
import 'b_roll_models.dart';

/// Professional stock media service providing real-time Pexels stock video
/// and photo search, curated fallback libraries with live CDN image thumbnails,
/// and local caching for offline editing and FFmpeg timeline burning.
class StockMediaService {
  StockMediaService._internal();
  static final StockMediaService instance = StockMediaService._internal();

  static const String _keyPexelsApiKey = 'capstudio_pexels_api_key';
  static const String _pexelsVideoSearchUrl = 'https://api.pexels.com/videos/search';
  static const String _pexelsPhotoSearchUrl = 'https://api.pexels.com/v1/search';

  /// In-memory cache for downloaded local files: mediaUrl -> localFilePath
  final Map<String, String> _downloadCache = {};

  /// Returns the built-in curated stock media library.
  List<BRollStockItem> getCuratedLibrary() => curatedStockLibrary;

  /// Returns user-configured Pexels API key if present
  Future<String?> getApiKey() async {
    try {
      final prefs = await SharedPreferences.getInstance();
      return prefs.getString(_keyPexelsApiKey);
    } catch (e) {
      LoggerService.instance.debug('StockMediaService getApiKey error: $e');
      return null;
    }
  }

  /// Sets or clears the custom Pexels API key
  Future<void> setApiKey(String? key) async {
    try {
      final prefs = await SharedPreferences.getInstance();
      if (key == null || key.trim().isEmpty) {
        await prefs.remove(_keyPexelsApiKey);
      } else {
        await prefs.setString(_keyPexelsApiKey, key.trim());
      }
    } catch (e) {
      LoggerService.instance.log(
        LogLevel.warning,
        'StockMediaService',
        'Failed to save Pexels API key: $e',
      );
    }
  }

  /// Searches stock videos and photos.
  /// Queries Pexels API if an API key is provided, or queries the rich built-in
  /// curated stock library with real CDN image thumbnails.
  Future<List<BRollStockItem>> searchMedia({
    required String query,
    String mediaType = 'all', // 'video' | 'image' | 'all'
    String category = 'All',
    int perPage = 24,
    String orientation = 'portrait', // 'portrait' | 'landscape'
  }) async {
    final cleanQuery = query.trim().toLowerCase();
    final apiKey = await getApiKey();

    if (apiKey != null && apiKey.isNotEmpty && cleanQuery.isNotEmpty) {
      try {
        final apiResults = await _searchPexelsApi(
          apiKey: apiKey,
          query: cleanQuery,
          mediaType: mediaType,
          perPage: perPage,
          orientation: orientation,
        );
        if (apiResults.isNotEmpty) {
          return apiResults;
        }
      } catch (e) {
        LoggerService.instance.log(
          LogLevel.warning,
          'StockMediaService',
          'Pexels API query failed, falling back to curated library: $e',
        );
      }
    }

    // Filter local curated stock library
    final matches = curatedStockLibrary.where((item) {
      // Media type filter
      if (mediaType != 'all' && item.type != mediaType) {
        return false;
      }

      // Category filter
      if (category != 'All' && category != '🔥 Trendy') {
        if (item.category.toLowerCase() != category.toLowerCase()) {
          return false;
        }
      }

      // Query filter
      if (cleanQuery.isEmpty) return true;

      final titleMatch = item.title.toLowerCase().contains(cleanQuery);
      final tagMatch = item.tags.any((t) =>
          t.toLowerCase().contains(cleanQuery) || cleanQuery.contains(t.toLowerCase()));
      final catMatch = item.category.toLowerCase().contains(cleanQuery);
      return titleMatch || tagMatch || catMatch;
    }).toList();

    // If local curated stock library has matches, return them immediately for instant zero-lag response
    if (matches.isNotEmpty) {
      return matches;
    }

    // Query free open stock media when searching for specific keywords without curated matches
    if (cleanQuery.isNotEmpty) {
      if (mediaType == 'video' || mediaType == 'all') {
        try {
          final commonsVideos = await _searchFreeCommonsVideos(
            query: cleanQuery,
            perPage: perPage,
          );
          if (commonsVideos.isNotEmpty) {
            matches.addAll(commonsVideos);
          }
        } catch (e) { LoggerService.instance.debug('Non-fatal fallback catch: $e'); }
      }

      if (mediaType == 'image' || mediaType == 'all') {
        try {
          final commonsResults = await _searchFreeCommonsImages(
            query: cleanQuery,
            perPage: perPage,
          );
          if (commonsResults.isNotEmpty) {
            matches.addAll(commonsResults);
          }
        } catch (e) { LoggerService.instance.debug('Non-fatal fallback catch: $e'); }
      }
    }

    if (matches.isNotEmpty) {
      return matches;
    }

    // Intelligent fallback: Return top trending stock items instead of an empty screen
    return curatedStockLibrary.where((item) {
      if (mediaType != 'all' && item.type != mediaType) return false;
      return true;
    }).take(perPage).toList();
  }

  /// Downloads a remote stock media file and caches it locally in [AppDirs.support]/b_roll/
  /// Returns the absolute path to the local cached file for offline editing and FFmpeg burning.
  Future<String> downloadAndCacheStockMedia(
    BRollStockItem item, {
    void Function(double progress)? onProgress,
  }) async {
    // If it's already a local file or asset, return directly
    if (item.mediaUrl.startsWith('assets/') ||
        (!kIsWeb && File(item.mediaUrl).existsSync())) {
      return item.mediaUrl;
    }

    // Check memory cache
    if (_downloadCache.containsKey(item.mediaUrl)) {
      final cachedPath = _downloadCache[item.mediaUrl]!;
      if (!kIsWeb && File(cachedPath).existsSync()) {
        return cachedPath;
      }
    }

    // Web cannot use local filesystem, and check if AppDirs is initialized
    if (kIsWeb || !AppDirs.isInitialized) {
      return item.mediaUrl;
    }

    try {
      final bRollDir = Directory(p.join(AppDirs.support, 'b_roll'));
      if (!bRollDir.existsSync()) {
        bRollDir.createSync(recursive: true);
      }

      final ext = item.type == 'image' ? '.jpg' : '.mp4';
      final cleanId = item.id.replaceAll(RegExp(r'[^a-zA-Z0-9_-]'), '_');
      final targetFile = File(p.join(bRollDir.path, '$cleanId$ext'));

      if (targetFile.existsSync() && targetFile.lengthSync() > 1024) {
        _downloadCache[item.mediaUrl] = targetFile.path;
        return targetFile.path;
      }

      // Download chunked with guaranteed client & IOSink cleanup
      final client = http.Client();
      try {
        final request = http.Request('GET', Uri.parse(item.mediaUrl));
        final response = await client.send(request).timeout(const Duration(seconds: 20));

        if (response.statusCode >= 200 && response.statusCode < 300) {
          final totalBytes = response.contentLength ?? 0;
          int receivedBytes = 0;
          final sink = targetFile.openWrite();
          try {
            await response.stream.listen(
              (chunk) {
                sink.add(chunk);
                receivedBytes += chunk.length;
                if (totalBytes > 0 && onProgress != null) {
                  onProgress((receivedBytes / totalBytes).clamp(0.0, 1.0));
                }
              },
              cancelOnError: true,
            ).asFuture<void>();
            await sink.flush();
          } finally {
            await sink.close();
          }

          _downloadCache[item.mediaUrl] = targetFile.path;
          return targetFile.path;
        }
      } finally {
        client.close();
      }
    } catch (e) {
      LoggerService.instance.log(
        LogLevel.warning,
        'StockMediaService',
        'Failed to download stock media ${item.title}: $e',
      );
    }

    return item.mediaUrl;
  }

  /// Internal Pexels REST API client
  Future<List<BRollStockItem>> _searchPexelsApi({
    required String apiKey,
    required String query,
    required String mediaType,
    required int perPage,
    required String orientation,
  }) async {
    final headers = {'Authorization': apiKey};
    final results = <BRollStockItem>[];

    // Search videos
    if (mediaType == 'all' || mediaType == 'video') {
      final videoUri = Uri.parse('$_pexelsVideoSearchUrl?query=${Uri.encodeComponent(query)}&per_page=$perPage&orientation=$orientation');
      final res = await http.get(videoUri, headers: headers).timeout(const Duration(seconds: 12));
      if (res.statusCode == 200) {
        final rawData = jsonDecode(res.body);
        final data = rawData is Map ? Map<String, dynamic>.from(rawData) : <String, dynamic>{};
        final videos = (data['videos'] is List) ? (data['videos'] as List<dynamic>) : const <dynamic>[];
        for (final v in videos) {
          if (v is! Map<String, dynamic>) continue;
          final id = 'pexels_v_${v['id']}';
          final image = v['image'] as String? ?? '';
          final duration = (v['duration'] as num?)?.toDouble() ?? 4.0;
          final user = (v['user'] as Map<String, dynamic>?)?['name'] as String? ?? 'Pexels Creator';

          // Select best MP4 video link (prefer 1080p or 720p HD)
          final files = (v['video_files'] is List) ? (v['video_files'] as List<dynamic>) : const <dynamic>[];
          String? mediaLink;
          for (final f in files) {
            if (f is Map<String, dynamic>) {
              final link = f['link'] as String? ?? '';
              final width = (f['width'] as num?)?.toInt() ?? 0;
              if (link.isNotEmpty && (width == 1080 || width == 720 || mediaLink == null)) {
                mediaLink = link;
              }
            }
          }

          if (mediaLink != null && mediaLink.isNotEmpty) {
            results.add(BRollStockItem(
              id: id,
              title: '$user: $query',
              category: 'Pexels',
              type: 'video',
              thumbnailUrl: image,
              mediaUrl: mediaLink,
              defaultDuration: duration,
              tags: [query, 'pexels', 'video'],
            ));
          }
        }
      }
    }

    // Search photos
    if (mediaType == 'all' || mediaType == 'image') {
      final photoUri = Uri.parse('$_pexelsPhotoSearchUrl?query=${Uri.encodeComponent(query)}&per_page=$perPage&orientation=$orientation');
      final res = await http.get(photoUri, headers: headers).timeout(const Duration(seconds: 12));
      if (res.statusCode == 200) {
        final rawData = jsonDecode(res.body);
        final data = rawData is Map ? Map<String, dynamic>.from(rawData) : <String, dynamic>{};
        final photos = (data['photos'] is List) ? (data['photos'] as List<dynamic>) : const <dynamic>[];
        for (final p in photos) {
          if (p is! Map<String, dynamic>) continue;
          final id = 'pexels_p_${p['id']}';
          final photographer = p['photographer'] as String? ?? 'Pexels';
          final alt = p['alt'] as String? ?? query;
          final src = p['src'] as Map<String, dynamic>? ?? {};
          final medium = src['medium'] as String? ?? '';
          final large = src['large2x'] as String? ?? src['large'] as String? ?? medium;

          if (medium.isNotEmpty) {
            results.add(BRollStockItem(
              id: id,
              title: alt.isNotEmpty ? alt : '$photographer: $query',
              category: 'Pexels',
              type: 'image',
              thumbnailUrl: medium,
              mediaUrl: large.isNotEmpty ? large : medium,
              defaultDuration: 3.5,
              tags: [query, 'pexels', 'photo'],
            ));
          }
        }
      }
    }

    return results;
  }

  /// Searches open public domain / CC stock videos from Wikimedia Commons for real-time live results
  Future<List<BRollStockItem>> _searchFreeCommonsVideos({
    required String query,
    int perPage = 15,
  }) async {
    try {
      final uri = Uri.parse(
        'https://commons.wikimedia.org/w/api.php?action=query&generator=search&gsrsearch=${Uri.encodeComponent(query)}+filetype:video&gsrnamespace=6&gsrlimit=$perPage&prop=imageinfo&iiprop=url|mime&iiurlwidth=600&format=json&origin=*',
      );
      final resp = await http.get(uri).timeout(const Duration(seconds: 4));
      if (resp.statusCode != 200) return const [];
      final rawJson = jsonDecode(resp.body);
      final json = rawJson is Map ? Map<String, dynamic>.from(rawJson) : <String, dynamic>{};
      final queryObj = json['query'] as Map<String, dynamic>?;
      final pages = queryObj?['pages'] as Map<String, dynamic>?;
      if (pages == null || pages.isEmpty) return const [];

      final results = <BRollStockItem>[];
      for (final entry in pages.entries) {
        final page = entry.value as Map<String, dynamic>;
        final title = (page['title'] as String? ?? '').replaceFirst('File:', '');
        final imageinfo = (page['imageinfo'] is List) ? (page['imageinfo'] as List<dynamic>) : null;
        if (imageinfo == null || imageinfo.isEmpty) continue;
        final info = imageinfo.first as Map<String, dynamic>;
        final url = info['url'] as String?;
        final thumbUrl = info['thumburl'] as String? ?? url;
        final mime = info['mime'] as String? ?? '';
        if (url == null || url.isEmpty) continue;
        if (!mime.startsWith('video/') &&
            !url.endsWith('.webm') &&
            !url.endsWith('.mp4') &&
            !url.endsWith('.ogv')) {
          continue;
        }

        results.add(
          BRollStockItem(
            id: 'commons_v_${page['pageid']}',
            title: title
                .replaceAll(RegExp(r'\.[a-zA-Z0-9]+$'), '')
                .replaceAll('_', ' '),
            category: 'Free Video',
            type: 'video',
            thumbnailUrl: thumbUrl ?? url,
            mediaUrl: url,
            defaultDuration: 4.0,
            tags: [query, 'free', 'video', 'commons'],
          ),
        );
      }
      return results;
    } catch (_) {
      return const [];
    }
  }

  /// Searches open public domain / CC stock images from Wikimedia Commons for real-time live results
  Future<List<BRollStockItem>> _searchFreeCommonsImages({
    required String query,
    int perPage = 20,
  }) async {
    try {
      final uri = Uri.parse(
        'https://commons.wikimedia.org/w/api.php?action=query&generator=search&gsrsearch=${Uri.encodeComponent(query)}&gsrnamespace=6&gsrlimit=$perPage&prop=imageinfo&iiprop=url|mime&iiurlwidth=400&format=json&origin=*',
      );
      final resp = await http.get(uri).timeout(const Duration(seconds: 4));
      if (resp.statusCode != 200) return const [];
      final rawJson = jsonDecode(resp.body);
      final json = rawJson is Map ? Map<String, dynamic>.from(rawJson) : <String, dynamic>{};
      final queryObj = json['query'] as Map<String, dynamic>?;
      final pages = queryObj?['pages'] as Map<String, dynamic>?;
      if (pages == null || pages.isEmpty) return const [];

      final results = <BRollStockItem>[];
      for (final entry in pages.entries) {
        final page = entry.value as Map<String, dynamic>;
        final title = (page['title'] as String? ?? '').replaceFirst('File:', '');
        final imageinfo = (page['imageinfo'] is List) ? (page['imageinfo'] as List<dynamic>) : null;
        if (imageinfo == null || imageinfo.isEmpty) continue;
        final info = imageinfo.first as Map<String, dynamic>;
        final url = info['url'] as String?;
        final thumbUrl = info['thumburl'] as String? ?? url;
        final mime = info['mime'] as String? ?? '';
        if (url == null || url.isEmpty) continue;
        if (!mime.startsWith('image/')) continue;
        if (url.endsWith('.svg') || url.endsWith('.tif') || url.endsWith('.tiff')) continue;

        results.add(
          BRollStockItem(
            id: 'commons_${page['pageid']}',
            title: title.replaceAll(RegExp(r'\.[a-zA-Z0-9]+$'), '').replaceAll('_', ' '),
            category: 'Free',
            type: 'image',
            thumbnailUrl: thumbUrl ?? url,
            mediaUrl: url,
            defaultDuration: 3.0,
            tags: [query, 'free', 'photo', 'stock'],
          ),
        );
      }
      return results;
    } catch (_) {
      return const [];
    }
  }

  /// Master curated stock catalog with verified, high-performance CDN thumbnail images
  /// and streamable stock media across all video editing categories.
  static final List<BRollStockItem> curatedStockLibrary = [
    // ── Youth, Puzzles, Ideas & Creativity (Script Matching) ─────────
    const BRollStockItem(
      id: 'curated_younger_boy',
      title: 'Young Boy Thinking & Smiling',
      category: 'People',
      type: 'video',
      thumbnailUrl: 'https://images.pexels.com/photos/1619801/pexels-photo-1619801.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://assets.mixkit.co/videos/preview/mixkit-little-boy-smiling-and-looking-at-the-camera-42416-large.mp4',
      defaultDuration: 3.5,
      tags: ['younger', 'child', 'boy', 'kid', 'childhood', 'memories', 'youth', 'young'],
    ),
    const BRollStockItem(
      id: 'curated_childhood_play',
      title: 'Childhood Curiosity & Play',
      category: 'People',
      type: 'image',
      thumbnailUrl: 'https://images.pexels.com/photos/35537/child-children-girl-happy.jpg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://images.pexels.com/photos/35537/child-children-girl-happy.jpg?auto=compress&cs=tinysrgb&w=1260',
      defaultDuration: 3.0,
      tags: ['younger', 'child', 'girl', 'kids', 'happy', 'childhood', 'young', 'play'],
    ),
    const BRollStockItem(
      id: 'curated_solving_puzzle',
      title: 'Solving Jigsaw Puzzle Pieces',
      category: 'Growth',
      type: 'video',
      thumbnailUrl: 'https://images.pexels.com/photos/207924/pexels-photo-207924.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://assets.mixkit.co/videos/preview/mixkit-hands-placing-the-last-piece-of-a-jigsaw-puzzle-41618-large.mp4',
      defaultDuration: 3.5,
      tags: ['puzzle', 'puzzles', 'solving', 'solution', 'solve', 'pieces', 'game', 'focus'],
    ),
    const BRollStockItem(
      id: 'curated_puzzle_concept',
      title: 'Puzzle Strategy Concept',
      category: 'Growth',
      type: 'image',
      thumbnailUrl: 'https://images.pexels.com/photos/1586942/pexels-photo-1586942.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://images.pexels.com/photos/1586942/pexels-photo-1586942.jpeg?auto=compress&cs=tinysrgb&w=1260',
      defaultDuration: 3.0,
      tags: ['puzzle', 'puzzles', 'problem', 'solving', 'strategy', 'jigsaw', 'match'],
    ),
    const BRollStockItem(
      id: 'curated_building_scratch',
      title: 'Building From Scratch',
      category: 'Craft',
      type: 'video',
      thumbnailUrl: 'https://images.pexels.com/photos/1249611/pexels-photo-1249611.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://assets.mixkit.co/videos/preview/mixkit-hands-of-a-carpenter-measuring-a-piece-of-wood-41617-large.mp4',
      defaultDuration: 4.0,
      tags: ['building', 'things', 'scratch', 'craft', 'maker', 'wood', 'build', 'hands'],
    ),
    const BRollStockItem(
      id: 'curated_building_blocks',
      title: 'Creative Colorful Blocks',
      category: 'Craft',
      type: 'image',
      thumbnailUrl: 'https://images.pexels.com/photos/1314543/pexels-photo-1314543.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://images.pexels.com/photos/1314543/pexels-photo-1314543.jpeg?auto=compress&cs=tinysrgb&w=1260',
      defaultDuration: 3.0,
      tags: ['building', 'things', 'scratch', 'blocks', 'construct', 'create'],
    ),
    const BRollStockItem(
      id: 'curated_new_ideas',
      title: 'Lightbulb Inspiring New Ideas',
      category: 'Ideas',
      type: 'video',
      thumbnailUrl: 'https://images.pexels.com/photos/355952/pexels-photo-355952.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://assets.mixkit.co/videos/preview/mixkit-light-bulb-turning-on-and-off-42614-large.mp4',
      defaultDuration: 3.5,
      tags: ['ideas', 'idea', 'learning', 'inspiration', 'lightbulb', 'creative', 'concept'],
    ),
    const BRollStockItem(
      id: 'curated_learning_notebook',
      title: 'Student Learning & Notes',
      category: 'Ideas',
      type: 'video',
      thumbnailUrl: 'https://images.pexels.com/photos/301920/pexels-photo-301920.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://assets.mixkit.co/videos/preview/mixkit-hands-taking-notes-in-a-notebook-41620-large.mp4',
      defaultDuration: 3.5,
      tags: ['learning', 'ideas', 'study', 'notes', 'student', 'write', 'knowledge'],
    ),
    const BRollStockItem(
      id: 'curated_different_approaches',
      title: 'Exploring Different Approaches',
      category: 'Growth',
      type: 'image',
      thumbnailUrl: 'https://images.pexels.com/photos/691637/pexels-photo-691637.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://images.pexels.com/photos/691637/pexels-photo-691637.jpeg?auto=compress&cs=tinysrgb&w=1260',
      defaultDuration: 3.0,
      tags: ['approaches', 'trying', 'different', 'compass', 'direction', 'strategy'],
    ),
    const BRollStockItem(
      id: 'curated_sharing_others',
      title: 'Sharing Discoveries With Others',
      category: 'Business',
      type: 'video',
      thumbnailUrl: 'https://images.pexels.com/photos/3184339/pexels-photo-3184339.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://assets.mixkit.co/videos/preview/mixkit-group-of-friends-laughing-together-42417-large.mp4',
      defaultDuration: 3.5,
      tags: ['sharing', 'discovered', 'others', 'friends', 'collaborate', 'team'],
    ),
    const BRollStockItem(
      id: 'curated_curiosity_exploration',
      title: 'Curiosity & Deep Exploration',
      category: 'Growth',
      type: 'image',
      thumbnailUrl: 'https://images.pexels.com/photos/1274260/pexels-photo-1274260.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://images.pexels.com/photos/1274260/pexels-photo-1274260.jpeg?auto=compress&cs=tinysrgb&w=1260',
      defaultDuration: 3.5,
      tags: ['curiosity', 'wonder', 'explore', 'stars', 'telescope', 'discovery'],
    ),
    const BRollStockItem(
      id: 'curated_passion_art',
      title: 'Passion For Creating Art',
      category: 'Growth',
      type: 'video',
      thumbnailUrl: 'https://images.pexels.com/photos/1047540/pexels-photo-1047540.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://assets.mixkit.co/videos/preview/mixkit-artist-painting-with-vibrant-colors-42615-large.mp4',
      defaultDuration: 4.0,
      tags: ['passion', 'creating', 'art', 'artist', 'paint', 'canvas', 'creativity'],
    ),
    const BRollStockItem(
      id: 'curated_ai_digital_brain',
      title: 'AI Neural Cyber Network',
      category: 'Tech',
      type: 'video',
      thumbnailUrl: 'https://images.pexels.com/photos/8386440/pexels-photo-8386440.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://assets.mixkit.co/videos/preview/mixkit-abstract-artificial-intelligence-neural-network-42616-large.mp4',
      defaultDuration: 3.5,
      tags: ['ai', 'robot', 'neural', 'digital', 'cyber', 'futuristic', 'intelligence'],
    ),
    const BRollStockItem(
      id: 'curated_ai_cyborg_interface',
      title: 'Futuristic AI Hologram Interface',
      category: 'Tech',
      type: 'image',
      thumbnailUrl: 'https://images.pexels.com/photos/8386434/pexels-photo-8386434.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://images.pexels.com/photos/8386434/pexels-photo-8386434.jpeg?auto=compress&cs=tinysrgb&w=1260',
      defaultDuration: 3.0,
      tags: ['ai', 'hologram', 'interface', 'future', 'robot', 'cyberpunk', 'data'],
    ),
    // ── Nature & Cinematic ──────────────────────────────────────────────
    const BRollStockItem(
      id: 'curated_ocean_waves',
      title: 'Ocean Waves Drone',
      category: 'Nature',
      type: 'video',
      thumbnailUrl: 'https://images.pexels.com/photos/1001682/pexels-photo-1001682.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://assets.mixkit.co/videos/preview/mixkit-waves-in-the-water-1164-large.mp4',
      defaultDuration: 3.5,
      tags: ['ocean', 'water', 'beach', 'aerial', 'waves', 'drone', 'calm', 'nature', 'sea'],
    ),
    const BRollStockItem(
      id: 'curated_mountain_sunset',
      title: 'Mountain Sunset Horizon',
      category: 'Cinematic',
      type: 'video',
      thumbnailUrl: 'https://images.pexels.com/photos/1287145/pexels-photo-1287145.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://assets.mixkit.co/videos/preview/mixkit-forest-stream-in-the-sunlight-529-large.mp4',
      defaultDuration: 4.0,
      tags: ['mountain', 'sunset', 'cinematic', 'horizon', 'sky', 'drone', 'travel', 'nature'],
    ),
    const BRollStockItem(
      id: 'curated_forest_stream',
      title: 'Sunlight Forest Creek',
      category: 'Nature',
      type: 'video',
      thumbnailUrl: 'https://images.pexels.com/photos/414612/pexels-photo-414612.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://assets.mixkit.co/videos/preview/mixkit-forest-stream-in-the-sunlight-529-large.mp4',
      defaultDuration: 3.5,
      tags: ['forest', 'stream', 'trees', 'sunlight', 'creek', 'green', 'peace', 'nature'],
    ),
    const BRollStockItem(
      id: 'curated_neon_city',
      title: 'Neon Urban Night Lights',
      category: 'Cinematic',
      type: 'image',
      thumbnailUrl: 'https://images.pexels.com/photos/169647/pexels-photo-169647.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://images.pexels.com/photos/169647/pexels-photo-169647.jpeg?auto=compress&cs=tinysrgb&w=1260',
      defaultDuration: 3.0,
      tags: ['neon', 'city', 'urban', 'tokyo', 'night', 'cyberpunk', 'lights', 'street'],
    ),

    // ── Tech & Software ────────────────────────────────────────────────
    const BRollStockItem(
      id: 'curated_developer_code',
      title: 'Software Developer Coding',
      category: 'Tech',
      type: 'video',
      thumbnailUrl: 'https://images.pexels.com/photos/1181244/pexels-photo-1181244.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://assets.mixkit.co/videos/preview/mixkit-hands-of-a-man-working-on-a-computer-1606-large.mp4',
      defaultDuration: 3.5,
      tags: ['code', 'coding', 'developer', 'software', 'technology', 'computer', 'programming', 'laptop', 'tech'],
    ),
    const BRollStockItem(
      id: 'curated_server_datacenter',
      title: 'Data Center AI Cloud',
      category: 'Tech',
      type: 'image',
      thumbnailUrl: 'https://images.pexels.com/photos/373543/pexels-photo-373543.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://images.pexels.com/photos/373543/pexels-photo-373543.jpeg?auto=compress&cs=tinysrgb&w=1260',
      defaultDuration: 3.0,
      tags: ['server', 'cloud', 'datacenter', 'ai', 'network', 'database', 'cyber', 'tech'],
    ),
    const BRollStockItem(
      id: 'curated_code_syntax',
      title: 'Dark IDE Code Syntax',
      category: 'Tech',
      type: 'image',
      thumbnailUrl: 'https://images.pexels.com/photos/3861969/pexels-photo-3861969.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://images.pexels.com/photos/3861969/pexels-photo-3861969.jpeg?auto=compress&cs=tinysrgb&w=1260',
      defaultDuration: 3.0,
      tags: ['code', 'ide', 'editor', 'syntax', 'javascript', 'python', 'flutter', 'programming'],
    ),

    // ── Business & Growth ──────────────────────────────────────────────
    const BRollStockItem(
      id: 'curated_business_deal',
      title: 'Corporate Deal & Handshake',
      category: 'Business',
      type: 'image',
      thumbnailUrl: 'https://images.pexels.com/photos/3184292/pexels-photo-3184292.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://images.pexels.com/photos/3184292/pexels-photo-3184292.jpeg?auto=compress&cs=tinysrgb&w=1260',
      defaultDuration: 3.0,
      tags: ['business', 'deal', 'handshake', 'meeting', 'office', 'contract', 'corporate', 'partner'],
    ),
    const BRollStockItem(
      id: 'curated_rocket_launch',
      title: 'Rocket Speed & Launch',
      category: 'Growth',
      type: 'image',
      thumbnailUrl: 'https://images.pexels.com/photos/256381/pexels-photo-256381.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://images.pexels.com/photos/256381/pexels-photo-256381.jpeg?auto=compress&cs=tinysrgb&w=1260',
      defaultDuration: 3.5,
      tags: ['rocket', 'launch', 'growth', 'speed', 'scale', 'fast', 'startup', 'space'],
    ),
    const BRollStockItem(
      id: 'curated_team_meeting',
      title: 'Startup Strategy Brainstorm',
      category: 'Business',
      type: 'image',
      thumbnailUrl: 'https://images.pexels.com/photos/3183150/pexels-photo-3183150.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://images.pexels.com/photos/3183150/pexels-photo-3183150.jpeg?auto=compress&cs=tinysrgb&w=1260',
      defaultDuration: 3.5,
      tags: ['team', 'meeting', 'brainstorm', 'colleagues', 'startup', 'strategy', 'office'],
    ),

    // ── Finance & Trading ──────────────────────────────────────────────
    const BRollStockItem(
      id: 'curated_crypto_candlestick',
      title: 'Trading Growth & Finance',
      category: 'Finance',
      type: 'video',
      thumbnailUrl: 'https://images.pexels.com/photos/669615/pexels-photo-669615.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://assets.mixkit.co/videos/preview/mixkit-stock-market-candlestick-chart-41619-large.mp4',
      defaultDuration: 3.5,
      tags: ['money', 'cash', 'crypto', 'bitcoin', 'chart', 'profit', 'finance', 'trading', 'stocks'],
    ),
    const BRollStockItem(
      id: 'curated_analytics_growth',
      title: 'Revenue Analytics Graph',
      category: 'Finance',
      type: 'image',
      thumbnailUrl: 'https://images.pexels.com/photos/590022/pexels-photo-590022.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://images.pexels.com/photos/590022/pexels-photo-590022.jpeg?auto=compress&cs=tinysrgb&w=1260',
      defaultDuration: 3.0,
      tags: ['analytics', 'graph', 'growth', 'revenue', 'chart', 'stats', 'finance', 'success'],
    ),
    const BRollStockItem(
      id: 'curated_gold_coins',
      title: 'Wealth & Gold Assets',
      category: 'Finance',
      type: 'image',
      thumbnailUrl: 'https://images.pexels.com/photos/730547/pexels-photo-730547.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://images.pexels.com/photos/730547/pexels-photo-730547.jpeg?auto=compress&cs=tinysrgb&w=1260',
      defaultDuration: 3.0,
      tags: ['gold', 'wealth', 'money', 'rich', 'coins', 'cash', 'crypto', 'asset'],
    ),

    // ── Lifestyle & Fitness ────────────────────────────────────────────
    const BRollStockItem(
      id: 'curated_gym_workout',
      title: 'Athletic Running & Focus',
      category: 'Fitness',
      type: 'video',
      thumbnailUrl: 'https://images.pexels.com/photos/1552242/pexels-photo-1552242.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://assets.mixkit.co/videos/preview/mixkit-young-woman-running-on-a-treadmill-41416-large.mp4',
      defaultDuration: 3.5,
      tags: ['fitness', 'workout', 'running', 'athlete', 'gym', 'health', 'focus', 'power'],
    ),
    const BRollStockItem(
      id: 'curated_espresso_cafe',
      title: 'Morning Espresso Coffee',
      category: 'Lifestyle',
      type: 'image',
      thumbnailUrl: 'https://images.pexels.com/photos/302899/pexels-photo-302899.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://images.pexels.com/photos/302899/pexels-photo-302899.jpeg?auto=compress&cs=tinysrgb&w=1260',
      defaultDuration: 3.0,
      tags: ['coffee', 'cafe', 'espresso', 'morning', 'routine', 'lifestyle', 'cup'],
    ),
    const BRollStockItem(
      id: 'curated_healthy_lifestyle',
      title: 'Nutrition & Vibrant Living',
      category: 'Lifestyle',
      type: 'image',
      thumbnailUrl: 'https://images.pexels.com/photos/1640777/pexels-photo-1640777.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://images.pexels.com/photos/1640777/pexels-photo-1640777.jpeg?auto=compress&cs=tinysrgb&w=1260',
      defaultDuration: 3.0,
      tags: ['healthy', 'food', 'nutrition', 'lifestyle', 'wellness', 'fresh', 'diet'],
    ),
    const BRollStockItem(
      id: 'curated_chess_strategy',
      title: 'Chess Master Strategy',
      category: 'Growth',
      type: 'image',
      thumbnailUrl: 'https://images.pexels.com/photos/260024/pexels-photo-260024.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://images.pexels.com/photos/260024/pexels-photo-260024.jpeg?auto=compress&cs=tinysrgb&w=1260',
      defaultDuration: 3.0,
      tags: ['chess', 'strategy', 'thinking', 'mind', 'game', 'puzzle', 'tactics', 'focus'],
    ),
    const BRollStockItem(
      id: 'curated_study_books',
      title: 'Deep Learning & Knowledge',
      category: 'Growth',
      type: 'image',
      thumbnailUrl: 'https://images.pexels.com/photos/1117132/pexels-photo-1117132.jpeg?auto=compress&cs=tinysrgb&w=600',
      mediaUrl: 'https://images.pexels.com/photos/1117132/pexels-photo-1117132.jpeg?auto=compress&cs=tinysrgb&w=1260',
      defaultDuration: 3.0,
      tags: ['books', 'library', 'study', 'education', 'learning', 'knowledge', 'read'],
    ),
  ];
}
