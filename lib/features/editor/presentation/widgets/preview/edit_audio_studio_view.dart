// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'dart:async' show unawaited;
import 'dart:convert';
import 'dart:io';
import 'package:shared_preferences/shared_preferences.dart';
import 'dart:math' as math;
import 'package:file_picker/file_picker.dart';
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/material.dart';
import 'package:path/path.dart' as p;
import '../../../../../app/theme.dart';
import '../../../../../core/audio/audio_service.dart';
import '../../../../../core/audio/audio_synthesizer.dart';
import '../../../../../core/logger/logger_service.dart';
import '../../../../../core/utils/app_dirs.dart';
import '../../../../../core/video/background_music_models.dart';

/// Preset background music track definition.
class AudioTrackItem {
  final String id;
  final String title;
  final String durationText;
  final bool isNew;
  final String category;
  final String? localFilePath;

  const AudioTrackItem({
    required this.id,
    required this.title,
    required this.durationText,
    this.isNew = false,
    required this.category,
    this.localFilePath,
  });
}

/// Catalog of curated background music tracks for viral videos and shorts.
const List<AudioTrackItem> kCuratedAudioTracks = [
  AudioTrackItem(id: 'track_1', title: 'Tame Impala - The Less I Know', durationText: '3:43', isNew: true, category: 'Inspiring'),
  AudioTrackItem(id: 'track_2', title: 'Tkandz - Now or Never', durationText: '2:05', isNew: true, category: 'Hype'),
  AudioTrackItem(id: 'track_3', title: 'Temper City - Selected', durationText: '3:13', isNew: true, category: 'Classic'),
  AudioTrackItem(id: 'track_4', title: 'SEVER - Legacy', durationText: '1:51', isNew: true, category: 'Motivational'),
  AudioTrackItem(id: 'track_5', title: 'Tame Impala - Borderline', durationText: '4:03', isNew: true, category: 'Inspiring'),
  AudioTrackItem(id: 'track_6', title: 'Steve Lacy - Bad Habit', durationText: '2:49', isNew: true, category: 'Classic'),
  AudioTrackItem(id: 'track_7', title: 'Drake - Passionfruit Instrumental', durationText: '3:20', isNew: true, category: 'Hype'),
  AudioTrackItem(id: 'track_8', title: 'Paul Mauriat - Love Is Blue', durationText: '2:27', isNew: true, category: 'Podcast'),
  AudioTrackItem(id: 'track_9', title: 'Madison Calley - Golden Hour Harp', durationText: '1:01', isNew: true, category: 'Inspiring'),
  AudioTrackItem(id: 'track_10', title: 'Ariana Grande - Positions Lofi', durationText: '3:04', isNew: true, category: 'Classic'),
  AudioTrackItem(id: 'track_11', title: 'Orchestral Stormzy - Blinded', durationText: '2:59', isNew: false, category: 'Motivational'),
  AudioTrackItem(id: 'track_12', title: 'Mary J Blige - Family Affair Groove', durationText: '4:30', isNew: false, category: 'Hype'),
];

/// Edit Audio Studio view for browsing, previewing, and attaching background music.
class EditAudioStudioView extends StatefulWidget {
  final VoidCallback onBack;
  final ValueChanged<BackgroundMusicConfig> onApplyMusic;
  final BackgroundMusicConfig currentConfig;

  const EditAudioStudioView({
    super.key,
    required this.onBack,
    required this.onApplyMusic,
    required this.currentConfig,
  });

  @override
  State<EditAudioStudioView> createState() => _EditAudioStudioViewState();
}

class _EditAudioStudioViewState extends State<EditAudioStudioView> {
  String _activeTab = 'trendy'; // 'trendy', 'premium', 'my_music', 'favorites'
  String _activeCategory = 'All';
  String _searchQuery = '';
  final Set<String> _favoriteIds = {'track_1', 'track_10'};
  final List<AudioTrackItem> _customUserTracks = [];
  String? _currentlyPlayingId;

  final TextEditingController _searchController = TextEditingController();

  @override
  void initState() {
    super.initState();
    _loadSavedAudioPrefs();
  }

  Future<void> _loadSavedAudioPrefs() async {
    try {
      final prefs = await SharedPreferences.getInstance();
      final favs = prefs.getStringList('capstudio_audio_favorites');
      final rawCustom = prefs.getStringList('capstudio_custom_audio_tracks');
      if (!mounted) return;
      setState(() {
        if (favs != null) {
          _favoriteIds
            ..clear()
            ..addAll(favs);
        }
        if (rawCustom != null) {
          _customUserTracks.clear();
          for (final item in rawCustom) {
            final decoded = jsonDecode(item);
            if (decoded is Map) {
              _customUserTracks.add(AudioTrackItem(
                id: decoded['id']?.toString() ?? 'custom',
                title: decoded['title']?.toString() ?? 'User Audio',
                durationText: decoded['durationText']?.toString() ?? 'User Audio',
                isNew: true,
                category: 'My Music',
                localFilePath: decoded['localFilePath']?.toString(),
              ));
            }
          }
        }
      });
    } catch (e) { LoggerService.instance.debug('EditAudioStudioView prefs error: $e'); }
  }

  Future<void> _saveAudioPrefs() async {
    try {
      final prefs = await SharedPreferences.getInstance();
      await prefs.setStringList('capstudio_audio_favorites', _favoriteIds.toList());
      await prefs.setStringList(
        'capstudio_custom_audio_tracks',
        _customUserTracks
            .map((t) => jsonEncode({
                  'id': t.id,
                  'title': t.title,
                  'durationText': t.durationText,
                  'localFilePath': t.localFilePath,
                }))
            .toList(),
      );
    } catch (e) { LoggerService.instance.debug('EditAudioStudioView prefs error: $e'); }
  }

  @override
  void dispose() {
    if (_currentlyPlayingId != null) {
      AudioService.instance.stopAll();
    }
    _searchController.dispose();
    super.dispose();
  }

  Future<String?> _ensureCuratedTrackFile(AudioTrackItem track) async {
    if (track.localFilePath != null && track.localFilePath!.isNotEmpty) {
      return track.localFilePath;
    }
    if (kIsWeb) return null;
    try {
      final baseDir = AppDirs.isInitialized ? AppDirs.support : Directory.systemTemp.path;
      final musicDir = Directory(p.join(baseDir, 'music'));
      if (!musicDir.existsSync()) {
        musicDir.createSync(recursive: true);
      }
      final filePath = p.join(musicDir.path, '${track.id}.wav');
      final file = File(filePath);
      if (!file.existsSync()) {
        const sampleRate = 22050;
        const durationSec = 8.0;
        final numSamples = (sampleRate * durationSec).toInt();
        final seed = track.id.hashCode.abs() % 7;
        final rootFreq = 110.0 * math.pow(2.0, seed / 12.0);
        final wavBytes = AudioSynthesizer.generateWavBytes(numSamples, sampleRate, (t) {
          final barPos = (t % 2.0) / 2.0;
          final chordRatio = barPos < 0.25
              ? 1.0
              : (barPos < 0.50 ? 1.25 : (barPos < 0.75 ? 1.5 : 1.333));
          final f = rootFreq * chordRatio;
          final pad = math.sin(2.0 * math.pi * f * t) * 0.25 +
              math.sin(2.0 * math.pi * (f * 1.5) * t) * 0.15 +
              math.sin(2.0 * math.pi * (f * 2.0) * t) * 0.10;
          final beatEnv = math.exp(-((t * 2.0) % 1.0) * 6.0);
          final kick = math.sin(2.0 * math.pi * 65.0 * t) * beatEnv * 0.30;
          return (pad + kick).clamp(-0.85, 0.85);
        });
        await file.writeAsBytes(wavBytes);
      }
      AudioService.instance.registerSfx(track.id, filePath);
      return filePath;
    } catch (e) {
      LoggerService.instance.debug('EditAudioStudioView synth error: $e');
      return null;
    }
  }

  Future<void> _togglePlayPreview(AudioTrackItem track) async {
    if (_currentlyPlayingId == track.id) {
      setState(() => _currentlyPlayingId = null);
      await AudioService.instance.stopAll();
      return;
    }
    if (!mounted) return;
    setState(() => _currentlyPlayingId = track.id);
    final path = await _ensureCuratedTrackFile(track);
    if (!mounted) return;
    if (path != null) {
      await AudioService.instance.playSfx(track.id, 0.45);
    } else {
      await AudioService.instance.playSfx('click', 0.5);
    }
  }

  void _toggleFavorite(String trackId) {
    setState(() {
      if (_favoriteIds.contains(trackId)) {
        _favoriteIds.remove(trackId);
      } else {
        _favoriteIds.add(trackId);
      }
    });
    _saveAudioPrefs();
  }

  Future<void> _pickUserAudioFile() async {
    try {
      final result = await FilePicker.pickFiles(
        type: FileType.custom,
        allowedExtensions: ['mp3', 'wav', 'm4a', 'aac', 'ogg'],
      );
      final f = result?.files.firstOrNull;
      String? path = f == null ? null : (kIsWeb ? f.name : f.path);
      if (kIsWeb && f != null) {
        final fileBytes = await f.readAsBytes();
        final ext = f.name.toLowerCase();
        final mime = ext.endsWith('.wav')
            ? 'audio/wav'
            : (ext.endsWith('.ogg') ? 'audio/ogg' : 'audio/mpeg');
        path = 'data:$mime;base64,${base64Encode(fileBytes)}';
      }
      if (f != null && path != null) {
        final name = f.name;
        final newTrack = AudioTrackItem(
          id: 'custom_${DateTime.now().millisecondsSinceEpoch}',
          title: name,
          durationText: 'User Audio',
          isNew: true,
          category: 'My Music',
          localFilePath: path,
        );
        if (!mounted) return;
        setState(() {
          _customUserTracks.insert(0, newTrack);
        });
        unawaited(_saveAudioPrefs());
        if (mounted) {
          ScaffoldMessenger.of(context).showSnackBar(
            SnackBar(
              content: Text('Imported "$name" to My Music'),
              backgroundColor: AppTheme.accentGreen,
              duration: const Duration(seconds: 2),
            ),
          );
        }
      }
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('Failed to pick audio file: $e'), backgroundColor: AppTheme.accentOrange),
        );
      }
    }
  }

  Future<void> _attachTrack(AudioTrackItem track) async {
    if (_currentlyPlayingId != null) {
      _currentlyPlayingId = null;
      await AudioService.instance.stopAll();
    }
    final resolvedPath = await _ensureCuratedTrackFile(track);
    final updated = widget.currentConfig.copyWith(
      musicPath: resolvedPath ?? track.localFilePath ?? 'bundled://${track.id}',
      volume: widget.currentConfig.volume > 0 ? widget.currentConfig.volume : 0.20,
      enableDucking: true,
    );
    widget.onApplyMusic(updated);
    if (!mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text('Added "${track.title}" to background music'),
        backgroundColor: AppTheme.accentGreen,
        duration: const Duration(seconds: 2),
      ),
    );
    widget.onBack();
  }

  List<AudioTrackItem> _filterTracks() {
    List<AudioTrackItem> source = [];
    if (_activeTab == 'trendy' || _activeTab == 'premium') {
      source = kCuratedAudioTracks;
    } else if (_activeTab == 'my_music') {
      source = _customUserTracks;
    } else if (_activeTab == 'favorites') {
      final allTracks = [...kCuratedAudioTracks, ..._customUserTracks];
      source = allTracks.where((t) => _favoriteIds.contains(t.id)).toList();
    }

    return source.where((t) {
      final matchesCat = _activeCategory == 'All' || t.category == _activeCategory;
      final matchesSearch = _searchQuery.isEmpty || t.title.toLowerCase().contains(_searchQuery.toLowerCase());
      return matchesCat && matchesSearch;
    }).toList();
  }

  @override
  Widget build(BuildContext context) {
    final categories = ['All', 'Classic', 'Hype', 'Inspiring', 'Motivational', 'Podcast'];
    final filtered = _filterTracks();

    return Scaffold(
      backgroundColor: Colors.transparent,
      body: Column(
        children: [
          // ── Header Bar ──────────────────────────────────────────────────────
          Container(
            padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 12),
            decoration: BoxDecoration(
              color: AppTheme.cardBgElevated.withValues(alpha: 0.35),
              border: Border(bottom: BorderSide(color: AppTheme.borderGlass)),
            ),
            child: Row(
              children: [
                InkWell(
                  onTap: widget.onBack,
                  borderRadius: BorderRadius.circular(8),
                  child: Padding(
                    padding: const EdgeInsets.all(4.0),
                    child: Icon(Icons.arrow_back_ios_new, size: 15, color: AppTheme.primaryText),
                  ),
                ),
                const SizedBox(width: 8),
                Text(
                  'Edit Audio',
                  style: TextStyle(
                    fontSize: 16,
                    fontWeight: FontWeight.bold,
                    color: AppTheme.primaryText,
                  ),
                ),
                const Spacer(),
                if (_activeTab == 'my_music')
                  OutlinedButton.icon(
                    onPressed: _pickUserAudioFile,
                    icon: Icon(Icons.upload_file, size: 13, color: AppTheme.accentOrange),
                    label: Text(
                      'Upload Audio',
                      style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.accentOrange),
                    ),
                    style: OutlinedButton.styleFrom(
                      side: BorderSide(color: AppTheme.accentOrange.withValues(alpha: 0.4)),
                      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
                      minimumSize: const Size(0, 28),
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
                    ),
                  ),
              ],
            ),
          ),

          // ── Sub-tabs ────────────────────────────────────────────────────────
          Container(
            padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 8),
            decoration: BoxDecoration(
              border: Border(bottom: BorderSide(color: AppTheme.borderGlass)),
            ),
            child: SingleChildScrollView(
              scrollDirection: Axis.horizontal,
              child: Row(
                children: [
                  _buildSubTab(id: 'trendy', label: 'Trendy Music'),
                  const SizedBox(width: 8),
                  _buildSubTab(id: 'premium', label: 'Cinematic Music'),
                  const SizedBox(width: 8),
                  _buildSubTab(id: 'my_music', label: 'My Music'),
                  const SizedBox(width: 8),
                  _buildSubTab(id: 'favorites', label: 'Favorites'),
                ],
              ),
            ),
          ),

          // ── Search & Filter Pills ───────────────────────────────────────────
          Padding(
            padding: const EdgeInsets.fromLTRB(14, 10, 14, 6),
            child: Container(
              height: 36,
              decoration: BoxDecoration(
                color: AppTheme.surfaceDim,
                borderRadius: BorderRadius.circular(8),
                border: Border.all(color: AppTheme.borderGlass),
              ),
              child: TextField(
                controller: _searchController,
                style: TextStyle(fontSize: 12, color: AppTheme.primaryText),
                onChanged: (val) => setState(() => _searchQuery = val.trim()),
                decoration: InputDecoration(
                  hintText: 'Search...',
                  hintStyle: TextStyle(fontSize: 12, color: AppTheme.mutedText),
                  prefixIcon: Icon(Icons.search, size: 16, color: AppTheme.mutedText),
                  border: InputBorder.none,
                  contentPadding: const EdgeInsets.symmetric(vertical: 9),
                ),
              ),
            ),
          ),

          // Category filter pills
          SingleChildScrollView(
            scrollDirection: Axis.horizontal,
            padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 6),
            child: Row(
              children: [
                for (final cat in categories) ...[
                  _buildCategoryPill(cat),
                  const SizedBox(width: 6),
                ],
              ],
            ),
          ),

          // ── Track Grid ──────────────────────────────────────────────────────
          Expanded(
            child: _activeTab == 'my_music' && _customUserTracks.isEmpty
                ? _buildEmptyMyMusicState()
                : GridView.builder(
                    padding: const EdgeInsets.all(14),
                    itemCount: filtered.length,
                    gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(
                      crossAxisCount: 2,
                      crossAxisSpacing: 10,
                      mainAxisSpacing: 10,
                      childAspectRatio: 2.2,
                    ),
                    itemBuilder: (context, i) {
                      final track = filtered[i];
                      final isPlaying = _currentlyPlayingId == track.id;
                      final isFav = _favoriteIds.contains(track.id);

                      return _buildTrackCard(track, isPlaying, isFav);
                    },
                  ),
          ),
        ],
      ),
    );
  }

  Widget _buildSubTab({required String id, required String label}) {
    final isActive = _activeTab == id;
    final activeColor = AppTheme.isDark ? AppTheme.accentOrange : const Color(0xFFF97316);

    return InkWell(
      onTap: () => setState(() => _activeTab = id),
      borderRadius: BorderRadius.circular(6),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
        decoration: BoxDecoration(
          border: Border(
            bottom: BorderSide(
              color: isActive ? activeColor : Colors.transparent,
              width: 2,
            ),
          ),
        ),
        child: Text(
          label,
          style: TextStyle(
            fontSize: 12,
            fontWeight: isActive ? FontWeight.bold : FontWeight.normal,
            color: isActive ? AppTheme.primaryText : AppTheme.secondaryText,
          ),
        ),
      ),
    );
  }

  Widget _buildCategoryPill(String cat) {
    final isSelected = _activeCategory == cat;
    final orangeText = AppTheme.isDark ? AppTheme.accentOrange : const Color(0xFFF97316);
    final peachBg = AppTheme.isDark
        ? AppTheme.accentOrange.withValues(alpha: 0.15)
        : const Color(0xFFFFF7ED);

    return InkWell(
      onTap: () => setState(() => _activeCategory = cat),
      borderRadius: BorderRadius.circular(14),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
        decoration: BoxDecoration(
          color: isSelected ? peachBg : AppTheme.cardBgElevated,
          borderRadius: BorderRadius.circular(14),
          border: Border.all(
            color: isSelected ? orangeText : AppTheme.borderGlass,
          ),
        ),
        child: Text(
          cat,
          style: TextStyle(
            fontSize: 11,
            fontWeight: isSelected ? FontWeight.w600 : FontWeight.normal,
            color: isSelected ? orangeText : AppTheme.secondaryText,
          ),
        ),
      ),
    );
  }

  Widget _buildTrackCard(AudioTrackItem track, bool isPlaying, bool isFav) {
    return Container(
      padding: const EdgeInsets.all(8),
      decoration: BoxDecoration(
        color: AppTheme.cardBgElevated,
        borderRadius: BorderRadius.circular(10),
        border: Border.all(color: AppTheme.borderGlass),
      ),
      child: Row(
        children: [
          // Play button
          InkWell(
            onTap: () => _togglePlayPreview(track),
            borderRadius: BorderRadius.circular(16),
            child: Container(
              width: 32,
              height: 32,
              decoration: BoxDecoration(
                shape: BoxShape.circle,
                color: isPlaying ? AppTheme.accentOrange : AppTheme.surfaceDim,
              ),
              child: Icon(
                isPlaying ? Icons.pause : Icons.play_arrow,
                size: 16,
                color: isPlaying ? Colors.white : AppTheme.primaryText,
              ),
            ),
          ),
          const SizedBox(width: 8),

          // Title & Duration
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                Text(
                  track.title,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(fontSize: 11, fontWeight: FontWeight.w600, color: AppTheme.primaryText),
                ),
                const SizedBox(height: 2),
                Row(
                  children: [
                    Text(
                      track.durationText,
                      style: TextStyle(fontSize: 10, color: AppTheme.mutedText),
                    ),
                    if (track.isNew) ...[
                      const SizedBox(width: 4),
                      Text(
                        'new',
                        style: TextStyle(fontSize: 9.5, color: AppTheme.accentOrange, fontWeight: FontWeight.bold),
                      ),
                    ],
                  ],
                ),
              ],
            ),
          ),
          const SizedBox(width: 6),

          // Add pill button
          InkWell(
            onTap: () => _attachTrack(track),
            borderRadius: BorderRadius.circular(12),
            child: Container(
              padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3.5),
              decoration: BoxDecoration(
                color: AppTheme.accentOrange,
                borderRadius: BorderRadius.circular(12),
              ),
              child: const Text(
                'Add',
                style: TextStyle(fontSize: 10, fontWeight: FontWeight.bold, color: Colors.white),
              ),
            ),
          ),
          const SizedBox(width: 4),

          // Favorite heart
          InkWell(
            onTap: () => _toggleFavorite(track.id),
            borderRadius: BorderRadius.circular(12),
            child: Padding(
              padding: const EdgeInsets.all(2.0),
              child: Icon(
                isFav ? Icons.favorite : Icons.favorite_border,
                size: 14,
                color: isFav ? AppTheme.accentPink : AppTheme.mutedText,
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildEmptyMyMusicState() {
    return Center(
      child: Column(
        mainAxisAlignment: MainAxisAlignment.center,
        children: [
          Icon(Icons.audio_file_outlined, size: 36, color: AppTheme.mutedText),
          const SizedBox(height: 8),
          Text(
            'No custom music added yet.',
            style: TextStyle(fontSize: 12, color: AppTheme.mutedText),
          ),
          const SizedBox(height: 12),
          ElevatedButton.icon(
            onPressed: _pickUserAudioFile,
            icon: const Icon(Icons.upload_file, size: 14),
            label: const Text('Upload Audio File', style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold)),
            style: ElevatedButton.styleFrom(
              backgroundColor: AppTheme.accentOrange,
              foregroundColor: Colors.white,
              padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16)),
            ),
          ),
        ],
      ),
    );
  }
}
