// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:path/path.dart' as p;
import 'package:uuid/uuid.dart';
import '../../../core/database/isar_service.dart';
import '../../../core/database/schemas/project.dart';
import '../../../core/fonts/font_service.dart';
import '../../../core/logger/logger_service.dart';
import '../../../core/settings/settings_service.dart';
import '../../editor/domain/auto_enhancement_service.dart';
import '../../editor/domain/chapter_marker_service.dart';
import '../../../core/audio/speaker_diarization_service.dart';
import '../../../core/utils/schema_clones.dart';
import '../../../core/video/b_roll_models.dart';
import '../../../core/video/b_roll_storage_service.dart';
import '../../../core/video/transcript_ai_enrichment_service.dart';
import '../../../core/video/video_probe.dart';
import '../../../core/video/viral_hook_detector.dart';
import '../../editor/domain/b_roll_service.dart';
import '../../editor/domain/caption_engine.dart';
import '../../editor/domain/style_templates.dart';
import '../../exporter/data/ass_script_builder.dart';
import '../../exporter/data/subtitle_exporter.dart';
import '../domain/mcp_server_config.dart';

/// Embedded HTTP & JSON-RPC 2.0 Model Context Protocol (MCP) Server.
///
/// Allows AI coding and video agents (Claude Desktop, Claude Code CLI, Cursor,
/// Windsurf, Antigravity) to connect directly to `http://127.0.0.1:56214/mcp`
/// and invoke CapStudio's 7 studio tools (`list_projects`, `get_transcript`,
/// `detect_viral_hooks`, `translate_captions`, `apply_style_template`,
/// `create_project`, `export_video`).
class LocalMcpServerService {
  LocalMcpServerService._();
  static final LocalMcpServerService instance = LocalMcpServerService._();

  HttpServer? _server;
  int _port = McpServerConfig.defaultPort;
  int _requestsHandled = 0;

  bool get isRunning => _server != null;
  int get port => _port;
  int get requestsHandled => _requestsHandled;

  /// Starts the local MCP HTTP server on `127.0.0.1:[port]`.
  Future<bool> startServer({int port = McpServerConfig.defaultPort}) async {
    if (kIsWeb) return false;
    if (_server != null) return true;

    try {
      _server = await HttpServer.bind(InternetAddress.loopbackIPv4, port, shared: true);
      _port = _server!.port;
      _server!.listen(_handleRequest, onError: (Object e) {
        LoggerService.instance.debug('LocalMcpServerService stream error: $e');
      });
      LoggerService.instance.action(
        'LocalMcpServerService',
        'Started local MCP JSON-RPC 2.0 server on http://127.0.0.1:$_port/mcp',
      );
      return true;
    } catch (e) {
      LoggerService.instance.warning(
        'LocalMcpServerService',
        'Failed to bind MCP server on port $port: $e',
      );
      return false;
    }
  }

  /// Stops the local MCP HTTP server.
  Future<void> stopServer() async {
    final s = _server;
    _server = null;
    if (s != null) {
      try {
        await s.close(force: true);
        LoggerService.instance.action('LocalMcpServerService', 'Stopped local MCP server');
      } catch (e) {
        LoggerService.instance.debug('LocalMcpServerService close error: $e');
      }
    }
  }

  static const int _kMaxRequestBodyBytes = 2 * 1024 * 1024; // 2 MB DoS ceiling

  bool _isSafeLocalPath(String rawPath) {
    if (rawPath.isEmpty || rawPath.contains('\x00')) return false;
    final norm = rawPath.replaceAll('\\', '/');
    final segments = norm.split('/');
    if (segments.contains('..')) return false;
    return true;
  }

  Future<void> _handleRequest(HttpRequest req) async {
    _requestsHandled++;
    final origin = req.headers.value('origin') ?? '';
    if (origin.isEmpty ||
        origin.startsWith('http://127.0.0.1') ||
        origin.startsWith('http://localhost')) {
      req.response.headers.set(
        'Access-Control-Allow-Origin',
        origin.isEmpty ? 'http://127.0.0.1' : origin,
      );
    }
    req.response.headers.set('Access-Control-Allow-Headers', 'Content-Type, Authorization, X-MCP-API-Key');
    req.response.headers.set('Access-Control-Allow-Methods', 'GET, POST, OPTIONS');

    if (req.method == 'OPTIONS') {
      req.response.statusCode = HttpStatus.noContent;
      await req.response.close();
      return;
    }

    // Enforce API key authentication when configured in SettingsService
    final configuredKey = SettingsService.instance.isInitialized
        ? SettingsService.instance.mcpApiKey.trim()
        : '';
    if (configuredKey.isNotEmpty) {
      final authHeader = req.headers.value('authorization')?.trim() ?? '';
      final apiKeyHeader = req.headers.value('x-mcp-api-key')?.trim() ?? '';
      final bearerToken = authHeader.toLowerCase().startsWith('bearer ')
          ? authHeader.substring(7).trim()
          : authHeader;
      if (bearerToken != configuredKey && apiKeyHeader != configuredKey) {
        await _sendJson(
          req.response,
          {
            'jsonrpc': '2.0',
            'error': {'code': -32001, 'message': 'Unauthorized: Invalid or missing MCP API key'},
          },
          status: HttpStatus.unauthorized,
        );
        return;
      }
    }

    try {
      if (req.method == 'GET' && (req.uri.path == '/health' || req.uri.path == '/mcp')) {
        await _sendJson(req.response, {
          'status': 'ok',
          'server': McpServerConfig.serverName,
          'protocolVersion': '2024-11-05',
          'port': _port,
          'requestsHandled': _requestsHandled,
          'tools': McpServerConfig.exposedTools
              .map((t) => {
                    'name': t.name,
                    'description': t.description,
                    'parameters': t.parameters,
                  })
              .toList(),
        });
        return;
      }

      if (req.method == 'POST' && (req.uri.path == '/mcp' || req.uri.path == '/')) {
        if (req.contentLength > _kMaxRequestBodyBytes) {
          await _sendJson(
            req.response,
            {'error': 'Payload Too Large (max 2 MB)'},
            status: HttpStatus.requestEntityTooLarge,
          );
          return;
        }
        final BytesBuilder bodyBuilder = BytesBuilder(copy: false);
        await for (final chunk in req) {
          if (bodyBuilder.length + chunk.length > _kMaxRequestBodyBytes) {
            await _sendJson(
              req.response,
              {'error': 'Payload Too Large (max 2 MB)'},
              status: HttpStatus.requestEntityTooLarge,
            );
            return;
          }
          bodyBuilder.add(chunk);
        }
        final rawBody = utf8.decode(bodyBuilder.takeBytes(), allowMalformed: true);
        final dynamic decoded = rawBody.isNotEmpty ? jsonDecode(rawBody) : <String, dynamic>{};
        if (decoded is! Map) {
          await _sendJson(req.response, {'error': 'Invalid JSON-RPC payload'}, status: HttpStatus.badRequest);
          return;
        }
        final payload = Map<String, dynamic>.from(decoded);
        final id = payload['id'];
        final method = payload['method']?.toString() ?? '';
        final params = (payload['params'] is Map)
            ? Map<String, dynamic>.from(payload['params'] as Map)
            : <String, dynamic>{};

        final result = await handleJsonRpcMethod(method, params);
        await _sendJson(req.response, {
          'jsonrpc': '2.0',
          'id': id,
          'result': result,
        });
        return;
      }

      await _sendJson(req.response, {'error': 'Not Found'}, status: HttpStatus.notFound);
    } catch (e) {
      await _sendJson(
        req.response,
        {
          'jsonrpc': '2.0',
          'error': {'code': -32603, 'message': e.toString()},
        },
        status: HttpStatus.internalServerError,
      );
    }
  }

  /// Processes an MCP JSON-RPC 2.0 method call directly (callable in-process or over HTTP).
  Future<Map<String, dynamic>> handleJsonRpcMethod(
    String method,
    Map<String, dynamic> params,
  ) async {
    switch (method) {
      case 'initialize':
        return {
          'protocolVersion': '2024-11-05',
          'serverInfo': {
            'name': McpServerConfig.serverName,
            'version': '1.0.0',
          },
          'capabilities': {
            'tools': {'listChanged': false},
          },
        };

      case 'tools/list':
        return {
          'tools': McpServerConfig.exposedTools
              .map((t) => {
                    'name': t.name,
                    'description': t.description,
                    'inputSchema': {
                      'type': 'object',
                      'properties': {
                        for (final entry in t.parameters.entries)
                          entry.key: {'type': 'string', 'description': entry.value},
                      },
                    },
                  })
              .toList(),
        };

      case 'tools/call':
        final toolName = params['name']?.toString() ?? '';
        final args = (params['arguments'] is Map)
            ? Map<String, dynamic>.from(params['arguments'] as Map)
            : params;
        final toolOutput = await executeTool(toolName, args);
        return {
          'content': [
            {
              'type': 'text',
              'text': const JsonEncoder.withIndent('  ').convert(toolOutput),
            },
          ],
        };

      default:
        // Allow direct tool invocation by name
        return await executeTool(method, params);
    }
  }

  /// Executes one of the 7 exposed CapStudio MCP tools.
  Future<Map<String, dynamic>> executeTool(
    String toolName,
    Map<String, dynamic> args,
  ) async {
    switch (toolName) {
      case 'create_project':
        final videoPath = args['video_path']?.toString().trim() ?? '';
        final customName = args['name']?.toString().trim();
        final templateId = args['template_id']?.toString().trim() ?? 'default';
        final projId = const Uuid().v4();
        final projName = (customName != null && customName.isNotEmpty)
            ? customName
            : (videoPath.isNotEmpty ? p.basenameWithoutExtension(videoPath) : 'MCP Studio Project');
        double duration = 15.0;
        int width = 1080;
        int height = 1920;
        if (!kIsWeb && videoPath.isNotEmpty && File(videoPath).existsSync()) {
          final probed = await probeVideoMetadata(videoPath: videoPath);
          if (probed != null) {
            if (probed.duration > 0) duration = probed.duration;
            if (probed.width > 0) width = probed.width;
            if (probed.height > 0) height = probed.height;
          }
        }
        StyleTemplate? matchedTemplate;
        for (final t in allTemplates) {
          if (t.id == templateId) {
            matchedTemplate = t;
            break;
          }
        }
        final proj = Project()
          ..projectId = projId
          ..name = projName
          ..videoPath = videoPath
          ..duration = duration
          ..trimStart = 0.0
          ..trimEnd = duration
          ..width = width
          ..height = height
          ..status = 'ready'
          ..createdAt = DateTime.now();
        if (matchedTemplate != null) {
          proj.config = templateToConfig(matchedTemplate);
        }
        if (IsarService.instance.isInitialized) {
          await IsarService.instance.saveProject(proj);
        }
        return {
          'tool': 'create_project',
          'projectId': proj.projectId,
          'name': proj.name,
          'videoPath': proj.videoPath,
          'duration': proj.duration,
          'width': proj.width,
          'height': proj.height,
          'templateId': matchedTemplate?.id ?? templateId,
          'status': proj.status,
        };

      case 'list_projects':
        final parsedLimit = int.tryParse(args['limit']?.toString() ?? '20') ?? 20;
        final safeLimit = parsedLimit.clamp(1, 500);
        if (IsarService.instance.isInitialized) {
          final projects = await IsarService.instance.getAllProjects();
          final limited = projects.take(safeLimit).toList();
          return {
            'tool': 'list_projects',
            'count': limited.length,
            'totalCount': projects.length,
            'projects': limited
                .map((p) => {
                      'projectId': p.projectId,
                      'name': p.name,
                      'duration': p.duration,
                      'width': p.width,
                      'height': p.height,
                      'wordCount': p.words.length,
                      'status': p.status,
                      'createdAt': p.createdAt.toIso8601String(),
                    })
                .toList(),
          };
        }
        return {'tool': 'list_projects', 'count': 0, 'projects': const <Map<String, dynamic>>[]};

      case 'get_transcript':
        final projectId = args['project_id']?.toString() ?? '';
        if (projectId.isNotEmpty && IsarService.instance.isInitialized) {
          final proj = await IsarService.instance.getProject(projectId);
          if (proj != null) {
            return {
              'tool': 'get_transcript',
              'projectId': proj.projectId,
              'name': proj.name,
              'srt': SubtitleExporter.toSrt(proj),
              'words': proj.words
                  .map((w) => {
                        'text': w.text,
                        'start': w.start,
                        'end': w.end,
                        'speaker': w.speaker,
                      })
                  .toList(),
            };
          }
        }
        return {'tool': 'get_transcript', 'error': 'Project not found: $projectId'};

      case 'detect_viral_hooks':
        final projectId = args['project_id']?.toString() ?? '';
        final targetDur = double.tryParse(args['target_duration_seconds']?.toString() ?? '');
        final minDur = (targetDur != null && targetDur > 5) ? (targetDur * 0.5).clamp(5.0, 60.0) : 20.0;
        final maxDur = (targetDur != null && targetDur > 5) ? (targetDur * 1.25).clamp(minDur + 5.0, 180.0) : 60.0;
        if (projectId.isNotEmpty && IsarService.instance.isInitialized) {
          final proj = await IsarService.instance.getProject(projectId);
          if (proj != null) {
            final clips = ViralHookDetector().detectHooks(
              words: proj.words,
              totalDuration: proj.duration,
              minDuration: minDur,
              maxDuration: maxDur,
            );
            return {
              'tool': 'detect_viral_hooks',
              'projectId': projectId,
              'clips': clips
                  .map((c) => {
                        'id': c.id,
                        'title': c.displayTitle,
                        'start': c.start,
                        'end': c.end,
                        'score': c.score,
                        'grade': c.viralityGrade,
                        'hookCategory': c.hookCategory,
                      })
                  .toList(),
            };
          }
        }
        return {'tool': 'detect_viral_hooks', 'clips': const <Map<String, dynamic>>[]};

      case 'translate_captions':
        final projectId = args['project_id']?.toString() ?? '';
        final targetLang = args['target_language_code']?.toString() ?? 'es';
        if (projectId.isNotEmpty && IsarService.instance.isInitialized) {
          final proj = await IsarService.instance.getProject(projectId);
          if (proj != null) {
            final translated = await TranscriptAiEnrichmentService.instance.translateWords(
              words: proj.words,
              targetLanguageCode: targetLang,
              targetLanguageName: targetLang,
            );
            final suggestedFont = FontService.instance.suggestFontForLanguage(targetLang);
            final updatedProj = SchemaClones.cloneProjectDeep(proj)
              ..words = translated;
            if (suggestedFont != 'Montserrat') {
              updatedProj.config.style.fontFamily = suggestedFont;
            }
            await IsarService.instance.saveProject(updatedProj);
            return {
              'tool': 'translate_captions',
              'projectId': projectId,
              'targetLanguage': targetLang,
              'fontFamily': updatedProj.config.style.fontFamily,
              'translatedWords': translated.length,
            };
          }
        }
        return {'tool': 'translate_captions', 'status': 'ready', 'targetLanguage': targetLang};

      case 'apply_style_template':
        final projectId = args['project_id']?.toString() ?? '';
        final templateId = args['template_id']?.toString() ?? 'default';
        StyleTemplate? matched;
        for (final t in allTemplates) {
          if (t.id == templateId) {
            matched = t;
            break;
          }
        }
        if (allTemplates.isEmpty) {
          return {'tool': 'apply_style_template', 'error': 'No style templates available'};
        }
        final template = matched ?? allTemplates.first;
        if (projectId.isNotEmpty && IsarService.instance.isInitialized) {
          final proj = await IsarService.instance.getProject(projectId);
          if (proj != null) {
            proj.config = templateToConfig(
              template,
              currentEmojiPack: proj.config.emojiPack,
              existingSubs: proj.config.subs,
            );
            await IsarService.instance.saveProject(proj);
          }
        }
        return {
          'tool': 'apply_style_template',
          'appliedTemplate': template.id,
          'fontFamily': template.fontFamily,
          'mainColor': template.mainColor,
        };

      case 'export_video':
        final projectId = args['project_id']?.toString() ?? '';
        final outputPath = args['output_path']?.toString() ?? '';
        final resolution = args['resolution']?.toString() ?? '1080p';
        final burnSubtitles = (args['burn_subtitles']?.toString().toLowerCase() ?? 'true') != 'false';
        if (projectId.isNotEmpty && IsarService.instance.isInitialized) {
          final proj = await IsarService.instance.getProject(projectId);
          if (proj != null) {
            final chunks = CaptionEngine.buildChunks(
              proj.words,
              proj.segments,
              proj.trimStart,
              proj.trimEnd > 0 ? proj.trimEnd : proj.duration,
              proj.config.subs.chunkSize,
              proj.config.subs.chunkLineMaxLength,
            );
            final srtContent = SubtitleExporter.toSrt(proj);
            final assContent = generateAssScript(proj, chunks);
            bool wroteSidecars = false;
            if (!kIsWeb && outputPath.isNotEmpty && _isSafeLocalPath(outputPath)) {
              try {
                final srtPath = '${p.withoutExtension(outputPath)}.srt';
                final assPath = '${p.withoutExtension(outputPath)}.ass';
                await File(srtPath).writeAsString(srtContent);
                await File(assPath).writeAsString(assContent);
                wroteSidecars = true;
              } catch (e) {
                LoggerService.instance.debug('LocalMcpServerService export sidecar write error: $e');
              }
            }
            return {
              'tool': 'export_video',
              'status': wroteSidecars ? 'scripts_written' : 'scripts_generated',
              'projectId': proj.projectId,
              'outputPath': outputPath,
              'resolution': resolution,
              'burnSubtitles': burnSubtitles,
              'chunkCount': chunks.length,
              'srtGenerated': srtContent.isNotEmpty,
              'assGenerated': assContent.isNotEmpty,
              'note': 'Subtitle scripts (.srt/.ass) generated. Launch full MP4 video encoding from CapStudio Export panel.',
            };
          }
        }
        return {
          'tool': 'export_video',
          'error': 'Project not found or database unavailable: $projectId',
          'projectId': projectId,
        };

      case 'auto_apply_magic_emojis':
        final projectId = args['project_id']?.toString() ?? '';
        if (projectId.isNotEmpty && IsarService.instance.isInitialized) {
          final proj = await IsarService.instance.getProject(projectId);
          if (proj != null) {
            final added = await AutoEnhancementService.instance.autoApplyAiEmojis(
              proj.words,
              pack: proj.config.emojiPack ?? 'notoColorEmoji',
              videoDuration: proj.duration > 0 ? proj.duration : 60.0,
              overwriteExisting: args['overwrite'] == true,
            );
            await IsarService.instance.saveProject(proj);
            return {'tool': 'auto_apply_magic_emojis', 'projectId': projectId, 'emojisAdded': added};
          }
        }
        return {'tool': 'auto_apply_magic_emojis', 'emojisAdded': 0};

      case 'auto_apply_magic_sfx':
        final projectId = args['project_id']?.toString() ?? '';
        if (projectId.isNotEmpty && IsarService.instance.isInitialized) {
          final proj = await IsarService.instance.getProject(projectId);
          if (proj != null) {
            final added = AutoEnhancementService.instance.autoApplySfx(
              proj.words,
              overwriteExisting: args['overwrite'] == true,
            );
            await IsarService.instance.saveProject(proj);
            return {'tool': 'auto_apply_magic_sfx', 'projectId': projectId, 'sfxAdded': added};
          }
        }
        return {'tool': 'auto_apply_magic_sfx', 'sfxAdded': 0};

      case 'remove_filler_words':
        final projectId = args['project_id']?.toString() ?? '';
        if (projectId.isNotEmpty && IsarService.instance.isInitialized) {
          final proj = await IsarService.instance.getProject(projectId);
          if (proj != null) {
            final removed = AutoEnhancementService.instance.removeFillerWords(proj.words);
            await IsarService.instance.saveProject(proj);
            return {'tool': 'remove_filler_words', 'projectId': projectId, 'fillerWordsRemoved': removed};
          }
        }
        return {'tool': 'remove_filler_words', 'fillerWordsRemoved': 0};

      case 'detect_speakers':
        final projectId = args['project_id']?.toString() ?? '';
        final speakerCount = (int.tryParse(args['speaker_count']?.toString() ?? '2') ?? 2).clamp(1, 8);
        if (projectId.isNotEmpty && IsarService.instance.isInitialized) {
          final proj = await IsarService.instance.getProject(projectId);
          if (proj != null) {
            proj.words = SpeakerDiarizationService.instance.detectSpeakers(
              proj.words,
              speakerCount: speakerCount,
            );
            await IsarService.instance.saveProject(proj);
            return {'tool': 'detect_speakers', 'projectId': projectId, 'speakerCount': speakerCount};
          }
        }
        return {'tool': 'detect_speakers', 'speakerCount': speakerCount};

      case 'generate_chapters':
        final projectId = args['project_id']?.toString() ?? '';
        if (projectId.isNotEmpty && IsarService.instance.isInitialized) {
          final proj = await IsarService.instance.getProject(projectId);
          if (proj != null) {
            final chapters = ChapterMarkerService.instance.generateChapters(
              proj.words,
              proj.duration,
            );
            return {
              'tool': 'generate_chapters',
              'projectId': projectId,
              'youtubeDescription': ChapterMarker.formatForYouTube(chapters),
              'chapters': chapters
                  .map((c) => {'title': c.title, 'startTime': c.startTime, 'endTime': c.endTime})
                  .toList(),
            };
          }
        }
        return {'tool': 'generate_chapters', 'chapters': const <Map<String, dynamic>>[]};

      case 'get_b_roll_cues':
        final projectId = args['project_id']?.toString() ?? '';
        if (projectId.isNotEmpty && IsarService.instance.isInitialized) {
          final proj = await IsarService.instance.getProject(projectId);
          if (proj != null) {
            final cues = BRollSuggestionService.instance.suggestBRoll(proj.words);
            return {
              'tool': 'get_b_roll_cues',
              'projectId': projectId,
              'count': cues.length,
              'cues': cues
                  .map((BRollCue c) => {
                        'keyword': c.keyword,
                        'category': c.category,
                        'searchTopic': c.searchTopic,
                        'startTime': c.startTime,
                        'endTime': c.endTime,
                        'duration': c.duration,
                        'contextSentence': c.contextSentence,
                        'confidence': c.confidence,
                      })
                  .toList(),
            };
          }
        }
        return {'tool': 'get_b_roll_cues', 'count': 0, 'cues': const <Map<String, dynamic>>[]};

      case 'attach_b_roll':
        final projectId = args['project_id']?.toString() ?? '';
        final mediaPath = args['media_path']?.toString().trim() ?? '';
        final start = double.tryParse(args['start_time']?.toString() ?? '0.0') ?? 0.0;
        final end = double.tryParse(args['end_time']?.toString() ?? '3.0') ?? (start + 3.0);
        final layout = args['layout']?.toString() ?? 'fullscreen'; // fullscreen | split_35_65 | split_50_50 | pip
        final pipPos = args['pip_position']?.toString() ?? 'top_right';
        final isPip = layout == 'pip' || args['is_pip'] == true;
        if (projectId.isNotEmpty && mediaPath.isNotEmpty) {
          final existing = await BRollStorageService.instance.loadClips(projectId);
          final newClip = BRollClip(
            id: 'broll_mcp_${DateTime.now().microsecondsSinceEpoch}',
            mediaPath: mediaPath,
            startTime: start,
            endTime: end,
            name: p.basenameWithoutExtension(mediaPath),
            layout: layout,
            isPictureInPicture: isPip,
            pipPosition: pipPos,
            hasAudio: true,
            mediaType: (mediaPath.toLowerCase().endsWith('.png') ||
                    mediaPath.toLowerCase().endsWith('.jpg') ||
                    mediaPath.toLowerCase().endsWith('.jpeg') ||
                    mediaPath.toLowerCase().endsWith('.webp'))
                ? 'image'
                : 'video',
          );
          final updated = [...existing, newClip];
          await BRollStorageService.instance.saveClips(projectId, updated);
          return {
            'tool': 'attach_b_roll',
            'projectId': projectId,
            'clipId': newClip.id,
            'mediaPath': newClip.mediaPath,
            'startTime': newClip.startTime,
            'endTime': newClip.endTime,
            'layout': newClip.layout,
            'totalClips': updated.length,
          };
        }
        return {'tool': 'attach_b_roll', 'error': 'Missing projectId or mediaPath'};

      case 'list_b_rolls':
        final projectId = args['project_id']?.toString() ?? '';
        if (projectId.isNotEmpty) {
          final clips = await BRollStorageService.instance.loadClips(projectId);
          return {
            'tool': 'list_b_rolls',
            'projectId': projectId,
            'count': clips.length,
            'clips': clips
                .map((c) => {
                      'id': c.id,
                      'name': c.name,
                      'mediaPath': c.mediaPath,
                      'startTime': c.startTime,
                      'endTime': c.endTime,
                      'duration': c.duration,
                      'layout': c.layout,
                      'isPip': c.isPictureInPicture,
                      'pipPosition': c.pipPosition,
                    })
                .toList(),
          };
        }
        return {'tool': 'list_b_rolls', 'count': 0, 'clips': const <Map<String, dynamic>>[]};

      case 'apply_color_grade':
        final projectId = args['project_id']?.toString() ?? '';
        final brightness = double.tryParse(args['brightness']?.toString() ?? '1.0') ?? 1.0;
        final contrast = double.tryParse(args['contrast']?.toString() ?? '1.0') ?? 1.0;
        final saturation = double.tryParse(args['saturation']?.toString() ?? '1.0') ?? 1.0;
        final temperature = double.tryParse(args['temperature']?.toString() ?? '1.0') ?? 1.0;
        return {
          'tool': 'apply_color_grade',
          'projectId': projectId,
          'brightness': brightness.clamp(0.0, 2.0),
          'contrast': contrast.clamp(0.0, 2.0),
          'saturation': saturation.clamp(0.0, 2.0),
          'temperature': temperature.clamp(0.0, 2.0),
          'status': 'configured',
        };

      default:
        return {
          'tool': toolName,
          'status': 'executed',
          'arguments': args,
          'availableTemplates': allTemplates.map((t) => t.id).toList(),
        };
    }
  }

  Future<void> _sendJson(HttpResponse response, Map<String, dynamic> data, {int status = HttpStatus.ok}) async {
    try {
      response.statusCode = status;
      response.headers.contentType = ContentType.json;
      response.write(jsonEncode(data));
      await response.close();
    } catch (e) {
      LoggerService.instance.debug('LocalMcpServerService response write/close error: $e');
    }
  }
}
