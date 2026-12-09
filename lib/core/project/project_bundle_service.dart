import 'dart:convert';
import 'dart:io';
import 'package:path/path.dart' as p;
import 'package:uuid/uuid.dart';
import '../database/isar_service.dart';
import '../database/schemas/project.dart';
import '../database/schemas/word.dart';
import '../video/retention_progress_bar_models.dart';
import '../video/retention_progress_bar_service.dart';
import '../video/background_music_models.dart';
import '../video/background_music_service.dart';
import '../video/hook_title_models.dart';
import '../video/b_roll_models.dart';
import '../video/b_roll_storage_service.dart';
import '../video/editor_extended_prefs_service.dart';
import '../collaboration/project_comment.dart';
import '../collaboration/project_collaboration_service.dart';
import '../logger/logger_service.dart';

/// Bundle packaging service for exporting, sharing, and importing
/// complete CapStudio projects (.capstudio / .json).
class ProjectBundleService {
  ProjectBundleService._();
  static final ProjectBundleService instance = ProjectBundleService._();

  static const String currentBundleVersion = '1.0';
  static final _uuid = const Uuid();

  /// Serializes a [Project] and its entire schema graph into a structured Map.
  Map<String, dynamic> serialize(Project project) {
    final style = project.config.style;
    final hs = project.config.highlightStyle;
    final subs = project.config.subs;

    return {
      'format': 'CapStudioProject',
      'bundleVersion': currentBundleVersion,
      'exportedAt': DateTime.now().toIso8601String(),
      'project': {
        'projectId': project.projectId,
        'name': project.name,
        'videoPath': project.videoPath,
        'duration': project.duration,
        'width': project.width,
        'height': project.height,
        'trimStart': project.trimStart,
        'trimEnd': project.trimEnd,
        'status': project.status,
        'thumbnailPath': project.thumbnailPath,
        'config': {
          'name': project.config.name,
          'animation': project.config.animation,
          'shadow': project.config.shadow,
          'stroke': project.config.stroke,
          'background': project.config.background,
          'emojiPack': project.config.emojiPack,
          'style': {
            'fontFamily': style.fontFamily,
            'fontWeight': style.fontWeight,
            'textTransform': style.textTransform,
            'color': style.color,
            'fontSize': style.fontSize,
            'top': style.top,
            'left': style.left,
            'highlightBackground': style.highlightBackground,
            'letterSpacing': style.letterSpacing,
            'lineHeight': style.lineHeight,
          },
          'highlightStyle': {
            'mainColor': hs.mainColor,
            'secondColor': hs.secondColor,
            'thirdColor': hs.thirdColor,
          },
          'subs': {
            'chunkSize': subs.chunkSize,
            'chunkLineMaxLength': subs.chunkLineMaxLength,
          },
        },
        'words': project.words.map((w) => {
          'wordId': w.wordId,
          'text': w.text,
          'start': w.start,
          'end': w.end,
          'type': w.type,
          'speaker': w.speaker,
          'emoji': w.emoji,
          if (w.emojiConfig != null)
            'emojiConfig': {
              'x': w.emojiConfig!.x,
              'y': w.emojiConfig!.y,
              'scale': w.emojiConfig!.scale,
              'speed': w.emojiConfig!.speed,
            },
          'className': w.className,
          'confidence': w.confidence,
          'splitBefore': w.splitBefore,
          'hidden': w.hidden,
          'soundEffect': w.soundEffect,
          'soundVolume': w.soundVolume,
        }).toList(),
        'segments': project.segments?.map((s) => {
          'start': s.start,
          'end': s.end,
          'isDeleted': s.isDeleted,
        }).toList() ?? [],
        'retentionBar': RetentionProgressBarService.instance.getConfig(project.projectId).toJson(),
        'backgroundMusic': BackgroundMusicService.instance.getConfig(project.projectId).toJson(),
        'hookTitle': HookTitleService.instance.getConfig(project.projectId).toJson(),
        'bRollClips': BRollStorageService.instance.getClips(project.projectId).map((c) => c.toJson()).toList(),
        'extendedPrefs': EditorExtendedPrefsService.instance.getPrefs(project.projectId).toJson(),
        'comments': ProjectCollaborationService.instance.getCommentsSync(project.projectId).map((c) => c.toJson()).toList(),
      },
    };
  }

  /// Deserializes a CapStudio project JSON Map into a [Project] instance.
  Project deserialize(
    Map<String, dynamic> json, {
    bool generateNewId = true,
    String? overrideVideoPath,
  }) {
    final projMap = (json['project'] is Map)
        ? Map<String, dynamic>.from(json['project'] as Map)
        : json;

    final project = Project();

    if (generateNewId) {
      final now = DateTime.now().millisecondsSinceEpoch;
      project.projectId = 'proj_${now}_${_uuid.v4().substring(0, 8)}';
    } else {
      final rawId = projMap['projectId']?.toString() ?? 'proj_${_uuid.v4()}';
      project.projectId = rawId.replaceAll(RegExp(r'[^a-zA-Z0-9_-]'), '_');
    }

    project.name = projMap['name']?.toString() ?? 'Imported Project';
    project.videoPath = overrideVideoPath ?? (projMap['videoPath']?.toString() ?? '');
    final dur = (projMap['duration'] as num?)?.toDouble() ?? 0.0;
    project.duration = (dur.isNaN || dur.isInfinite || dur < 0.0) ? 0.0 : dur;
    project.width = ((projMap['width'] as num?)?.toInt() ?? 1080).clamp(1, 7680);
    project.height = ((projMap['height'] as num?)?.toInt() ?? 1920).clamp(1, 7680);
    final tStart = (projMap['trimStart'] as num?)?.toDouble() ?? 0.0;
    project.trimStart = (tStart.isNaN || tStart.isInfinite || tStart < 0.0) ? 0.0 : tStart;
    final tEnd = (projMap['trimEnd'] as num?)?.toDouble() ?? project.duration;
    project.trimEnd = (tEnd.isNaN || tEnd.isInfinite || tEnd < project.trimStart) ? project.duration : tEnd;
    project.status = projMap['status']?.toString() ?? 'draft';
    project.thumbnailPath = projMap['thumbnailPath']?.toString();
    project.createdAt = DateTime.now();

    // Config deserialization
    final cfgMap = (projMap['config'] is Map)
        ? Map<String, dynamic>.from(projMap['config'] as Map)
        : <String, dynamic>{};
    final config = ProjectConfigSchema()
      ..name = cfgMap['name']?.toString() ?? ''
      ..animation = cfgMap['animation']?.toString() ?? 'none'
      ..shadow = cfgMap['shadow']?.toString() ?? 'none'
      ..stroke = cfgMap['stroke']?.toString() ?? 'none'
      ..background = cfgMap['background']?.toString()
      ..emojiPack = cfgMap['emojiPack']?.toString();

    // Style
    final styleMap = (cfgMap['style'] is Map)
        ? Map<String, dynamic>.from(cfgMap['style'] as Map)
        : <String, dynamic>{};
    config.style = StyleConfigSchema()
      ..fontFamily = styleMap['fontFamily']?.toString() ?? 'Arial'
      ..fontWeight = styleMap['fontWeight']?.toString() ?? '500'
      ..textTransform = styleMap['textTransform']?.toString() ?? 'none'
      ..color = styleMap['color']?.toString() ?? '#ffffff'
      ..fontSize = (styleMap['fontSize'] as num?)?.toDouble() ?? 24.0
      ..top = (styleMap['top'] as num?)?.toDouble() ?? 50.0
      ..left = (styleMap['left'] as num?)?.toDouble() ?? 50.0
      ..highlightBackground = styleMap['highlightBackground'] as bool?
      ..letterSpacing = (styleMap['letterSpacing'] as num?)?.toDouble()
      ..lineHeight = (styleMap['lineHeight'] as num?)?.toDouble();

    // Highlight Style
    final hsMap = (cfgMap['highlightStyle'] is Map)
        ? Map<String, dynamic>.from(cfgMap['highlightStyle'] as Map)
        : <String, dynamic>{};
    config.highlightStyle = HighlightStyleSchema()
      ..mainColor = hsMap['mainColor']?.toString() ?? '#f97316'
      ..secondColor = hsMap['secondColor']?.toString() ?? '#ffffff'
      ..thirdColor = hsMap['thirdColor']?.toString() ?? '#ffffff';

    // Subs
    final subsMap = (cfgMap['subs'] is Map)
        ? Map<String, dynamic>.from(cfgMap['subs'] as Map)
        : <String, dynamic>{};
    config.subs = SubtitleConfigSchema()
      ..chunkSize = (subsMap['chunkSize'] as num?)?.toInt() ?? 3
      ..chunkLineMaxLength = (subsMap['chunkLineMaxLength'] as num?)?.toInt() ?? 20;

    project.config = config;

    // Words
    final rawWords = (projMap['words'] is List) ? (projMap['words'] as List<dynamic>) : const <dynamic>[];
    project.words = rawWords.map((raw) {
      final wMap = (raw is Map) ? Map<String, dynamic>.from(raw) : <String, dynamic>{};
      final rawStart = (wMap['start'] as num?)?.toDouble();
      final sanitizedStart = (rawStart != null && !rawStart.isNaN && !rawStart.isInfinite && rawStart >= 0.0) ? rawStart : null;
      final rawEnd = (wMap['end'] as num?)?.toDouble();
      final sanitizedEnd = (rawEnd != null && !rawEnd.isNaN && !rawEnd.isInfinite && (sanitizedStart == null || rawEnd >= sanitizedStart)) ? rawEnd : (sanitizedStart != null ? sanitizedStart + 0.5 : null);
      final word = WordSchema()
        ..wordId = wMap['wordId']?.toString() ?? _uuid.v4()
        ..text = wMap['text']?.toString() ?? ''
        ..start = sanitizedStart
        ..end = sanitizedEnd
        ..type = wMap['type']?.toString() ?? 'word'
        ..speaker = wMap['speaker']?.toString()
        ..emoji = wMap['emoji']?.toString()
        ..className = wMap['className']?.toString()
        ..confidence = (wMap['confidence'] as num?)?.toDouble() ?? 1.0
        ..splitBefore = wMap['splitBefore'] as bool?
        ..hidden = wMap['hidden'] as bool?
        ..soundEffect = wMap['soundEffect']?.toString()
        ..soundVolume = (wMap['soundVolume'] as num?)?.toInt();
      if (wMap['emojiConfig'] is Map) {
        final ecMap = Map<String, dynamic>.from(wMap['emojiConfig'] as Map);
        word.emojiConfig = EmojiConfigSchema()
          ..x = (ecMap['x'] as num?)?.toDouble() ?? 0.0
          ..y = (ecMap['y'] as num?)?.toDouble() ?? 0.0
          ..scale = (ecMap['scale'] as num?)?.toDouble() ?? 1.0
          ..speed = (ecMap['speed'] as num?)?.toDouble() ?? 1.0;
      }
      return word;
    }).toList();

    // Segments
    final rawSegments = (projMap['segments'] is List) ? (projMap['segments'] as List<dynamic>) : const <dynamic>[];
    if (rawSegments.isNotEmpty) {
      project.segments = rawSegments.map((raw) {
        final sMap = (raw is Map) ? Map<String, dynamic>.from(raw) : <String, dynamic>{};
        final rawStart = (sMap['start'] as num?)?.toDouble();
        final rawEnd = (sMap['end'] as num?)?.toDouble();
        final safeStart = (rawStart != null && !rawStart.isNaN && !rawStart.isInfinite && rawStart >= 0.0)
            ? rawStart
            : 0.0;
        final safeEnd = (rawEnd != null && !rawEnd.isNaN && !rawEnd.isInfinite && rawEnd >= safeStart)
            ? rawEnd
            : safeStart;
        return VideoSegmentSchema()
          ..start = safeStart
          ..end = safeEnd
          ..isDeleted = sMap['isDeleted'] as bool?;
      }).toList();
    }

    // Retention Progress Bar
    if (projMap['retentionBar'] is Map) {
      final rbConfig = RetentionProgressBarConfig.fromJson(
        Map<String, dynamic>.from(projMap['retentionBar'] as Map),
      );
      RetentionProgressBarService.instance.saveConfig(project.projectId, rbConfig);
    }

    // Background Music
    if (projMap['backgroundMusic'] is Map) {
      final bgmConfig = BackgroundMusicConfig.fromJson(
        Map<String, dynamic>.from(projMap['backgroundMusic'] as Map),
      );
      BackgroundMusicService.instance.saveConfig(project.projectId, bgmConfig);
    }

    // Hook Title
    if (projMap['hookTitle'] is Map) {
      final htConfig = HookTitleConfig.fromJson(
        Map<String, dynamic>.from(projMap['hookTitle'] as Map),
      );
      HookTitleService.instance.saveConfig(project.projectId, htConfig);
    }

    // B-Roll Clips
    final rawBRoll = (projMap['bRollClips'] is List) ? (projMap['bRollClips'] as List<dynamic>) : const <dynamic>[];
    if (rawBRoll.isNotEmpty) {
      final clips = rawBRoll
          .whereType<Map<dynamic, dynamic>>()
          .map((m) => BRollClip.fromJson(Map<String, dynamic>.from(m)))
          .toList();
      BRollStorageService.instance.saveClips(project.projectId, clips);
    }

    // Extended Editor Preferences
    if (projMap['extendedPrefs'] is Map) {
      final extPrefs = EditorExtendedPrefs.fromJson(
        Map<String, dynamic>.from(projMap['extendedPrefs'] as Map),
      );
      EditorExtendedPrefsService.instance.savePrefs(project.projectId, extPrefs);
    }

    // Collaboration / Review Comments
    final rawComments = (projMap['comments'] is List) ? (projMap['comments'] as List<dynamic>) : const <dynamic>[];
    if (rawComments.isNotEmpty) {
      final comments = rawComments
          .whereType<Map<dynamic, dynamic>>()
          .map((m) => ProjectComment.fromJson(Map<String, dynamic>.from(m)).copyWith(projectId: project.projectId))
          .toList();
      ProjectCollaborationService.instance.saveComments(project.projectId, comments);
    }

    return project;
  }

  /// Safely deserializes any dynamic JSON representation (Map or List) into a [Project].
  /// Handles both standard project bundles, list-wrapped bundles, and raw caption lists.
  Project deserializeDynamic(
    dynamic rawJson, {
    bool generateNewId = true,
    String? overrideVideoPath,
    String? defaultName,
  }) {
    if (rawJson is Map) {
      return deserialize(
        Map<String, dynamic>.from(rawJson),
        generateNewId: generateNewId,
        overrideVideoPath: overrideVideoPath,
      );
    }

    if (rawJson is List) {
      if (rawJson.isEmpty) {
        throw const FormatException('The imported project file is empty.');
      }
      final firstItem = rawJson.first;
      if (firstItem is Map) {
        final itemMap = Map<String, dynamic>.from(firstItem);
        // Case A: array containing full project objects
        if (itemMap.containsKey('project') ||
            itemMap.containsKey('format') ||
            itemMap.containsKey('projectId') ||
            itemMap.containsKey('words') && itemMap['words'] is List) {
          return deserialize(
            itemMap,
            generateNewId: generateNewId,
            overrideVideoPath: overrideVideoPath,
          );
        }

        // Case B: array of caption words / subtitles: [{text: "Hello", start: 0.0, end: 1.0}, ...]
        if (itemMap.containsKey('text') || itemMap.containsKey('word') || itemMap.containsKey('start')) {
          final project = Project();
          final now = DateTime.now().millisecondsSinceEpoch;
          project.projectId = 'proj_${now}_${_uuid.v4().substring(0, 8)}';
          project.name = defaultName ?? 'Imported Captions';
          project.videoPath = overrideVideoPath ?? '';
          project.createdAt = DateTime.now();
          project.status = 'draft';

          project.config = ProjectConfigSchema()
            ..name = project.name
            ..animation = 'none'
            ..shadow = 'none'
            ..stroke = 'none'
            ..background = 'pill'
            ..style = (StyleConfigSchema()
              ..fontFamily = 'Montserrat'
              ..fontWeight = '700'
              ..color = '#ffffff'
              ..fontSize = 30.0
              ..top = 80.0)
            ..highlightStyle = (HighlightStyleSchema()
              ..mainColor = '#ffffff'
              ..secondColor = '#ffffff'
              ..thirdColor = '#ffffff')
            ..subs = (SubtitleConfigSchema()
              ..chunkSize = 4
              ..chunkLineMaxLength = 32);

          double maxEnd = 0.0;
          project.words = rawJson.whereType<Map<dynamic, dynamic>>().map((m) {
            final wMap = Map<String, dynamic>.from(m);
            final text = (wMap['text'] ?? wMap['word'] ?? '').toString();
            final rawStart = (wMap['start'] as num?)?.toDouble() ?? 0.0;
            final start = (rawStart.isNaN || rawStart.isInfinite || rawStart < 0.0) ? 0.0 : rawStart;
            final rawEnd = (wMap['end'] as num?)?.toDouble() ?? (start + 0.5);
            final end = (rawEnd.isNaN || rawEnd.isInfinite || rawEnd < start) ? (start + 0.5) : rawEnd;
            if (end > maxEnd) maxEnd = end;
            final word = WordSchema()
              ..wordId = wMap['wordId']?.toString() ?? _uuid.v4()
              ..text = text
              ..start = start
              ..end = end
              ..type = wMap['type']?.toString() ?? 'word'
              ..speaker = wMap['speaker']?.toString()
              ..emoji = wMap['emoji']?.toString()
              ..className = wMap['className']?.toString()
              ..confidence = (wMap['confidence'] as num?)?.toDouble() ?? 1.0
              ..splitBefore = wMap['splitBefore'] as bool?
              ..hidden = wMap['hidden'] as bool?
              ..soundEffect = wMap['soundEffect']?.toString()
              ..soundVolume = (wMap['soundVolume'] as num?)?.toInt();
            if (wMap['emojiConfig'] is Map) {
              final ecMap = Map<String, dynamic>.from(wMap['emojiConfig'] as Map);
              word.emojiConfig = EmojiConfigSchema()
                ..x = (ecMap['x'] as num?)?.toDouble() ?? 0.0
                ..y = (ecMap['y'] as num?)?.toDouble() ?? 0.0
                ..scale = (ecMap['scale'] as num?)?.toDouble() ?? 1.0
                ..speed = (ecMap['speed'] as num?)?.toDouble() ?? 1.0;
            }
            return word;
          }).toList();

          project.duration = maxEnd;
          project.trimEnd = maxEnd;
          return project;
        }

        // Fallback: deserialize first item
        return deserialize(
          itemMap,
          generateNewId: generateNewId,
          overrideVideoPath: overrideVideoPath,
        );
      }
      throw const FormatException('Unrecognized list format in project bundle.');
    }

    throw FormatException('Expected a JSON Object or List, but got ${rawJson.runtimeType}');
  }

  /// Exports a project to a .capstudio bundle file.
  Future<File> exportProjectToFile(Project project, String destinationFilePath) async {
    final map = serialize(project);
    final jsonStr = const JsonEncoder.withIndent('  ').convert(map);
    final file = File(destinationFilePath);
    final parentDir = file.parent;
    if (!await parentDir.exists()) {
      await parentDir.create(recursive: true);
    }
    await file.writeAsString(jsonStr);
    LoggerService.instance.action('ProjectBundleService', 'Exported project "${project.name}" to $destinationFilePath');
    return file;
  }

  /// Imports a project from a .capstudio or .json file and saves it in the database.
  Future<Project> importProjectFromFile(
    String filePath, {
    bool generateNewId = true,
    String? overrideVideoPath,
  }) async {
    final file = File(filePath);
    if (!await file.exists()) {
      throw FileNotFoundException('Project bundle file not found at: $filePath');
    }
    final fileLength = await file.length();
    if (fileLength > 50 * 1024 * 1024) {
      throw const FormatException('Project bundle file exceeds maximum supported size of 50 MB.');
    }

    final content = await file.readAsString();
    final dynamic decoded = json.decode(content);
    final baseName = p.basenameWithoutExtension(filePath);
    final project = deserializeDynamic(
      decoded,
      generateNewId: generateNewId,
      overrideVideoPath: overrideVideoPath,
      defaultName: baseName,
    );

    await IsarService.instance.saveProject(project);
    LoggerService.instance.action('ProjectBundleService', 'Imported project "${project.name}" with ID: ${project.projectId}');
    return project;
  }
}

class FileNotFoundException implements Exception {
  final String message;
  FileNotFoundException(this.message);
  @override
  String toString() => message;
}
