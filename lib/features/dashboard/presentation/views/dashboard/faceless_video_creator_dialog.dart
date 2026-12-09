// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'dart:math' as math;
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:http/http.dart' as http;
import 'package:path/path.dart' as p;
import '../../../../../app/theme.dart';
import '../../../../../core/audio/tts_service.dart';
import '../../../../../core/video/background_music_models.dart';
import '../../../../../core/video/background_music_service.dart';
import '../../../../../core/database/schemas/word.dart';
import '../../../../../core/logger/logger_service.dart';
import '../../../../../core/settings/settings_service.dart';
import '../../../../../core/utils/app_dirs.dart';
import '../../../../../core/utils/premium_blur_dialog.dart';
import '../../../../../core/video/stock_media_service.dart';
import '../../../../editor/domain/style_templates.dart';
import '../../../../editor/domain/auto_enhancement_service.dart';
import '../../controllers/dashboard_controller.dart';

/// Interactive modal for generating complete faceless short-form videos.
/// Matches 1:1 viral AI studio workflows:
/// - Topic prompt + quick viral topic suggestions
/// - Tone and duration selection (30s / 60s)
/// - Voiceover speech synthesis + word-level timestamps
/// - Curated 9:16 stock B-roll video stitching
/// - Dynamic animated karaoke captions
class FacelessVideoCreatorDialog extends ConsumerStatefulWidget {
  const FacelessVideoCreatorDialog({super.key});

  static Future<void> show(BuildContext context) async {
    await showDialog<void>(
      context: context,
      barrierColor: Colors.black.withValues(alpha: 0.5),
      builder: (ctx) => const FacelessVideoCreatorDialog(),
    );
  }

  @override
  ConsumerState<FacelessVideoCreatorDialog> createState() => _FacelessVideoCreatorDialogState();
}

class _FacelessVideoCreatorDialogState extends ConsumerState<FacelessVideoCreatorDialog> {
  late final TextEditingController _topicCtrl;
  String _tone = 'Viral Hook';
  int _durationSeconds = 30;
  final String _stylePresetId = 'cap_popular_1';
  bool _isGenerating = false;
  String _progressText = '';
  double _progressVal = 0.0;

  static const List<String> _suggestions = [
    '5 Psychology Facts About Attraction',
    'Daily Stoic Rules For Inner Peace',
    'How Black Holes Actually Work',
    'The Secret Habit That Changes Everything',
  ];

  @override
  void initState() {
    super.initState();
    _topicCtrl = TextEditingController(text: _suggestions.first);
  }

  @override
  void dispose() {
    _topicCtrl.dispose();
    super.dispose();
  }

  Future<void> _generateFacelessVideo() async {
    final topic = _topicCtrl.text.trim().isEmpty ? '5 Mind-Blowing Facts' : _topicCtrl.text.trim();
    setState(() {
      _isGenerating = true;
      _progressVal = 0.15;
      _progressText = 'Drafting viral hook & script outline...';
    });

    try {
      // 1. Draft script via configured BYOK AI provider (or offline script builder)
      final targetSeconds = _durationSeconds.toDouble();
      final aiScript = await _generateAiScript(topic, _tone, _durationSeconds);
      if (!mounted) return;
      setState(() {
        _progressVal = 0.40;
        _progressText = 'Synthesizing voiceover narration & timestamps...';
      });

      final words = _buildScriptWords(topic, targetSeconds, customScript: aiScript);
      AutoEnhancementService.instance.autoApplyEmojis(words, minWordSpacing: 3);
      AutoEnhancementService.instance.autoApplySfx(words, minTimeGapSec: 2.5);
      final fullScriptText = words.map((w) => w.text ?? '').join(' ');

      String videoPath = 'assets/demo/portrait/demo.mp4';
      String? synthesizedAudioPath;
      if (!kIsWeb && AppDirs.isInitialized) {
        final outputDir = Directory(p.join(AppDirs.support, 'faceless_videos'));
        if (!outputDir.existsSync()) {
          outputDir.createSync(recursive: true);
        }

        final audioPath = p.join(outputDir.path, 'voice_${DateTime.now().millisecondsSinceEpoch}.wav');
        synthesizedAudioPath = audioPath;
        await TtsService.instance.synthesizeToWav(
          text: fullScriptText,
          outputWavPath: audioPath,
          voiceOrStyle: _tone == 'Dramatic Story' ? 'am_michael' : 'am_adam',
          targetDurationSeconds: targetSeconds,
        );

        if (!mounted) return;
        setState(() {
          _progressVal = 0.65;
          _progressText = 'Curating 9:16 portrait stock B-rolls for "$topic"...';
        });

        // 2. Fetch stock video or fallback to bundled demo MP4
        final stockItems = await StockMediaService.instance.searchMedia(query: topic);
        final demoPortrait = p.join(AppDirs.assets, 'demo', 'portrait', 'demo.mp4');
        videoPath = demoPortrait;
        if (stockItems.isNotEmpty) {
          final downloaded = await StockMediaService.instance.downloadAndCacheStockMedia(stockItems.first);
          if (downloaded.isNotEmpty && File(downloaded).existsSync()) {
            videoPath = downloaded;
          }
        }
        if (!File(videoPath).existsSync()) {
          final altDemo = p.join('assets', 'demo', 'portrait', 'demo.mp4');
          if (File(altDemo).existsSync()) {
            videoPath = altDemo;
          }
        }

        if (!mounted) return;
        setState(() {
          _progressVal = 0.85;
          _progressText = 'Assembling timeline & animated captions...';
        });

        // 3. Mux synthesized voiceover audio with stock/demo video
        final muxedMp4Path = p.join(outputDir.path, 'faceless_${DateTime.now().millisecondsSinceEpoch}.mp4');
        videoPath = await TtsService.instance.muxVoiceoverWithVideo(
          sourceVideoPath: videoPath,
          audioWavPath: audioPath,
          outputMp4Path: muxedMp4Path,
          durationSeconds: targetSeconds,
        );
      } else {
        if (!mounted) return;
        setState(() {
          _progressVal = 0.85;
          _progressText = 'Assembling timeline & animated captions...';
        });
      }

      // 4. Resolve style template safely
      StyleTemplate? matchedTemplate;
      for (final t in allTemplates) {
        if (t.id == _stylePresetId) {
          matchedTemplate = t;
          break;
        }
      }
      final template = matchedTemplate ?? allTemplates[0];

      // 5. Create project via DashboardController
      final project = await ref.read(dashboardProvider.notifier).createDirectProject(
        name: topic,
        videoPath: videoPath,
        duration: targetSeconds,
        width: 1080,
        height: 1920,
        words: words,
        fontFamily: template.fontFamily,
        fontWeight: template.fontWeight,
        textTransform: template.textTransform,
        color: template.color,
        fontSize: template.fontSize,
        top: template.top,
        mainColor: template.mainColor,
        secondColor: template.secondColor,
        thirdColor: template.thirdColor,
        animation: template.animation,
        shadow: template.shadow,
        stroke: template.stroke,
      );

      if (project != null && synthesizedAudioPath != null) {
        await BackgroundMusicService.instance.saveConfig(
          project.projectId,
          BackgroundMusicConfig(
            musicPath: synthesizedAudioPath,
            volume: 0.85,
            loop: false,
            enableDucking: false,
          ),
        );
      }
      if (mounted && project != null) {
        Navigator.pop(context);
        context.go('/editor/${project.projectId}');
      }
    } catch (e) {
      LoggerService.instance.log(LogLevel.error, 'FacelessCreator', 'Failed to generate faceless video: $e');
      if (mounted) {
        setState(() {
          _isGenerating = false;
        });
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('Generation error: $e'), backgroundColor: AppTheme.accentRed),
        );
      }
    }
  }

  Future<String?> _generateAiScript(String topic, String tone, int durationSec) async {
    if (!SettingsService.instance.isInitialized) return null;
    final settings = SettingsService.instance;
    final approxWords = (durationSec * 2.4).round();
    final prompt =
        'Write a punchy $durationSec-second (~$approxWords words) short-form video voiceover script '
        'about "$topic" in a "$tone" style. Return only the spoken narration text with short sentences, no labels or stage directions.';

    Future<String?> tryOpenAiCompat(String url, String key, String model) async {
      final client = http.Client();
      try {
        final resp = await client.post(
          Uri.parse(url),
          headers: {
            'Content-Type': 'application/json',
            'Authorization': 'Bearer $key',
          },
          body: jsonEncode({
            'model': model,
            'messages': [
              {'role': 'user', 'content': prompt},
            ],
            'temperature': 0.7,
          }),
        ).timeout(const Duration(seconds: 12));
        if (resp.statusCode == 200) {
          final data = jsonDecode(utf8.decode(resp.bodyBytes));
          if (data is Map && data['choices'] is List && (data['choices'] as List).isNotEmpty) {
            final msg = ((data['choices'] as List).first as Map)['message'];
            final txt = (msg is Map ? msg['content'] : null)?.toString().trim();
            if (txt != null && txt.isNotEmpty) return txt;
          }
        }
      } catch (e) {
        LoggerService.instance.debug('FacelessCreator LLM script skipped ($url): $e');
      } finally {
        client.close();
      }
      return null;
    }

    if (settings.groqApiKey.trim().isNotEmpty) {
      final res = await tryOpenAiCompat(
        'https://api.groq.com/openai/v1/chat/completions',
        settings.groqApiKey.trim(),
        'llama-3.3-70b-versatile',
      );
      if (res != null) return res;
    }
    if (settings.openAiApiKey.trim().isNotEmpty) {
      final res = await tryOpenAiCompat(
        'https://api.openai.com/v1/chat/completions',
        settings.openAiApiKey.trim(),
        'gpt-4o-mini',
      );
      if (res != null) return res;
    }
    if (settings.openRouterApiKey.trim().isNotEmpty) {
      final res = await tryOpenAiCompat(
        'https://openrouter.ai/api/v1/chat/completions',
        settings.openRouterApiKey.trim(),
        'meta-llama/llama-3.3-70b-instruct',
      );
      if (res != null) return res;
    }
    return null;
  }

  List<WordSchema> _buildScriptWords(String topic, double totalSec, {String? customScript}) {
    final String fullText;
    if (customScript != null && customScript.trim().isNotEmpty) {
      fullText = customScript.trim().replaceAll(RegExp(r'\s+'), ' ');
    } else {
      final List<String> scriptPhrases;
      if (_tone == 'Dramatic Story') {
        scriptPhrases = [
          'Nobody believed this was possible until it happened.',
          'Deep inside the story of $topic lies a shocking secret.',
          'At first, every expert warned that it would fail.',
          'Then one breakthrough changed the entire game forever.',
          'When the real truth came out, minds were blown worldwide.',
          'Follow now to uncover the next hidden chapter!',
        ];
      } else if (_tone == 'Educational') {
        scriptPhrases = [
          'Here is how $topic actually works in plain English.',
          'Step one: understand the core principle driving the system.',
          'Step two: watch how energy and momentum compound over time.',
          'Most people make the mistake of ignoring the fundamentals.',
          'Once you master this pro tip, your results skyrocket fast.',
          'Save this video for later and subscribe for daily science!',
        ];
      } else {
        scriptPhrases = [
          'Stop scrolling right now!',
          'Here is the real truth nobody tells you about $topic.',
          'Number one: your brain naturally craves instant certainty and speed.',
          'Number two: laser focus and smart habits beat pure motivation.',
          'Game changer: start today, level up fast, and dominate tomorrow.',
          'Double tap and subscribe for more viral insights!',
        ];
      }
      fullText = scriptPhrases.join(' ');
    }
    final rawTokens = fullText.split(' ').where((w) => w.trim().isNotEmpty).toList();
    if (rawTokens.isEmpty) return [];

    final secPerWord = (totalSec / rawTokens.length).clamp(0.25, 0.65);
    final words = <WordSchema>[];
    double cursor = 0.2;

    for (int i = 0; i < rawTokens.length; i++) {
      final token = rawTokens[i];
      final wStart = cursor;
      final wEnd = (cursor + secPerWord - 0.05).clamp(wStart + 0.1, math.max(wStart + 0.1, totalSec)).toDouble();
      cursor = wEnd + 0.05;

      final w = WordSchema()
        ..wordId = 'w_${DateTime.now().millisecondsSinceEpoch}_$i'
        ..text = token
        ..start = wStart
        ..end = wEnd
        ..type = 'word';

      // Highlight emphasis keywords
      final clean = token.toLowerCase().replaceAll(RegExp(r'[^\w]'), '');
      if (['stop', 'nobody', 'focus', 'dominate', 'first', 'second', 'finally'].contains(clean)) {
        w.className = 'mainColor';
      } else if (['scrolling', 'mind', 'small', 'today'].contains(clean)) {
        w.className = 'secondColor';
      }
      words.add(w);
    }
    return words;
  }

  @override
  Widget build(BuildContext context) {
    return PremiumBlurDialog(
      maxWidth: 540,
      glowColor: AppTheme.accentCyan,
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 3),
                decoration: BoxDecoration(
                  color: AppTheme.accentCyan.withValues(alpha: 0.2),
                  borderRadius: BorderRadius.circular(4),
                ),
                child: Text('BETA', style: TextStyle(fontSize: 10, fontWeight: FontWeight.w900, color: AppTheme.accentCyan)),
              ),
              const SizedBox(width: 8),
              Expanded(
                child: Text(
                  'CREATE FACELESS VIDEO',
                  style: TextStyle(fontSize: 14, fontWeight: FontWeight.w900, letterSpacing: 1.2, color: AppTheme.primaryText),
                ),
              ),
              IconButton(
                icon: const Icon(Icons.close, size: 18),
                color: AppTheme.secondaryText,
                padding: EdgeInsets.zero,
                constraints: const BoxConstraints(minWidth: 28, minHeight: 28),
                onPressed: () => Navigator.pop(context),
              ),
            ],
          ),
          const SizedBox(height: 6),
          Text(
            'Create engaging 9:16 faceless videos from scripts, voiceover & cinematic stock B-rolls.',
            style: TextStyle(fontSize: 12, color: AppTheme.secondaryText),
          ),
          const SizedBox(height: 16),
          if (_isGenerating) ...[
            Container(
              padding: const EdgeInsets.all(20),
              decoration: BoxDecoration(
                color: AppTheme.cardBgElevated,
                borderRadius: BorderRadius.circular(10),
                border: Border.all(color: AppTheme.borderGlass),
              ),
              child: Column(
                children: [
                  LinearProgressIndicator(
                    value: _progressVal,
                    backgroundColor: AppTheme.surfaceDim,
                    valueColor: AlwaysStoppedAnimation(AppTheme.accentCyan),
                    minHeight: 5,
                  ),
                  const SizedBox(height: 14),
                  Text(_progressText, style: TextStyle(fontSize: 12, fontWeight: FontWeight.w600, color: AppTheme.primaryText)),
                ],
              ),
            ),
          ] else ...[
            Text('Topic / Prompt', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.secondaryText)),
            const SizedBox(height: 6),
            TextField(
              controller: _topicCtrl,
              style: TextStyle(fontSize: 13, color: AppTheme.primaryText),
              decoration: InputDecoration(
                hintText: 'e.g. 5 Mind-Blowing Psychological Facts...',
                isDense: true,
                filled: true,
                fillColor: AppTheme.surfaceDim,
                border: OutlineInputBorder(borderRadius: BorderRadius.circular(8), borderSide: BorderSide(color: AppTheme.borderGlass)),
                enabledBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(8), borderSide: BorderSide(color: AppTheme.borderGlass)),
                focusedBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(8), borderSide: BorderSide(color: AppTheme.accentCyan)),
              ),
            ),
            const SizedBox(height: 8),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: _suggestions.map((s) {
                return InkWell(
                  onTap: () => setState(() => _topicCtrl.text = s),
                  borderRadius: BorderRadius.circular(4),
                  child: Container(
                    padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                    decoration: BoxDecoration(
                      color: AppTheme.surfaceDim,
                      borderRadius: BorderRadius.circular(4),
                      border: Border.all(color: AppTheme.borderGlass),
                    ),
                    child: Text(s, style: TextStyle(fontSize: 10, color: AppTheme.secondaryText)),
                  ),
                );
              }).toList(),
            ),
            const SizedBox(height: 16),
            Row(
              children: [
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text('Tone', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.secondaryText)),
                      const SizedBox(height: 6),
                      DropdownButtonFormField<String>(
                        dropdownColor: AppTheme.cardBgElevated,
                        initialValue: _tone,
                        isExpanded: true,
                        decoration: _dropdownDecor(),
                        items: ['Viral Hook', 'Educational', 'Dramatic Story', 'Motivational'].map((t) => DropdownMenuItem(value: t, child: Text(t, style: const TextStyle(fontSize: 12)))).toList(),
                        onChanged: (val) {
                          if (val != null) setState(() => _tone = val);
                        },
                      ),
                    ],
                  ),
                ),
                const SizedBox(width: 12),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text('Duration', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.secondaryText)),
                      const SizedBox(height: 6),
                      DropdownButtonFormField<int>(
                        dropdownColor: AppTheme.cardBgElevated,
                        initialValue: _durationSeconds,
                        isExpanded: true,
                        decoration: _dropdownDecor(),
                        items: const [
                          DropdownMenuItem(value: 30, child: Text('30 Seconds', style: TextStyle(fontSize: 12))),
                          DropdownMenuItem(value: 60, child: Text('60 Seconds', style: TextStyle(fontSize: 12))),
                        ],
                        onChanged: (val) {
                          if (val != null) setState(() => _durationSeconds = val);
                        },
                      ),
                    ],
                  ),
                ),
              ],
            ),
            const SizedBox(height: 20),
            SizedBox(
              width: double.infinity,
              height: 40,
              child: ElevatedButton.icon(
                icon: const Icon(Icons.auto_awesome, size: 16),
                label: const Text('Generate Faceless Video', style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold)),
                style: ElevatedButton.styleFrom(
                  backgroundColor: AppTheme.accentCyan,
                  foregroundColor: Colors.black,
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                  elevation: 0,
                ),
                onPressed: _generateFacelessVideo,
              ),
            ),
          ],
        ],
      ),
    );
  }

  InputDecoration _dropdownDecor() {
    return InputDecoration(
      isDense: true,
      contentPadding: const EdgeInsets.symmetric(horizontal: 10, vertical: 10),
      filled: true,
      fillColor: AppTheme.surfaceDim,
      border: OutlineInputBorder(borderRadius: BorderRadius.circular(8), borderSide: BorderSide(color: AppTheme.borderGlass)),
      enabledBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(8), borderSide: BorderSide(color: AppTheme.borderGlass)),
      focusedBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(8), borderSide: BorderSide(color: AppTheme.accentCyan)),
    );
  }
}
