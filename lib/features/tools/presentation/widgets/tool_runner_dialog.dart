import '../../../../core/logger/logger_service.dart';
// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'package:file_picker/file_picker.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:http/http.dart' as http;
import 'package:path/path.dart' as p;

import '../../../../app/theme.dart';
import '../../../../core/audio/audio_service.dart';
import 'package:flutter/foundation.dart' show kIsWeb;
import '../../../../core/ffmpeg/ffmpeg_locator.dart';
import '../../../../core/ffmpeg/ffmpeg_service.dart';
import '../../../../core/whisper/whisper_service.dart';
import '../../../../core/settings/settings_service.dart';
import '../../../../core/utils/app_dirs.dart';
import '../../../../core/utils/premium_blur_dialog.dart';
import '../../../dashboard/presentation/views/dashboard/import_sheet.dart';
import '../../domain/content_tools_catalog.dart';

/// Interactive modal for running any of the 16 content tools.
class ToolRunnerDialog extends ConsumerStatefulWidget {
  final ContentToolItem tool;

  const ToolRunnerDialog({
    super.key,
    required this.tool,
  });

  static Future<void> show(BuildContext context, ContentToolItem tool) async {
    await showDialog<void>(
      context: context,
      barrierColor: Colors.black.withValues(alpha: 0.55),
      builder: (ctx) => ToolRunnerDialog(tool: tool),
    );
  }

  @override
  ConsumerState<ToolRunnerDialog> createState() => _ToolRunnerDialogState();
}

class _ToolRunnerDialogState extends ConsumerState<ToolRunnerDialog> {
  late final TextEditingController _inputController;
  bool _isLoading = false;
  List<String> _results = [];
  String? _errorMessage;
  String? _mediaFilePath;
  String? _usedAiProvider;

  @override
  void initState() {
    super.initState();
    _inputController = TextEditingController();
  }

  @override
  void dispose() {
    _inputController.dispose();
    super.dispose();
  }

  Future<void> _executeTool() async {
    final query = _inputController.text.trim();
    if (query.isEmpty) {
      setState(() => _errorMessage = 'Please provide an input or select a file to continue.');
      return;
    }

    setState(() {
      _isLoading = true;
      _errorMessage = null;
      _results = [];
      _mediaFilePath = null;
      _usedAiProvider = null;
    });
    unawaited(AudioService.instance.playSfx('click', 0.4));

    try {
      if (widget.tool.isDownloader) {
        final localFile = !kIsWeb ? File(query) : null;
        if (localFile != null && await localFile.exists()) {
          _mediaFilePath = localFile.path;
          _results = [
            'Local media file resolved: ${p.basename(query)}',
            'Path: ${localFile.path}',
            'File size: ${(await localFile.length() / (1024 * 1024)).toStringAsFixed(1)} MB',
            'Ready to import into CapStudio for word-level captions and B-rolls.',
          ];
        } else if (!kIsWeb && (query.startsWith('http://') || query.startsWith('https://'))) {
          final dlDir = Directory(p.join(AppDirs.isInitialized ? AppDirs.support : Directory.systemTemp.path, 'downloads'));
          if (!dlDir.existsSync()) dlDir.createSync(recursive: true);
          final outMp4 = p.join(dlDir.path, 'media_${DateTime.now().millisecondsSinceEpoch}.mp4');
          bool downloaded = false;
          try {
            final res = await Process.run('yt-dlp', ['-f', 'mp4', '-o', outMp4, query]).timeout(const Duration(seconds: 60));
            if (res.exitCode == 0 && File(outMp4).existsSync()) {
              downloaded = true;
            }
          } catch (e) {
            LoggerService.instance.debug('yt-dlp not found, trying direct HTTP stream: $e');
          }
          if (!downloaded && (query.toLowerCase().contains('.mp4') || query.toLowerCase().contains('.webm') || query.toLowerCase().contains('.mov'))) {
            final client = http.Client();
            try {
              final resp = await client.get(Uri.parse(query)).timeout(const Duration(seconds: 30));
              if (resp.statusCode == 200 && resp.bodyBytes.isNotEmpty) {
                await File(outMp4).writeAsBytes(resp.bodyBytes);
                downloaded = true;
              }
            } catch (e) {
              LoggerService.instance.debug('Direct HTTP media download fallback: $e');
            } finally {
              client.close();
            }
          }
          if (downloaded) {
            _mediaFilePath = outMp4;
            _results = [
              'Downloaded media successfully: ${p.basename(outMp4)}',
              'Saved to: $outMp4',
              'Size: ${(File(outMp4).lengthSync() / (1024 * 1024)).toStringAsFixed(2)} MB',
              'Click "Open in CapStudio Editor" below to transcribe and style!',
            ];
          } else {
            _errorMessage = 'Could not download media from this URL. Ensure yt-dlp is installed on PATH or provide a direct .mp4/.webm/.mov URL or local file.';
          }
        } else {
          _errorMessage = kIsWeb
              ? 'Browser security prevents direct remote stream downloads on Web. Pick a local video file instead.'
              : 'Enter a valid http(s) URL or pick a local media file.';
        }
      } else if (widget.tool.isConverter) {
        final localFile = !kIsWeb ? File(query) : null;
        final baseDir = AppDirs.isInitialized ? AppDirs.support : Directory.systemTemp.path;
        if (localFile != null && await localFile.exists()) {
          final ts = DateTime.now().millisecondsSinceEpoch;
          final outMp3 = p.join(baseDir, 'converted_$ts.mp3');
          final outWav = p.join(baseDir, 'converted_$ts.wav');
          String? finalOutput;
          String formatDesc = '';
          try {
            if (!kIsWeb && (Platform.isAndroid || Platform.isIOS)) {
              await FfmpegService.instance.extractAudioForWhisper(localFile.path, outWav);
              if (await File(outWav).exists()) {
                finalOutput = outWav;
                formatDesc = 'WAV 16kHz Mono PCM';
              }
            } else {
              final ffmpegExe = FfmpegLocator.instance.resolve(
                configured: SettingsService.instance.isInitialized
                    ? SettingsService.instance.ffmpegCliPath
                    : null,
              );
              final mp3Res = await Process.run(ffmpegExe, [
                '-y',
                '-i',
                localFile.path,
                '-vn',
                '-ac',
                '2',
                '-ar',
                '44100',
                '-c:a',
                'libmp3lame',
                '-b:a',
                '192k',
                outMp3,
              ]).timeout(const Duration(seconds: 60));
              if (mp3Res.exitCode == 0 && await File(outMp3).exists()) {
                finalOutput = outMp3;
                formatDesc = 'MP3 192kbps Stereo (44.1kHz)';
              } else {
                LoggerService.instance.debug('libmp3lame conversion failed (${mp3Res.exitCode}), trying WAV fallback');
                final wavRes = await Process.run(ffmpegExe, [
                  '-y',
                  '-i',
                  localFile.path,
                  '-vn',
                  '-ac',
                  '2',
                  '-ar',
                  '48000',
                  '-acodec',
                  'pcm_s16le',
                  outWav,
                ]).timeout(const Duration(seconds: 60));
                if (wavRes.exitCode == 0 && await File(outWav).exists()) {
                  finalOutput = outWav;
                  formatDesc = 'WAV 48kHz Stereo PCM';
                }
              }
            }
          } catch (e) {
            LoggerService.instance.debug('Audio conversion error: $e');
          }
          if (finalOutput != null) {
            final sizeMb = (File(finalOutput).lengthSync() / (1024 * 1024)).toStringAsFixed(2);
            _mediaFilePath = finalOutput;
            _results = [
              'Converted audio successfully: ${p.basename(finalOutput)}',
              'Saved to: $finalOutput',
              'Format: $formatDesc ($sizeMb MB)',
            ];
          } else {
            _errorMessage = 'Audio conversion failed. Ensure FFmpeg is configured in Settings and the input file has an audio track.';
          }
        } else if (!kIsWeb && (query.startsWith('http://') || query.startsWith('https://'))) {
          final dlDir = Directory(p.join(baseDir, 'downloads'));
          if (!dlDir.existsSync()) dlDir.createSync(recursive: true);
          final outMp3 = p.join(dlDir.path, 'audio_${DateTime.now().millisecondsSinceEpoch}.mp3');
          bool converted = false;
          try {
            final res = await Process.run('yt-dlp', [
              '-x',
              '--audio-format',
              'mp3',
              '--audio-quality',
              '192K',
              '-o',
              outMp3,
              query,
            ]).timeout(const Duration(seconds: 60));
            converted = res.exitCode == 0 && await File(outMp3).exists();
          } catch (e) {
            LoggerService.instance.debug('yt-dlp MP3 extraction error: $e');
          }
          if (converted) {
            final sizeMb = (File(outMp3).lengthSync() / (1024 * 1024)).toStringAsFixed(2);
            _mediaFilePath = outMp3;
            _results = [
              'Extracted MP3 audio: ${p.basename(outMp3)}',
              'Saved to: $outMp3',
              'Size: $sizeMb MB',
            ];
          } else {
            _errorMessage = 'Could not extract MP3 from URL (requires yt-dlp & FFmpeg on PATH). Try selecting a local video file.';
          }
        } else {
          _errorMessage = kIsWeb
              ? 'Local audio transcoding is available on desktop & mobile apps.'
              : 'Pick a local video/audio file or enter a valid http(s) URL.';
        }
      } else if (widget.tool.isTranscriber) {
        final localFile = !kIsWeb ? File(query) : null;
        if (localFile != null && await localFile.exists()) {
          _mediaFilePath = localFile.path;
          String? extractedTempWav;
          try {
            final baseDir = AppDirs.isInitialized ? AppDirs.support : Directory.systemTemp.path;
            final isAlreadyWav = localFile.path.toLowerCase().endsWith('.wav');
            final wavPath = isAlreadyWav
                ? localFile.path
                : await WhisperService.instance.extractAudio(localFile.path, baseDir);
            if (!isAlreadyWav) extractedTempWav = wavPath;
            final txResult = await WhisperService.instance
                .transcribe(wavPath: wavPath)
                .timeout(const Duration(minutes: 3));
            final transcript = txResult.words
                .map((w) => w.text?.trim() ?? '')
                .where((t) => t.isNotEmpty)
                .join(' ');
            if (transcript.isEmpty) {
              _errorMessage = 'Whisper finished but detected no spoken words in this file.';
            } else {
              _results = [
                'Source: ${p.basename(localFile.path)} (${txResult.words.length} words, lang: ${txResult.language})',
                transcript,
              ];
            }
          } catch (e) {
            _errorMessage = 'Whisper transcription failed: $e';
          } finally {
            if (extractedTempWav != null) {
              try {
                final f = File(extractedTempWav);
                if (f.existsSync()) await f.delete();
              } catch (e) {
                LoggerService.instance.debug('ToolRunnerDialog temp WAV delete skipped: $e');
              }
            }
          }
        } else {
          _errorMessage = 'Select or paste the path to an existing local video or audio file to transcribe offline.';
        }
      } else {
        // AI Generators (Names, Titles, Captions, Hashtags, Descriptions)
        _results = await _generateContent(query, widget.tool.id);
      }
      if (_errorMessage == null && _results.isNotEmpty) {
        unawaited(AudioService.instance.playSfx('ding', 0.5));
      }
    } catch (e) {
      _errorMessage = 'Execution failed: $e';
    } finally {
      if (mounted) {
        setState(() => _isLoading = false);
      }
    }
  }

  Future<List<String>> _requestOpenAiCompatible({
    required String endpoint,
    required String apiKey,
    required String model,
    required String prompt,
  }) async {
    final client = http.Client();
    try {
      final sysPrompt = 'You are a professional social media content strategist for YouTube, TikTok, and Instagram. '
          'Tool: ${widget.tool.title}. Description: ${widget.tool.description}. '
          'Generate 6-8 creative, viral, top-performing creator results for the user prompt. '
          'Format response strictly as valid JSON array of strings: ["Result 1", "Result 2", ...]';
      final resp = await client.post(
        Uri.parse(endpoint),
        headers: {
          'Content-Type': 'application/json',
          'Authorization': 'Bearer $apiKey',
        },
        body: jsonEncode({
          'model': model,
          'messages': [
            {'role': 'system', 'content': sysPrompt},
            {'role': 'user', 'content': prompt},
          ],
          'temperature': 0.7,
        }),
      ).timeout(const Duration(seconds: 15));

      if (resp.statusCode == 200) {
        final rawData = jsonDecode(utf8.decode(resp.bodyBytes));
        final data = rawData is Map ? Map<String, dynamic>.from(rawData) : <String, dynamic>{};
        final choices = data['choices'];
        final firstChoice = (choices is List && choices.isNotEmpty && choices.first is Map)
            ? Map<String, dynamic>.from(choices.first as Map)
            : <String, dynamic>{};
        final msg = firstChoice['message'];
        String content = (msg is Map ? msg['content'] : null)?.toString().trim() ?? '';
        if (content.contains('```json')) {
          final s = content.indexOf('```json') + 7;
          final e = content.lastIndexOf('```');
          if (e > s) content = content.substring(s, e).trim();
        } else if (content.contains('```')) {
          final s = content.indexOf('```') + 3;
          final e = content.lastIndexOf('```');
          if (e > s) content = content.substring(s, e).trim();
        }
        final list = jsonDecode(content);
        if (list is List && list.isNotEmpty) {
          return list.map((item) => item.toString()).toList();
        }
      }
    } catch (e) {
      LoggerService.instance.debug('ToolRunnerDialog OpenAI-compatible request failed ($endpoint): $e');
    } finally {
      client.close();
    }
    return const [];
  }

  Future<List<String>> _requestAnthropic(String apiKey, String prompt) async {
    final client = http.Client();
    try {
      final sysPrompt = 'You are a professional social media content strategist for YouTube, TikTok, and Instagram. '
          'Tool: ${widget.tool.title}. Description: ${widget.tool.description}. '
          'Generate 6-8 creative, viral, top-performing creator results for the user prompt. '
          'Format response strictly as valid JSON array of strings: ["Result 1", "Result 2", ...]';
      final resp = await client.post(
        Uri.parse('https://api.anthropic.com/v1/messages'),
        headers: {
          'Content-Type': 'application/json',
          'x-api-key': apiKey,
          'anthropic-version': '2023-06-01',
        },
        body: jsonEncode({
          'model': 'claude-3-5-haiku-latest',
          'max_tokens': 1024,
          'system': sysPrompt,
          'messages': [
            {'role': 'user', 'content': prompt},
          ],
        }),
      ).timeout(const Duration(seconds: 15));
      if (resp.statusCode == 200) {
        final rawData = jsonDecode(utf8.decode(resp.bodyBytes));
        final contentList = (rawData is Map) ? rawData['content'] : null;
        if (contentList is List && contentList.isNotEmpty && contentList.first is Map) {
          String text = (contentList.first as Map)['text']?.toString().trim() ?? '';
          if (text.contains('```json')) {
            final s = text.indexOf('```json') + 7;
            final e = text.lastIndexOf('```');
            if (e > s) text = text.substring(s, e).trim();
          } else if (text.contains('```')) {
            final s = text.indexOf('```') + 3;
            final e = text.lastIndexOf('```');
            if (e > s) text = text.substring(s, e).trim();
          }
          final list = jsonDecode(text);
          if (list is List && list.isNotEmpty) {
            return list.map((item) => item.toString()).toList();
          }
        }
      }
    } catch (e) {
      LoggerService.instance.debug('Anthropic tool runner fallback: $e');
    } finally {
      client.close();
    }
    return const [];
  }

  Future<List<String>> _generateContent(String prompt, String toolId) async {
    final settings = SettingsService.instance;
    final groqKey = settings.isInitialized ? settings.groqApiKey.trim() : '';
    final openAiKey = settings.isInitialized ? settings.openAiApiKey.trim() : '';
    final openRouterKey = settings.isInitialized ? settings.openRouterApiKey.trim() : '';
    final anthropicKey = settings.isInitialized ? settings.anthropicApiKey.trim() : '';

    if (groqKey.isNotEmpty) {
      final res = await _requestOpenAiCompatible(
        endpoint: 'https://api.groq.com/openai/v1/chat/completions',
        apiKey: groqKey,
        model: 'llama-3.3-70b-versatile',
        prompt: prompt,
      );
      if (res.isNotEmpty) {
        _usedAiProvider = 'Groq AI';
        return res;
      }
    }
    if (openAiKey.isNotEmpty) {
      final res = await _requestOpenAiCompatible(
        endpoint: 'https://api.openai.com/v1/chat/completions',
        apiKey: openAiKey,
        model: 'gpt-4o-mini',
        prompt: prompt,
      );
      if (res.isNotEmpty) {
        _usedAiProvider = 'OpenAI';
        return res;
      }
    }
    if (openRouterKey.isNotEmpty) {
      final res = await _requestOpenAiCompatible(
        endpoint: 'https://openrouter.ai/api/v1/chat/completions',
        apiKey: openRouterKey,
        model: 'meta-llama/llama-3.3-70b-instruct',
        prompt: prompt,
      );
      if (res.isNotEmpty) {
        _usedAiProvider = 'OpenRouter';
        return res;
      }
    }
    if (anthropicKey.isNotEmpty) {
      final res = await _requestAnthropic(anthropicKey, prompt);
      if (res.isNotEmpty) {
        _usedAiProvider = 'Anthropic';
        return res;
      }
    }

    _usedAiProvider = 'Local Templates';
    return _buildOfflineFallbackResults(prompt, toolId);
  }

  List<String> _buildOfflineFallbackResults(String prompt, String toolId) {
    final clean = prompt.replaceAll(RegExp(r'[^a-zA-Z0-9 ]'), '').trim();
    final words = clean.split(' ').where((w) => w.isNotEmpty).toList();
    final kw = words.isNotEmpty ? words.first : 'Viral';
    final kw2 = words.length > 1 ? words[1] : 'Studio';

    return switch (toolId) {
      'yt_name_generator' => [
        'The $kw Show',
        '$kw Lab',
        'Daily $kw',
        'Beyond $kw',
        '$kw HQ',
        'NextGen $kw',
        'Pure $kw',
        'The $kw & $kw2 Hub',
      ],
      'yt_hashtag_generator' => [
        '#$kw',
        '#${kw}Tips',
        '#${kw}Tutorial',
        '#Viral$kw',
        '#YouTubeGrowth',
        '#ContentCreator',
        '#TrendingNow',
        '#${kw}Community',
      ],
      'yt_title_generator' => [
        'How I Mastered $clean in 24 Hours (Full Breakdown)',
        'The Truth About $clean Nobody Talks About',
        'Stop Doing $clean Like This! (Do This Instead)',
        'I Tested $clean for 30 Days — Here is What Happened',
        '5 Secrets to $clean Every Creator Needs to Know',
      ],
      'yt_desc_generator' => [
        'In this video, we break down everything you need to know about $clean.\n\n📌 Timestamps:\n0:00 - Introduction\n1:15 - Core Fundamentals\n4:30 - Advanced Strategies\n8:45 - Key Takeaways\n\n💬 Drop your questions below and make sure to subscribe!',
      ],
      'ig_hashtag_generator' => [
        '#$kw #InstagramReels #ContentCreation #ExplorePage #ViralReels #CreatorEconomy #Daily$kw #ReelsInstagram',
      ],
      'ig_username_generator' => [
        '@${kw.toLowerCase()}.studio',
        '@the.${kw.toLowerCase()}',
        '@${kw.toLowerCase()}daily',
        '@its${kw.toLowerCase()}',
        '@${kw.toLowerCase()}vibes',
      ],
      'ig_caption_generator' => [
        'Everything changed the moment we started focusing on $clean. ✨\n\nSwipe to see the breakdown → which tip resonates with you the most? Save this post for later! 📌',
        'Here is the unfiltered reality of $clean that most people hide. 👇\n\nDrop a 🔥 in the comments if you agree!',
      ],
      'ig_funny_caption_generator' => [
        'My brain at 3 AM thinking about $clean: 🧠💭🤡',
        'Nobody:\nLiterally nobody:\nMe attempting $clean: Send help. 😭',
        'I told myself I was only going to do 5 minutes of $clean... 3 hours later. 🤷‍♂️',
      ],
      'tt_hashtag_generator' => [
        '#fyp #foryou #viral #tiktokviral #$kw #trending #${kw}tok',
      ],
      'tt_caption_generator' => [
        'Wait for the end... you won\'t believe this 🤯 #$kw',
        'Did you know this about $clean?! 👀 Drop your thoughts!',
        'Proof that $clean is a game changer 📈✨',
      ],
      'tt_name_generator' => [
        '@${kw.toLowerCase()}tok',
        '@official${kw.toLowerCase()}',
        '@${kw.toLowerCase()}zone',
        '@hyper${kw.toLowerCase()}',
      ],
      _ => [
        'Result 1 for $prompt',
        'Result 2 for $prompt',
        'Result 3 for $prompt',
      ],
    };
  }

  void _copyToClipboard(String text) {
    Clipboard.setData(ClipboardData(text: text));
    AudioService.instance.playSfx('pop', 0.4);
    ScaffoldMessenger.of(context).showSnackBar(
      const SnackBar(
        content: Text('Copied to clipboard!'),
        behavior: SnackBarBehavior.floating,
        duration: Duration(seconds: 2),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final tool = widget.tool;

    return PremiumBlurDialog(
      maxWidth: 540,
      glowColor: tool.accentColor,
      glowOpacity: 0.15,
      useScrollView: true,
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          // Header Row
          Row(
            children: [
              Container(
                width: 36,
                height: 36,
                decoration: BoxDecoration(
                  color: tool.accentColor.withValues(alpha: 0.15),
                  borderRadius: BorderRadius.circular(8),
                ),
                child: Center(
                  child: Icon(tool.icon, size: 20, color: tool.accentColor),
                ),
              ),
              const SizedBox(width: 12),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      tool.title,
                      style: TextStyle(
                        fontSize: 16,
                        fontWeight: FontWeight.bold,
                        color: AppTheme.primaryText,
                      ),
                    ),
                    const SizedBox(height: 2),
                    Text(
                      tool.description,
                      style: TextStyle(fontSize: 11.5, color: AppTheme.secondaryText),
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                    ),
                  ],
                ),
              ),
              IconButton(
                icon: Icon(Icons.close, size: 18, color: AppTheme.mutedText),
                onPressed: () => Navigator.pop(context),
              ),
            ],
          ),
          const SizedBox(height: 16),

          // Features Pills
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: tool.bulletPoints.map((bp) {
              return Container(
                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                decoration: BoxDecoration(
                  color: tool.accentColor.withValues(alpha: 0.08),
                  borderRadius: BorderRadius.circular(6),
                  border: Border.all(color: tool.accentColor.withValues(alpha: 0.2)),
                ),
                child: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Icon(Icons.check_circle_outline, size: 12, color: tool.accentColor),
                    const SizedBox(width: 4),
                    Text(
                      bp,
                      style: TextStyle(fontSize: 10.5, fontWeight: FontWeight.w600, color: AppTheme.primaryText),
                    ),
                  ],
                ),
              );
            }).toList(),
          ),
          const SizedBox(height: 16),

          // Input field
          Text(
            tool.inputLabel,
            style: TextStyle(fontSize: 12, fontWeight: FontWeight.w600, color: AppTheme.secondaryText),
          ),
          const SizedBox(height: 6),
          Row(
            children: [
              Expanded(
                child: TextField(
                  controller: _inputController,
                  style: TextStyle(fontSize: 13, color: AppTheme.primaryText),
                  decoration: InputDecoration(
                    hintText: tool.inputPlaceholder,
                    hintStyle: TextStyle(fontSize: 12, color: AppTheme.mutedText),
                    contentPadding: const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
                    border: AppTheme.defaultBorder(),
                    focusedBorder: AppTheme.focusedBorder(),
                    filled: true,
                    fillColor: AppTheme.cardBg,
                    isDense: true,
                  ),
                  onSubmitted: (_) => _executeTool(),
                ),
              ),
              if (tool.isTranscriber || tool.isConverter || tool.isDownloader) ...[
                const SizedBox(width: 8),
                IconButton(
                  icon: Icon(Icons.folder_open_rounded, size: 20, color: tool.accentColor),
                  tooltip: 'Pick local file',
                  onPressed: () async {
                    final res = await FilePicker.pickFiles(type: FileType.any);
                    final f = res?.files.firstOrNull;
                    final pickedPath = f == null ? null : (kIsWeb ? f.name : f.path);
                    if (pickedPath != null) {
                      _inputController.text = pickedPath;
                    }
                  },
                ),
              ],
            ],
          ),
          if (_errorMessage != null) ...[
            const SizedBox(height: 8),
            Text(
              _errorMessage!,
              style: TextStyle(fontSize: 11, color: AppTheme.accentRed),
            ),
          ],
          const SizedBox(height: 14),

          // Run Action Button
          ElevatedButton(
            onPressed: _isLoading ? null : _executeTool,
            style: ElevatedButton.styleFrom(
              backgroundColor: tool.accentColor,
              foregroundColor: AppTheme.onAccentText,
              padding: const EdgeInsets.symmetric(vertical: 12),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
            ),
            child: _isLoading
                ? const SizedBox(width: 18, height: 18, child: CircularProgressIndicator(strokeWidth: 2, color: Colors.white))
                : Text(
                    tool.actionButtonLabel,
                    style: const TextStyle(fontWeight: FontWeight.bold, fontSize: 13),
                  ),
          ),

          // Results Output Section
          if (_results.isNotEmpty) ...[
            const SizedBox(height: 16),
            Row(
              children: [
                Text(
                  (_usedAiProvider != null && _usedAiProvider != 'Local Templates')
                      ? 'GENERATED OUTPUT (${_usedAiProvider!.toUpperCase()})'
                      : (_usedAiProvider == 'Local Templates'
                          ? 'LOCAL TEMPLATE SUGGESTIONS'
                          : 'OUTPUT'),
                  style: TextStyle(fontSize: 11, fontWeight: FontWeight.w900, letterSpacing: 0.8, color: AppTheme.secondaryText),
                ),
                const Spacer(),
                TextButton.icon(
                  onPressed: () => _copyToClipboard(_results.join('\n')),
                  icon: Icon(Icons.copy_rounded, size: 13, color: tool.accentColor),
                  label: Text('Copy All', style: TextStyle(fontSize: 11, color: tool.accentColor)),
                ),
              ],
            ),
            const SizedBox(height: 6),
            Container(
              constraints: const BoxConstraints(maxHeight: 220),
              decoration: BoxDecoration(
                color: AppTheme.background,
                borderRadius: BorderRadius.circular(8),
                border: Border.all(color: AppTheme.borderGlass),
              ),
              child: ListView.separated(
                shrinkWrap: true,
                padding: const EdgeInsets.all(8),
                itemCount: _results.length,
                separatorBuilder: (_, __) => Divider(height: 8, color: AppTheme.dividerColor),
                itemBuilder: (ctx, idx) {
                  final text = _results[idx];
                  return Row(
                    children: [
                      Expanded(
                        child: Text(
                          text,
                          style: TextStyle(fontSize: 12, height: 1.4, color: AppTheme.primaryText),
                        ),
                      ),
                      IconButton(
                        icon: Icon(Icons.copy, size: 13, color: AppTheme.mutedText),
                        tooltip: 'Copy',
                        onPressed: () => _copyToClipboard(text),
                      ),
                    ],
                  );
                },
              ),
            ),

            if (_mediaFilePath != null) ...[
              const SizedBox(height: 12),
              ElevatedButton.icon(
                onPressed: () {
                  final path = _mediaFilePath!;
                  Navigator.pop(context);
                  showDialog<void>(
                    context: context,
                    barrierDismissible: false,
                    builder: (context) => ImportVideoDialog(filePath: path, isDemo: false),
                  );
                },
                icon: const Icon(Icons.movie_creation_outlined, size: 16),
                label: const Text('Open in CapStudio Editor'),
                style: ElevatedButton.styleFrom(
                  backgroundColor: AppTheme.accentOrange,
                  foregroundColor: Colors.white,
                  padding: const EdgeInsets.symmetric(vertical: 12),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                ),
              ),
            ],
          ],
        ],
      ),
    );
  }
}
