// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'dart:math' as math;
import 'package:path/path.dart' as p;
import 'package:shared_preferences/shared_preferences.dart';
import 'package:file_picker/file_picker.dart';
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../../../../../app/theme.dart';
import '../../../../../app/theme_provider.dart';
import '../../../../../core/database/schemas/word.dart';
import '../../../../../core/ffmpeg/ffmpeg_service.dart';
import '../../../../../core/logger/logger_service.dart';
import '../../../../../core/video/b_roll_models.dart';
import '../../../../../core/video/stock_media_service.dart';
import '../../../domain/b_roll_service.dart';
import '../../controllers/editor_controller.dart';
import '../../controllers/editor_state.dart';
import 'b_roll_panel/b_roll_scene_card.dart';
import 'b_roll_panel/stock_media_picker_view.dart';
import 'b_roll_panel/transitions_gallery_view.dart';
import 'b_roll_panel/zooms_gallery_view.dart';

enum _BRollPanelMode { scenes, mediaPicker, zoomsGallery, transitions }

/// Professional B-Roll Studio Sidebar Panel.
///
/// 1:1 Implementation matching live studio architecture:
/// - Top action bar: `Auto B-rolls`, `Auto Zooms`, `Hook Title`, `Trim`, and refresh
/// - `Add Intro` and `Add Outro` cutaway blocks
/// - Scene-by-sentence director list with timestamps, transcript text, and keyword highlights
/// - Attached media chips: `[ A-roll ]`, `[ Zoom ]`, `[ B-roll {duration}s ]`, `[ Sound ]`, `[ + ]`
/// - Inter-scene transition connectors (`[ ⋈ ]`)
/// - Inline drill-down media explorer (`StockMediaPickerView`) with `← Back`, sub-tabs, filter pills,
///   context-aware search, and 9:16 portrait video & photo cards
class BRollPanel extends ConsumerStatefulWidget {
  const BRollPanel({super.key});

  @override
  ConsumerState<BRollPanel> createState() => _BRollPanelState();
}

class _BRollPanelState extends ConsumerState<BRollPanel> {
  _BRollPanelMode _mode = _BRollPanelMode.scenes;
  int _activeSceneIndex = 0;
  String _mediaPickerTab = 'video';
  String? _mediaPickerInitialQuery;
  bool _mediaPickerIsPip = false;
  bool _isAutoGenerating = false;
  final Set<int> _zoomedScenes = {};
  final Map<int, String> _sceneZoomPresets = {};
  final Set<int> _soundScenes = {};
  final Map<int, String> _sceneTransitions = {};
  int _activeTransitionIndex = 0;
  int? _zoomTargetSceneIndex;
  String _activeZoomPreset = 'smooth_hold';
  String? _loadedSceneStateProjectId;

  Future<void> _loadSceneState(String projectId) async {
    if (projectId.isEmpty || _loadedSceneStateProjectId == projectId) return;
    _loadedSceneStateProjectId = projectId;
    try {
      final prefs = await SharedPreferences.getInstance();
      final raw = prefs.getString('capstudio_broll_state_$projectId');
      if (raw != null && raw.isNotEmpty && mounted) {
        final decoded = jsonDecode(raw);
        if (decoded is Map) {
          setState(() {
            if (decoded['zooms'] is List) {
              _zoomedScenes
                ..clear()
                ..addAll((decoded['zooms'] as List).whereType<num>().map((e) => e.toInt()));
            }
            if (decoded['zoomPresets'] is Map) {
              _sceneZoomPresets.clear();
              (decoded['zoomPresets'] as Map).forEach((k, v) {
                final idx = int.tryParse(k.toString());
                if (idx != null && v != null) _sceneZoomPresets[idx] = v.toString();
              });
            }
            if (decoded['sounds'] is List) {
              _soundScenes
                ..clear()
                ..addAll((decoded['sounds'] as List).whereType<num>().map((e) => e.toInt()));
            }
            if (decoded['transitions'] is Map) {
              _sceneTransitions.clear();
              (decoded['transitions'] as Map).forEach((k, v) {
                final idx = int.tryParse(k.toString());
                if (idx != null && v != null) _sceneTransitions[idx] = v.toString();
              });
            }
          });
        }
      }
    } catch (e) {
      LoggerService.instance.debug('BRollPanel loadSceneState error: $e');
    }
  }

  Future<void> _saveSceneState() async {
    final projectId = ref.read(editorProvider).project?.projectId;
    if (projectId == null || projectId.isEmpty) return;
    try {
      final prefs = await SharedPreferences.getInstance();
      final payload = jsonEncode({
        'zooms': _zoomedScenes.toList(),
        'zoomPresets': _sceneZoomPresets.map((k, v) => MapEntry(k.toString(), v)),
        'sounds': _soundScenes.toList(),
        'transitions': _sceneTransitions.map((k, v) => MapEntry(k.toString(), v)),
      });
      await prefs.setString('capstudio_broll_state_$projectId', payload);
    } catch (e) {
      LoggerService.instance.debug('BRollPanel saveSceneState error: $e');
    }
  }

  void _openZoomsGallery(int? sceneIndex) {
    setState(() {
      _zoomTargetSceneIndex = sceneIndex;
      _mode = _BRollPanelMode.zoomsGallery;
    });
  }

  void _openTransitionGallery(int boundaryIndex) {
    setState(() {
      _activeTransitionIndex = boundaryIndex;
      _mode = _BRollPanelMode.transitions;
    });
  }

  void _syncZoomCuesToEditor(
    List<({double startTime, double endTime, String text, List<WordSchema> words})> scenes,
  ) {
    final cues = <CameraZoomCue>[];
    final sortedIndices = _zoomedScenes.toList()..sort();
    for (final idx in sortedIndices) {
      if (idx < 0 || idx >= scenes.length) continue;
      final scene = scenes[idx];
      if (scene.endTime <= scene.startTime) continue;
      cues.add(
        CameraZoomCue(
          id: 'zoom_scene_$idx',
          startTime: scene.startTime,
          endTime: scene.endTime,
          presetId: _sceneZoomPresets[idx] ?? _activeZoomPreset,
        ),
      );
    }
    ref.read(editorProvider.notifier).setZoomCues(cues);
  }

  Future<void> _triggerAutoGenerateMagicBRoll() async {
    final editorState = ref.read(editorProvider);
    final project = editorState.project;
    if (project == null || project.words.isEmpty) {
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: const Text('No spoken words found to analyze for AI B-Roll.'),
          backgroundColor: AppTheme.accentOrange,
        ),
      );
      return;
    }

    setState(() => _isAutoGenerating = true);

    try {
      final generatedClips = await BRollSuggestionService.instance.autoGenerateAiMagicBRoll(
        words: project.words,
        projectDuration: project.duration,
      );

      if (generatedClips.isEmpty) {
        if (mounted) {
          ScaffoldMessenger.of(context).showSnackBar(
            SnackBar(
              content: const Text('No suitable scene breaks found for auto B-Roll.'),
              backgroundColor: AppTheme.accentOrange,
            ),
          );
        }
      } else {
        ref.read(editorProvider.notifier).setBRollClips(generatedClips);
        if (mounted) {
          ScaffoldMessenger.of(context).showSnackBar(
            SnackBar(
              content: Text('Auto B-rolls applied: ${generatedClips.length} cinematic clips inserted!'),
              backgroundColor: AppTheme.accentGreen,
              duration: const Duration(seconds: 3),
            ),
          );
        }
      }
    } catch (e) {
      LoggerService.instance.error('BRollPanel', 'Failed auto B-roll generation: $e');
    } finally {
      if (mounted) {
        setState(() => _isAutoGenerating = false);
      }
    }
  }

  void _triggerAiHookTitle() {
    ref.read(editorProvider.notifier).setActiveTab(EditorTab.hookTitle);
  }

  void _triggerAutoZooms(
    int sceneCount, {
    List<({double startTime, double endTime, String text, List<WordSchema> words})>? scenes,
  }) {
    setState(() {
      _zoomedScenes.clear();
      _sceneZoomPresets.clear();
      // Apply alternating zooms on every 2nd scene
      for (int i = 0; i < sceneCount; i += 2) {
        _zoomedScenes.add(i);
        _sceneZoomPresets[i] = (i % 4 == 0) ? 'punch_in' : 'slow_push_in';
      }
    });
    if (scenes != null) {
      _syncZoomCuesToEditor(scenes);
    } else {
      final words = ref.read(editorProvider).project?.words.toList() ?? const [];
      _syncZoomCuesToEditor(BRollSuggestionService.instance.chunkTranscriptScenes(words));
    }
    _saveSceneState();

    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text('Auto Zooms applied across ${_zoomedScenes.length} scenes!'),
        backgroundColor: AppTheme.accentCyan,
        duration: const Duration(seconds: 2),
      ),
    );
  }

  void _openInlineMediaPicker({
    required int sceneIndex,
    String initialTab = 'video',
    String? initialQuery,
    bool isPictureInPicture = false,
  }) {
    setState(() {
      _activeSceneIndex = sceneIndex;
      _mediaPickerTab = initialTab;
      _mediaPickerInitialQuery = initialQuery;
      _mediaPickerIsPip = isPictureInPicture;
      _mode = _BRollPanelMode.mediaPicker;
    });
  }

  void _attachStockMediaToScene({
    required ({double startTime, double endTime, String text, List<WordSchema> words}) scene,
    required BRollStockItem stockItem,
    bool isPictureInPicture = false,
  }) {
    final notifier = ref.read(editorProvider.notifier);
    final clipDuration = stockItem.defaultDuration > 0
        ? math.min(stockItem.defaultDuration, scene.endTime - scene.startTime)
        : math.min(3.0, scene.endTime - scene.startTime);

    final safeEnd = (scene.startTime + clipDuration) <= scene.endTime
        ? (scene.startTime + clipDuration)
        : scene.endTime;

    final clip = BRollClip(
      id: 'broll_${DateTime.now().microsecondsSinceEpoch}',
      mediaPath: stockItem.mediaUrl,
      startTime: scene.startTime,
      endTime: safeEnd > scene.startTime ? safeEnd : scene.startTime + 2.5,
      name: stockItem.title,
      category: stockItem.category,
      isPictureInPicture: isPictureInPicture,
      volume: 0.0,
      hasAudio: stockItem.type == 'video',
      thumbnailPath: stockItem.thumbnailUrl,
      mediaType: stockItem.type,
      fit: 'cover',
      transitionIn: 'fade',
      transitionOut: 'fade',
      transitionDuration: 0.35,
      transitionSound: 'whoosh',
      associatedKeywords: stockItem.tags,
    );

    notifier.addBRollClip(clip);

    // Download and cache media in background for offline export
    StockMediaService.instance.downloadAndCacheStockMedia(stockItem).then((cachedPath) {
      if (cachedPath != stockItem.mediaUrl) {
        notifier.updateBRollClip(clip.copyWith(mediaPath: cachedPath));
      }
    });

    setState(() => _mode = _BRollPanelMode.scenes);

    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text('Attached "${stockItem.title}" to scene'),
        backgroundColor: AppTheme.accentGreen,
        duration: const Duration(seconds: 2),
      ),
    );
  }

  Future<void> _pickLocalMedia({
    required ({double startTime, double endTime, String text, List<WordSchema> words}) scene,
  }) async {
    try {
      final result = await FilePicker.pickFiles(
        type: FileType.custom,
        allowedExtensions: ['mp4', 'mov', 'webm', 'mkv', 'png', 'jpg', 'jpeg', 'webp', 'gif'],
      );

      if (result != null && result.files.isNotEmpty) {
        final f = result.files.first;
        final name = f.name;
        final lowerName = name.toLowerCase();
        final isImage = lowerName.endsWith('.png') ||
            lowerName.endsWith('.jpg') ||
            lowerName.endsWith('.jpeg') ||
            lowerName.endsWith('.webp') ||
            lowerName.endsWith('.gif');
        final isVideo = !isImage;
        String? path = kIsWeb ? f.name : f.path;
        if (kIsWeb && isImage) {
          final fileBytes = await f.readAsBytes();
          final mime = lowerName.endsWith('.png')
              ? 'image/png'
              : (lowerName.endsWith('.webp')
                  ? 'image/webp'
                  : (lowerName.endsWith('.gif') ? 'image/gif' : 'image/jpeg'));
          path = 'data:$mime;base64,${base64Encode(fileBytes)}';
        }
        if (path == null) return;
        final duration = math.min(3.0, scene.endTime - scene.startTime);

        final clip = BRollClip(
          id: 'broll_local_${DateTime.now().microsecondsSinceEpoch}',
          mediaPath: path,
          startTime: scene.startTime,
          endTime: scene.startTime + (duration > 0 ? duration : 2.5),
          name: name,
          isPictureInPicture: false,
          hasAudio: isVideo,
          mediaType: isVideo ? 'video' : 'image',
          thumbnailPath: isVideo ? '' : path,
        );

        ref.read(editorProvider.notifier).addBRollClip(clip);

        if (isVideo && !kIsWeb && path.isNotEmpty) {
          try {
            final tempDir = Directory.systemTemp;
            final thumbPath = p.join(tempDir.path, 'broll_thumb_${DateTime.now().microsecondsSinceEpoch}.jpg');
            unawaited(FfmpegService.instance.generateThumbnail(path, thumbPath).then((generated) {
              if (generated != null && mounted) {
                ref.read(editorProvider.notifier).updateBRollClip(clip.copyWith(thumbnailPath: generated));
              }
            }));
          } catch (e) {
            LoggerService.instance.debug('B-roll local thumbnail generation error: $e');
          }
        }
      }
    } catch (e) {
      LoggerService.instance.error('BRollPanel', 'Failed to pick local media: $e');
    }
  }

  void _showAddMenu({
    required Offset position,
    required int sceneIndex,
    required ({double startTime, double endTime, String text, List<WordSchema> words}) scene,
  }) {
    showMenu<String>(
      context: context,
      position: RelativeRect.fromLTRB(position.dx, position.dy, position.dx + 40, position.dy + 40),
      color: AppTheme.cardBgElevated,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(10),
        side: BorderSide(color: AppTheme.borderGlass),
      ),
      items: [
        _buildMenuHeader('Medias'),
        _buildPopupItem('brolls', Icons.movie_outlined, 'Brolls'),
        _buildPopupItem('images', Icons.image_outlined, 'Images'),
        _buildMenuHeader('Effects'),
        _buildPopupItem('sound', Icons.volume_up_outlined, 'Sound', hasTrailing: true),
        _buildPopupItem('zoom', Icons.zoom_in, 'Zoom'),
        _buildMenuHeader('Widget'),
        _buildPopupItem('speaker', Icons.person_outline, 'Speaker'),
        _buildPopupItem('cta', Icons.touch_app_outlined, 'CTA'),
        const PopupMenuDivider(height: 8),
        _buildPopupItem('upload', Icons.upload_file_outlined, 'Upload Media', color: AppTheme.accentOrange),
      ],
    ).then((value) {
      if (value == null || !mounted) return;
      if (value == 'brolls') {
        _openInlineMediaPicker(sceneIndex: sceneIndex, initialTab: 'video', isPictureInPicture: false);
      } else if (value == 'images') {
        _openInlineMediaPicker(sceneIndex: sceneIndex, initialTab: 'image', isPictureInPicture: false);
      } else if (value == 'sound') {
        final adding = !_soundScenes.contains(sceneIndex);
        setState(() {
          if (adding) {
            _soundScenes.add(sceneIndex);
          } else {
            _soundScenes.remove(sceneIndex);
          }
        });
        if (scene.words.isNotEmpty && scene.words.first.wordId != null) {
          ref.read(editorProvider.notifier).updateWord(
            scene.words.first.wordId!,
            soundEffect: adding ? 'chunk:whoosh:90' : '',
            soundVolume: 90,
          );
        }
      } else if (value == 'zoom') {
        _openZoomsGallery(sceneIndex);
      } else if (value == 'speaker') {
        ref.read(editorProvider.notifier).autoDetectSpeakers(speakerCount: 2);
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('Speaker ${(sceneIndex % 2) + 1} assigned to scene'), duration: const Duration(seconds: 1)),
        );
      } else if (value == 'cta') {
        final currentHook = ref.read(editorProvider).hookTitleConfig;
        ref.read(editorProvider.notifier).updateHookTitleConfig(
          currentHook.copyWith(
            isVisible: true,
            text: currentHook.text.isNotEmpty ? currentHook.text : 'Follow & Subscribe!',
            durationSeconds: scene.endTime > 0 ? scene.endTime : 5.0,
          ),
        );
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('Call-to-Action banner overlay enabled'), duration: Duration(seconds: 1)),
        );
      } else if (value == 'upload') {
        _pickLocalMedia(scene: scene);
      }
    });
  }

  PopupMenuItem<String> _buildMenuHeader(String label) {
    return PopupMenuItem<String>(
      enabled: false,
      height: 24,
      child: Text(
        label,
        style: TextStyle(
          fontSize: 10,
          fontWeight: FontWeight.bold,
          color: AppTheme.mutedText,
          letterSpacing: 0.5,
        ),
      ),
    );
  }

  PopupMenuItem<String> _buildPopupItem(
    String value,
    IconData icon,
    String text, {
    Color? color,
    bool hasTrailing = false,
  }) {
    final itemColor = color ?? AppTheme.primaryText;
    return PopupMenuItem<String>(
      value: value,
      height: 36,
      child: Row(
        children: [
          Icon(icon, size: 14, color: itemColor),
          const SizedBox(width: 8),
          Expanded(
            child: Text(
              text,
              style: TextStyle(fontSize: 11.5, color: itemColor, fontWeight: FontWeight.w500),
            ),
          ),
          if (hasTrailing)
            Icon(Icons.chevron_right, size: 14, color: AppTheme.mutedText),
        ],
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final appTheme = ref.watch(themeProvider);
    final editorState = ref.watch(editorProvider);
    final project = editorState.project;
    if (project != null) _loadSceneState(project.projectId);
    final words = project?.words.toList() ?? const [];
    final scenes = BRollSuggestionService.instance.chunkTranscriptScenes(words);

    if (_mode == _BRollPanelMode.mediaPicker) {
      final safeIndex = _activeSceneIndex.clamp(0, math.max(0, scenes.length - 1)).toInt();
      final activeScene = scenes.isNotEmpty
          ? scenes[safeIndex]
          : (startTime: 0.0, endTime: 3.0, text: '', words: <WordSchema>[]);

      return StockMediaPickerView(
        scene: activeScene,
        initialTab: _mediaPickerTab,
        initialQuery: _mediaPickerInitialQuery,
        onBack: () => setState(() => _mode = _BRollPanelMode.scenes),
        onMediaSelected: (stockItem, {bool isPictureInPicture = false}) => _attachStockMediaToScene(
          scene: activeScene,
          stockItem: stockItem,
          isPictureInPicture: isPictureInPicture || _mediaPickerIsPip,
        ),
      );
    }

    if (_mode == _BRollPanelMode.zoomsGallery) {
      final safeIndex = _zoomTargetSceneIndex?.clamp(0, math.max(0, scenes.length - 1)).toInt();
      final targetScene = safeIndex != null && scenes.isNotEmpty ? scenes[safeIndex] : null;

      return ZoomsGalleryView(
        scene: targetScene,
        sceneIndex: _zoomTargetSceneIndex,
        currentZoomId: _activeZoomPreset,
        onSelectZoom: (id) => setState(() => _activeZoomPreset = id),
        onBack: () => setState(() => _mode = _BRollPanelMode.scenes),
        onApply: () {
          if (_zoomTargetSceneIndex != null) {
            final targetIdx = _zoomTargetSceneIndex!;
            setState(() {
              if (_activeZoomPreset == 'none') {
                _zoomedScenes.remove(targetIdx);
                _sceneZoomPresets.remove(targetIdx);
              } else {
                _zoomedScenes.add(targetIdx);
                _sceneZoomPresets[targetIdx] = _activeZoomPreset;
              }
              _mode = _BRollPanelMode.scenes;
            });
            _syncZoomCuesToEditor(scenes);
            _saveSceneState();
            ScaffoldMessenger.of(context).showSnackBar(
              SnackBar(
                content: Text(
                  _activeZoomPreset == 'none'
                      ? 'Zoom removed from Scene ${(targetIdx + 1)}'
                      : 'Applied zoom "$_activeZoomPreset" to Scene ${(targetIdx + 1)}',
                ),
                backgroundColor: AppTheme.accentGreen,
                duration: const Duration(seconds: 2),
              ),
            );
          } else {
            _triggerAutoZooms(scenes.length, scenes: scenes);
            setState(() => _mode = _BRollPanelMode.scenes);
            _saveSceneState();
          }
        },
      );
    }

    if (_mode == _BRollPanelMode.transitions) {
      return TransitionsGalleryView(
        boundaryIndex: _activeTransitionIndex,
        currentTransitionId: _sceneTransitions[_activeTransitionIndex] ?? 'none',
        onSelectTransition: (id) => setState(() => _sceneTransitions[_activeTransitionIndex] = id),
        onBack: () => setState(() => _mode = _BRollPanelMode.scenes),
        onApply: () {
          final transId = _sceneTransitions[_activeTransitionIndex] ?? 'none';
          final nextSceneIdx = _activeTransitionIndex + 1;
          if (nextSceneIdx < scenes.length) {
            final nextScene = scenes[nextSceneIdx];
            if (nextScene.words.isNotEmpty && nextScene.words.first.wordId != null) {
              ref.read(editorProvider.notifier).updateWord(
                nextScene.words.first.wordId!,
                soundEffect: transId == 'none' ? '' : 'chunk:whoosh:90',
                soundVolume: 90,
              );
            }
            for (final clip in ref.read(editorProvider).bRollClips) {
              if (clip.startTime >= nextScene.startTime && clip.startTime < nextScene.endTime) {
                ref.read(editorProvider.notifier).updateBRollClip(
                  clip.copyWith(transitionIn: transId),
                );
              }
            }
          }
          setState(() => _mode = _BRollPanelMode.scenes);
          ScaffoldMessenger.of(context).showSnackBar(
            SnackBar(
              content: Text(
                transId == 'none'
                    ? 'Transition removed from Cut ${_activeTransitionIndex + 1}'
                    : 'Applied transition to Cut ${_activeTransitionIndex + 1}',
              ),
              backgroundColor: AppTheme.accentGreen,
              duration: const Duration(seconds: 2),
            ),
          );
        },
      );
    }

    final playhead = editorState.currentTime;
    final activeClips = editorState.bRollClips;

    return Scaffold(
      backgroundColor: Colors.transparent,
      body: ListView(
        padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 12),
        children: [
          // 1. Top Action Toolbar
          _buildTopActionBar(scenes.length, isLight: appTheme.isLight),
          const SizedBox(height: 12),

          // 2. Add Intro Block
          _buildPillAction(
            label: 'Add Intro',
            isLight: appTheme.isLight,
            onTap: () {
              final items = StockMediaService.instance.getCuratedLibrary();
              if (items.isNotEmpty) {
                _attachStockMediaToScene(
                  scene: (startTime: 0.0, endTime: 2.5, text: 'Intro', words: const []),
                  stockItem: items.first,
                );
              }
              ScaffoldMessenger.of(context).showSnackBar(
                const SnackBar(content: Text('Add Intro cutaway queued at 0.0s'), duration: Duration(seconds: 2)),
              );
            },
          ),
          const SizedBox(height: 12),

          // 3. Scene-by-Sentence Director Cards
          if (scenes.isEmpty)
            _buildEmptyState()
          else
            ListView.separated(
              shrinkWrap: true,
              physics: const NeverScrollableScrollPhysics(),
              itemCount: scenes.length,
              separatorBuilder: (_, index) => _buildSceneConnector(index, isLight: appTheme.isLight),
              itemBuilder: (context, i) {
                final scene = scenes[i];
                final isCurrent = playhead >= scene.startTime && playhead <= scene.endTime;
                final sceneClips = activeClips.where((c) => c.startTime >= scene.startTime && c.startTime < scene.endTime).toList();
                final notifier = ref.read(editorProvider.notifier);

                return BRollSceneCard(
                  index: i,
                  scene: scene,
                  clips: sceneClips,
                  isCurrent: isCurrent,
                  hasZoom: _zoomedScenes.contains(i),
                  hasSound: _soundScenes.contains(i),
                  isLight: appTheme.isLight,
                  onSeekToStart: () => notifier.setCurrentTime(scene.startTime),
                  onToggleZoom: () {
                    setState(() {
                      if (_zoomedScenes.contains(i)) {
                        _zoomedScenes.remove(i);
                        _sceneZoomPresets.remove(i);
                      } else {
                        _zoomedScenes.add(i);
                        _sceneZoomPresets[i] = _activeZoomPreset;
                      }
                    });
                    _syncZoomCuesToEditor(scenes);
                    _saveSceneState();
                  },
                  onOpenZooms: (idx) => _openZoomsGallery(idx),
                  onSplitScene: (wordId) => notifier.splitChunkAtWord(wordId),
                  onUpdateClip: (updated) => notifier.updateBRollClip(updated),
                  onToggleSound: () {
                    final enabling = !_soundScenes.contains(i);
                    setState(() {
                      if (enabling) {
                        _soundScenes.add(i);
                      } else {
                        _soundScenes.remove(i);
                      }
                    });
                    if (scene.words.isNotEmpty && scene.words.first.wordId != null) {
                      notifier.updateWord(
                        scene.words.first.wordId!,
                        soundEffect: enabling ? 'chunk:whoosh:90' : '',
                        soundVolume: 90,
                      );
                    }
                  },
                  onAddElement: (pos) => _showAddMenu(position: pos, sceneIndex: i, scene: scene),
                  onRemoveClip: (clipId) => notifier.removeBRollClip(clipId),
                  onTogglePip: (clip) => notifier.updateBRollClip(clip.copyWith(isPictureInPicture: !clip.isPictureInPicture)),
                  onReplaceClip: (clip) => _openInlineMediaPicker(
                    sceneIndex: i,
                    initialTab: clip.mediaType,
                    isPictureInPicture: clip.isPictureInPicture,
                  ),
                  onWordSearch: (word, mode) => _openInlineMediaPicker(
                    sceneIndex: i,
                    initialTab: mode == 'image' ? 'image' : 'video',
                    initialQuery: word,
                    isPictureInPicture: mode == 'pip',
                  ),
                );
              },
            ),

          if (scenes.isNotEmpty) ...[
            const SizedBox(height: 12),
            // 4. Add Outro Block
            _buildPillAction(
              label: 'Add Outro',
              isLight: appTheme.isLight,
              onTap: () {
                final dur = project?.duration ?? 10.0;
                final start = math.max(0.0, dur - 2.5);
                final items = StockMediaService.instance.getCuratedLibrary();
                if (items.isNotEmpty) {
                  _attachStockMediaToScene(
                    scene: (startTime: start, endTime: dur > start ? dur : start + 2.5, text: 'Outro', words: const []),
                    stockItem: items.last,
                  );
                }
                ScaffoldMessenger.of(context).showSnackBar(
                  const SnackBar(content: Text('Add Outro cutaway queued at video end'), duration: Duration(seconds: 2)),
                );
              },
            ),
          ],
        ],
      ),
    );
  }

  Widget _buildTopActionBar(int sceneCount, {required bool isLight}) {
    return SingleChildScrollView(
      scrollDirection: Axis.horizontal,
      child: Row(
        children: [
          // Auto B-rolls (Accent)
          _buildPillButton(
            icon: Icons.auto_awesome,
            label: _isAutoGenerating ? 'Generating...' : 'Auto B-rolls',
            onTap: _isAutoGenerating ? null : _triggerAutoGenerateMagicBRoll,
            isAccent: true,
            isLight: isLight,
          ),
          const SizedBox(width: 8),

          // Auto Zooms (Accent)
          _buildPillButton(
            icon: Icons.flash_on_outlined,
            label: 'Auto Zooms',
            onTap: () => _triggerAutoZooms(sceneCount),
            isAccent: true,
            isLight: isLight,
          ),
          const SizedBox(width: 8),

          // Hook Title (Accent)
          _buildPillButton(
            icon: Icons.anchor_outlined,
            label: 'Hook Title',
            onTap: _triggerAiHookTitle,
            isAccent: true,
            isLight: isLight,
          ),
          const SizedBox(width: 8),

          // Trim (Neutral)
          _buildPillButton(
            icon: Icons.content_cut_outlined,
            label: 'Trim',
            onTap: () {
              final proj = ref.read(editorProvider).project;
              if (proj != null && proj.words.isNotEmpty) {
                final safeDur = math.max(proj.duration, proj.words.last.end ?? 1.0);
                final firstStart = (proj.words.first.start ?? 0.0).clamp(0.0, safeDur);
                final lastEnd = (proj.words.last.end ?? safeDur).clamp(firstStart, safeDur);
                if (lastEnd > firstStart) {
                  ref.read(editorProvider.notifier).setTrim(firstStart, lastEnd);
                }
              }
              ScaffoldMessenger.of(context).showSnackBar(
                const SnackBar(content: Text('Video trim bounds set to spoken dialogue'), duration: Duration(seconds: 2)),
              );
            },
            isAccent: false,
            isLight: isLight,
          ),
          const SizedBox(width: 8),

          // Refresh button
          InkWell(
            onTap: () => setState(() {}),
            borderRadius: BorderRadius.circular(16),
            child: Container(
              width: 32,
              height: 32,
              decoration: BoxDecoration(
                shape: BoxShape.circle,
                border: Border.all(color: isLight ? const Color(0xFFE5E7EB) : AppTheme.borderGlass),
              ),
              child: Icon(Icons.refresh, size: 15, color: isLight ? const Color(0xFF6B7280) : AppTheme.secondaryText),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildPillButton({
    required IconData icon,
    required String label,
    required VoidCallback? onTap,
    bool isAccent = true,
    required bool isLight,
  }) {
    final peachBg = !isLight
        ? AppTheme.accentOrange.withValues(alpha: 0.12)
        : const Color(0xFFFFF7ED);
    final peachBorder = !isLight
        ? AppTheme.accentOrange.withValues(alpha: 0.3)
        : const Color(0xFFFFEDD5);
    final orangeText = !isLight ? AppTheme.accentOrange : const Color(0xFFF97316);

    return InkWell(
      onTap: onTap,
      borderRadius: BorderRadius.circular(20),
      child: Container(
        height: 32,
        padding: const EdgeInsets.symmetric(horizontal: 12),
        decoration: BoxDecoration(
          color: isAccent ? peachBg : (isLight ? const Color(0xFFF3F4F6) : AppTheme.surfaceDim),
          borderRadius: BorderRadius.circular(20),
          border: Border.all(color: isAccent ? peachBorder : (isLight ? const Color(0xFFE5E7EB) : AppTheme.borderGlass)),
        ),
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            Icon(icon, size: 13, color: isAccent ? orangeText : (isLight ? const Color(0xFF4B5563) : AppTheme.secondaryText)),
            const SizedBox(width: 6),
            Text(
              label,
              style: TextStyle(
                fontSize: 11.5,
                fontWeight: FontWeight.w600,
                color: isAccent ? orangeText : (isLight ? const Color(0xFF374151) : AppTheme.secondaryText),
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildPillAction({
    required String label,
    required VoidCallback onTap,
    required bool isLight,
  }) {
    return InkWell(
      onTap: onTap,
      borderRadius: BorderRadius.circular(8),
      child: Container(
        height: 36,
        decoration: BoxDecoration(
          color: isLight ? const Color(0xFFF3F4F6) : AppTheme.cardBgElevated,
          borderRadius: BorderRadius.circular(8),
          border: Border.all(color: isLight ? const Color(0xFFE5E7EB) : AppTheme.borderGlass),
        ),
        alignment: Alignment.center,
        child: Row(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            Icon(
              Icons.add_circle_outline_rounded,
              size: 14,
              color: isLight ? const Color(0xFF6B7280) : AppTheme.secondaryText,
            ),
            const SizedBox(width: 6),
            Text(
              label,
              style: TextStyle(
                fontSize: 12,
                fontWeight: FontWeight.w600,
                color: isLight ? const Color(0xFF374151) : AppTheme.secondaryText,
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildSceneConnector(int boundaryIndex, {bool isLight = false}) {
    final transId = _sceneTransitions[boundaryIndex];
    final hasTransition = transId != null && transId != 'none';
    final transitionName = hasTransition
        ? (kTransitionPresets.where((p) => p.id == transId).firstOrNull ?? kTransitionPresets[0]).name
        : null;

    final orangeAccent = isLight ? const Color(0xFFF97316) : AppTheme.accentOrange;
    final peachBorder = isLight
        ? const Color(0xFFE5E7EB)
        : AppTheme.accentOrange.withValues(alpha: 0.35);

    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 4),
      child: Center(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            if (hasTransition && transitionName != null) ...[
              InkWell(
                onTap: () => _openTransitionGallery(boundaryIndex),
                borderRadius: BorderRadius.circular(12),
                child: Container(
                  margin: const EdgeInsets.only(bottom: 4),
                  padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 3),
                  decoration: BoxDecoration(
                    color: isLight ? const Color(0xFFF3F4F6) : AppTheme.cardBgElevated,
                    borderRadius: BorderRadius.circular(12),
                    border: Border.all(color: isLight ? const Color(0xFFE5E7EB) : AppTheme.borderGlass),
                    boxShadow: [
                      BoxShadow(
                        color: Colors.black.withValues(alpha: isLight ? 0.05 : 0.25),
                        blurRadius: 4,
                        offset: const Offset(0, 2),
                      ),
                    ],
                  ),
                  child: Text(
                    transitionName,
                    style: TextStyle(
                      fontSize: 10.5,
                      fontWeight: FontWeight.w600,
                      color: isLight ? const Color(0xFF1F2937) : Colors.white,
                    ),
                  ),
                ),
              ),
            ],
            InkWell(
              onTap: () => _openTransitionGallery(boundaryIndex),
              borderRadius: BorderRadius.circular(10),
              child: Container(
                width: 28,
                height: 20,
                decoration: BoxDecoration(
                  color: isLight ? Colors.white : AppTheme.cardBgElevated,
                  borderRadius: BorderRadius.circular(10),
                  border: Border.all(
                    color: hasTransition ? orangeAccent : peachBorder,
                    width: hasTransition ? 1.5 : 1.0,
                  ),
                  boxShadow: isLight
                      ? [
                          BoxShadow(
                            color: Colors.black.withValues(alpha: 0.04),
                            blurRadius: 2,
                            offset: const Offset(0, 1),
                          ),
                        ]
                      : null,
                ),
                child: Icon(
                  Icons.swap_horiz_rounded,
                  size: 13,
                  color: hasTransition ? orangeAccent : (isLight ? const Color(0xFF6B7280) : orangeAccent),
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildEmptyState() {
    return Container(
      padding: const EdgeInsets.all(24),
      decoration: BoxDecoration(
        color: AppTheme.cardBgElevated,
        borderRadius: BorderRadius.circular(12),
        border: Border.all(color: AppTheme.borderGlass),
      ),
      child: Center(
        child: Column(
          children: [
            Icon(Icons.video_library_outlined, size: 32, color: AppTheme.mutedText),
            const SizedBox(height: 8),
            Text(
              'No transcript scenes detected yet.\nTranscribe your audio to edit scene-by-scene.',
              textAlign: TextAlign.center,
              style: TextStyle(fontSize: 11.5, color: AppTheme.mutedText),
            ),
          ],
        ),
      ),
    );
  }
}
