// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'dart:async';
import 'dart:io';
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/material.dart';
import 'package:flutter/services.dart' show rootBundle;
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:file_picker/file_picker.dart';
import 'package:http/http.dart' as http;
import 'package:path/path.dart' as p;
import '../../../../../app/theme.dart';
import '../../../../../core/database/schemas/word.dart';
import '../../../../../core/logger/logger_service.dart';
import '../../../../../core/subtitle/srt_importer.dart';
import '../../../../../core/utils/app_dirs.dart';
import '../../../../../core/utils/schema_clones.dart';
import '../../../../../core/utils/premium_blur_dialog.dart';
import '../../../../../core/video/viral_clip_models.dart';
import '../../../../../core/video/viral_hook_detector.dart';
import '../../../../../core/whisper/whisper_service.dart';
import '../../../../editor/domain/style_templates.dart';
import '../../controllers/dashboard_controller.dart';

/// Interactive modal for Magic Clips & Auto Clipping long-form video:
/// - File picker, URL download (via yt-dlp or direct video link), or sample clip trigger
/// - Whisper offline transcription + AI Viral Hook Detector analyzing curiosity gap, energy, and WPM
/// - Ranked viral clip candidate cards with virality scores & hook tags
/// - One-click clip opening in CapStudio's caption editor
class MagicClipsDialog extends ConsumerStatefulWidget {
  const MagicClipsDialog({super.key});

  static Future<void> show(BuildContext context) async {
    await showDialog<void>(
      context: context,
      barrierColor: Colors.black.withValues(alpha: 0.5),
      builder: (ctx) => const MagicClipsDialog(),
    );
  }

  @override
  ConsumerState<MagicClipsDialog> createState() => _MagicClipsDialogState();
}

class _MagicClipsDialogState extends ConsumerState<MagicClipsDialog> {
  late final TextEditingController _urlCtrl;
  bool _isAnalyzing = false;
  String _statusText = '';
  String? _errorMessage;
  List<ViralClipCandidate> _clips = [];
  List<WordSchema> _sourceWords = [];
  String _sourceVideoPath = '';
  

  @override
  void initState() {
    super.initState();
    _urlCtrl = TextEditingController();
  }

  @override
  void dispose() {
    _urlCtrl.dispose();
    super.dispose();
  }

  Future<void> _pickVideoFile() async {
    final res = await FilePicker.pickFiles(
      type: FileType.video,
    );
    final f = res?.files.firstOrNull;
    final resolvedPath = f == null ? null : (kIsWeb ? f.name : f.path);
    if (resolvedPath != null) {
      await _processVideo(resolvedPath, isDemo: false);
    }
  }

  Future<void> _useDemoPodcast() async {
    if (!kIsWeb && AppDirs.isInitialized) {
      final demoPortrait = p.join(AppDirs.assets, 'demo', 'portrait', 'demo.mp4');
      final demoFile = File(demoPortrait);
      if (demoFile.existsSync()) {
        await _processVideo(demoPortrait, isDemo: true);
        return;
      }
    }
    _simulateDemoClips();
  }

  Future<void> _processUrl(String rawUrl) async {
    final query = rawUrl.trim();
    if (query.isEmpty) {
      setState(() => _errorMessage = 'Enter an http(s) video URL first.');
      return;
    }
    if (kIsWeb || !(query.startsWith('http://') || query.startsWith('https://'))) {
      setState(() {
        _errorMessage = kIsWeb
            ? 'Direct remote URL downloading is restricted in Web browsers. Pick a local video file or try the Demo Video.'
            : 'Please enter a valid http(s) video URL.';
      });
      return;
    }

    setState(() {
      _isAnalyzing = true;
      _errorMessage = null;
      _statusText = 'Downloading media stream from URL...';
    });

    final dlDir = Directory(p.join(AppDirs.isInitialized ? AppDirs.support : Directory.systemTemp.path, 'downloads'));
    if (!dlDir.existsSync()) dlDir.createSync(recursive: true);
    final outMp4 = p.join(dlDir.path, 'magic_clip_${DateTime.now().millisecondsSinceEpoch}.mp4');
    bool downloaded = false;

    try {
      final res = await Process.run('yt-dlp', ['-f', 'mp4', '-o', outMp4, query]).timeout(const Duration(seconds: 60));
      downloaded = res.exitCode == 0 && File(outMp4).existsSync();
    } catch (e) {
      LoggerService.instance.debug('MagicClips yt-dlp unavailable: $e');
    }

    if (!downloaded && (query.toLowerCase().contains('.mp4') || query.toLowerCase().contains('.mov') || query.toLowerCase().contains('.webm'))) {
      final client = http.Client();
      try {
        final resp = await client.get(Uri.parse(query)).timeout(const Duration(seconds: 30));
        if (resp.statusCode == 200 && resp.bodyBytes.isNotEmpty) {
          await File(outMp4).writeAsBytes(resp.bodyBytes);
          downloaded = true;
        }
      } catch (e) {
        LoggerService.instance.debug('MagicClips HTTP download error: $e');
      } finally {
        client.close();
      }
    }

    if (!downloaded) {
      if (!mounted) return;
      setState(() {
        _isAnalyzing = false;
        _errorMessage = 'Could not download media from this URL (requires yt-dlp on PATH or direct .mp4/.mov link). Pick a local video instead.';
      });
      return;
    }

    await _processVideo(outMp4, isDemo: false);
  }

  Future<void> _processVideo(String videoPath, {bool isDemo = false}) async {
    setState(() {
      _isAnalyzing = true;
      _errorMessage = null;
      _statusText = 'Loading transcript or sidecar subtitles...';
      _sourceVideoPath = videoPath;
    });

    String? tempWavPath;
    try {
      // 1. Load adjacent .srt sidecar first if present
      List<WordSchema> words = [];
      if (!kIsWeb) {
        final srtCandidates = [
          '${p.withoutExtension(videoPath)}_subtitles.srt',
          '${p.withoutExtension(videoPath)}.srt',
          if (isDemo && AppDirs.isInitialized)
            p.join(AppDirs.assets, 'demo', 'portrait', 'demo_subtitles.srt'),
        ];
        for (final cand in srtCandidates) {
          final f = File(cand);
          if (f.existsSync()) {
            final bytes = await f.readAsBytes();
            words = SrtImporter.parseSrtBytes(bytes);
            if (words.isNotEmpty) break;
          }
        }
      }

      // 2. For real user videos without sidecar .srt, run Whisper transcription
      if (words.isEmpty && !isDemo && !kIsWeb && File(videoPath).existsSync()) {
        if (mounted) {
          setState(() => _statusText = 'Transcribing video audio with Whisper...');
        }
        final baseDir = AppDirs.isInitialized ? AppDirs.support : Directory.systemTemp.path;
        final isWav = videoPath.toLowerCase().endsWith('.wav');
        final wavPath = isWav
            ? videoPath
            : await WhisperService.instance.extractAudio(videoPath, baseDir);
        if (!isWav) tempWavPath = wavPath;
        final txResult = await WhisperService.instance
            .transcribe(wavPath: wavPath)
            .timeout(const Duration(minutes: 3));
        words = txResult.words;
      }

      // 3. Only use demo subtitles / mock tokens when explicitly running demo mode
      if (words.isEmpty && isDemo) {
        try {
          final byteData = await rootBundle.load('assets/demo/portrait/demo_subtitles.srt');
          words = SrtImporter.parseSrtBytes(byteData.buffer.asUint8List(byteData.offsetInBytes, byteData.lengthInBytes));
        } catch (e) {
          LoggerService.instance.debug('MagicClips demo srt bundle load skipped: $e');
        }
        if (words.isEmpty) {
          words = _generatePodcastMockWords();
        }
      }

      if (words.isEmpty) {
        if (!mounted) return;
        setState(() {
          _isAnalyzing = false;
          _clips = [];
          _errorMessage = 'No speech transcript could be extracted. Configure a Whisper model in Settings or place an .srt subtitle file alongside your video.';
        });
        return;
      }

      _sourceWords = words;
      final dur = words.last.end ?? 60.0;

      if (!mounted) return;
      setState(() => _statusText = 'Ranking viral hook retention & story arcs...');

      final detector = ViralHookDetector();
      final candidates = detector.detectHooks(
        words: words,
        totalDuration: dur,
        minDuration: 8.0,
        maxDuration: 45.0,
      );

      setState(() {
        _isAnalyzing = false;
        _clips = candidates.isNotEmpty ? candidates : (isDemo ? _fallbackClips() : []);
        if (_clips.isEmpty) {
          _errorMessage = 'Transcript was too short to slice into viral clip segments.';
        }
      });
    } catch (e) {
      LoggerService.instance.log(LogLevel.error, 'MagicClips', 'Error detecting clips: $e');
      if (!mounted) return;
      if (isDemo) {
        _simulateDemoClips();
      } else {
        setState(() {
          _isAnalyzing = false;
          _clips = [];
          _errorMessage = 'Clip analysis failed: $e';
        });
      }
    } finally {
      if (tempWavPath != null) {
        try {
          final f = File(tempWavPath);
          if (f.existsSync()) await f.delete();
        } catch (e) {
          LoggerService.instance.debug('MagicClips temp WAV cleanup skipped: $e');
        }
      }
    }
  }

  void _simulateDemoClips() {
    setState(() {
      _isAnalyzing = false;
      _sourceVideoPath = (!kIsWeb && AppDirs.isInitialized)
          ? p.join(AppDirs.assets, 'demo', 'portrait', 'demo.mp4')
          : 'assets/demo/portrait/demo.mp4';
      _sourceWords = _generatePodcastMockWords();
      
      _clips = _fallbackClips();
    });
  }

  List<ViralClipCandidate> _fallbackClips() {
    return [
      ViralClipCandidate(
        id: 'clip_1',
        start: 0.0,
        end: 18.0,
        duration: 18.0,
        score: 95.0,
        hookText: 'What if I told you',
        hookCategory: 'Curiosity Gap',
        summary: 'When I was younger, I loved solving little puzzles and building things from scratch...',
        wordCount: 32,
        wordsPerMinute: 155,
        hookScore: 38,
        energyScore: 19,
        wpmScore: 18,
        hookInFirstFive: true,
        questionCount: 1,
        viralTitle: 'The Truth About Building Things From Scratch',
      ),
      ViralClipCandidate(
        id: 'clip_2',
        start: 5.8,
        end: 28.0,
        duration: 22.2,
        score: 88.0,
        hookText: 'Trying different approaches',
        hookCategory: 'Value Promise',
        summary: 'Today, I enjoy learning new ideas and trying different approaches to solve problems...',
        wordCount: 42,
        wordsPerMinute: 160,
        hookScore: 32,
        energyScore: 18,
        wpmScore: 19,
        hookInFirstFive: false,
        questionCount: 0,
        viralTitle: 'How To Master Learning New Ideas Fast',
      ),
      ViralClipCandidate(
        id: 'clip_3',
        start: 12.0,
        end: 36.0,
        duration: 24.0,
        score: 82.0,
        hookText: 'Sharing what I discovered',
        hookCategory: 'Action / Urgency',
        summary: 'Sharing what I have discovered with others is the ultimate hack for long-term retention...',
        wordCount: 38,
        wordsPerMinute: 148,
        hookScore: 30,
        energyScore: 17,
        wpmScore: 17,
        hookInFirstFive: false,
        questionCount: 0,
        viralTitle: 'Why Sharing Knowledge Makes You Unstoppable',
      ),
    ];
  }

  List<WordSchema> _generatePodcastMockWords() {
    const raw = 'When I was younger I loved solving little puzzles and building things from scratch. '
        'Even today I enjoy learning new ideas trying different approaches and sharing what I have discovered with others.';
    final tokens = raw.split(' ');
    final list = <WordSchema>[];
    double t = 0.2;
    for (int i = 0; i < tokens.length; i++) {
      final w = WordSchema()
        ..wordId = 'w_p_$i'
        ..text = tokens[i]
        ..start = t
        ..end = t + 0.35
        ..type = 'word';
      t += 0.38;
      list.add(w);
    }
    return list;
  }

  Future<void> _openClipInEditor(ViralClipCandidate clip) async {
    // Filter words within clip boundaries
    final maxClipDur = clip.duration > 0 ? clip.duration : 1.0;
    final clipWords = _sourceWords.where((w) {
      final s = w.start ?? 0.0;
      final e = w.end ?? 0.0;
      return s >= clip.start && e <= (clip.end + 0.3);
    }).map((w) {
      // Shift words to 0-based clip start while preserving all WordSchema fields
      final cloned = SchemaClones.cloneWord(w);
      cloned.start = ((w.start ?? 0.0) - clip.start).clamp(0.0, maxClipDur);
      cloned.end = ((w.end ?? 0.0) - clip.start).clamp(cloned.start!, maxClipDur);
      return cloned;
    }).toList();

    StyleTemplate? matchedTemplate;
    for (final t in allTemplates) {
      if (t.id == 'cap_popular_1') {
        matchedTemplate = t;
        break;
      }
    }
    final template = matchedTemplate ?? allTemplates[0];
    final defaultDemoPath = (!kIsWeb && AppDirs.isInitialized)
        ? p.join(AppDirs.assets, 'demo', 'portrait', 'demo.mp4')
        : 'assets/demo/portrait/demo.mp4';
    final project = await ref.read(dashboardProvider.notifier).createDirectProject(
      name: clip.displayTitle,
      videoPath: _sourceVideoPath.isNotEmpty ? _sourceVideoPath : defaultDemoPath,
      duration: clip.duration,
      width: 1080,
      height: 1920,
      words: clipWords,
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

    if (mounted && project != null) {
      Navigator.pop(context);
      context.go('/editor/${project.projectId}');
    }
  }

  @override
  Widget build(BuildContext context) {
    return PremiumBlurDialog(
      maxWidth: 600,
      glowColor: AppTheme.accentGreen,
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 3),
                decoration: BoxDecoration(
                  color: AppTheme.accentGreen.withValues(alpha: 0.2),
                  borderRadius: BorderRadius.circular(4),
                ),
                child: Text('AI CLIPS', style: TextStyle(fontSize: 10, fontWeight: FontWeight.w900, color: AppTheme.accentGreen)),
              ),
              const SizedBox(width: 8),
              Expanded(
                child: Text(
                  'MAGIC CLIPS & AUTO CLIPPING',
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
            'Extract viral shorts from podcasts and long videos with AI hook & retention scoring.',
            style: TextStyle(fontSize: 12, color: AppTheme.secondaryText),
          ),
          const SizedBox(height: 16),
          if (_isAnalyzing) ...[
            Container(
              padding: const EdgeInsets.all(24),
              decoration: BoxDecoration(
                color: AppTheme.cardBgElevated,
                borderRadius: BorderRadius.circular(10),
                border: Border.all(color: AppTheme.borderGlass),
              ),
              child: Column(
                children: [
                  LinearProgressIndicator(
                    valueColor: AlwaysStoppedAnimation(AppTheme.accentGreen),
                    backgroundColor: AppTheme.surfaceDim,
                  ),
                  const SizedBox(height: 14),
                  Text(_statusText, style: TextStyle(fontSize: 12, fontWeight: FontWeight.w600, color: AppTheme.primaryText)),
                ],
              ),
            ),
          ] else if (_clips.isEmpty) ...[
            Row(
              children: [
                Expanded(
                  child: OutlinedButton.icon(
                    icon: Icon(Icons.video_file_outlined, size: 16, color: AppTheme.accentGreen),
                    label: Text('From My Computer', style: TextStyle(fontSize: 12, color: AppTheme.primaryText)),
                    style: OutlinedButton.styleFrom(
                      padding: const EdgeInsets.symmetric(vertical: 14),
                      side: BorderSide(color: AppTheme.borderGlass),
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                    ),
                    onPressed: () => unawaited(_pickVideoFile()),
                  ),
                ),
                const SizedBox(width: 10),
                Expanded(
                  child: ElevatedButton.icon(
                    icon: const Icon(Icons.play_circle_outline_rounded, size: 16),
                    label: const Text('Try Sample Podcast', style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold)),
                    style: ElevatedButton.styleFrom(
                      backgroundColor: AppTheme.accentGreen,
                      foregroundColor: Colors.black,
                      padding: const EdgeInsets.symmetric(vertical: 14),
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                      elevation: 0,
                    ),
                    onPressed: () => unawaited(_useDemoPodcast()),
                  ),
                ),
              ],
            ),
            const SizedBox(height: 14),
            Row(
              children: [
                Expanded(
                  child: TextField(
                    controller: _urlCtrl,
                    style: TextStyle(fontSize: 12, color: AppTheme.primaryText),
                    onSubmitted: (v) => unawaited(_processUrl(v)),
                    decoration: InputDecoration(
                      hintText: 'Paste direct video or YouTube URL (uses yt-dlp)...',
                      isDense: true,
                      filled: true,
                      fillColor: AppTheme.surfaceDim,
                      border: OutlineInputBorder(borderRadius: BorderRadius.circular(8), borderSide: BorderSide(color: AppTheme.borderGlass)),
                      enabledBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(8), borderSide: BorderSide(color: AppTheme.borderGlass)),
                    ),
                  ),
                ),
                const SizedBox(width: 8),
                IconButton(
                  icon: Icon(Icons.arrow_forward_rounded, color: AppTheme.accentGreen),
                  onPressed: () => unawaited(_processUrl(_urlCtrl.text)),
                ),
              ],
            ),
            if (_errorMessage != null) ...[
              const SizedBox(height: 10),
              Text(
                _errorMessage!,
                style: TextStyle(fontSize: 11.5, color: AppTheme.accentRed),
              ),
            ],
          ] else ...[
            Text('Detected Viral Clips (${_clips.length})', style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold, color: AppTheme.secondaryText)),
            const SizedBox(height: 10),
            ConstrainedBox(
              constraints: const BoxConstraints(maxHeight: 340),
              child: ListView.separated(
                shrinkWrap: true,
                itemCount: _clips.length,
                separatorBuilder: (_, __) => const SizedBox(height: 10),
                itemBuilder: (ctx, i) {
                  final clip = _clips[i];
                  final scoreInt = clip.score.round();
                  return Container(
                    padding: const EdgeInsets.all(12),
                    decoration: BoxDecoration(
                      color: AppTheme.cardBgElevated,
                      borderRadius: BorderRadius.circular(10),
                      border: Border.all(color: AppTheme.borderGlass),
                    ),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Row(
                          children: [
                            Container(
                              padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 3),
                              decoration: BoxDecoration(
                                color: (scoreInt >= 90 ? AppTheme.accentGreen : AppTheme.accentOrange).withValues(alpha: 0.2),
                                borderRadius: BorderRadius.circular(4),
                              ),
                              child: Text(
                                '$scoreInt% ${clip.viralityGrade}',
                                style: TextStyle(
                                  fontSize: 10,
                                  fontWeight: FontWeight.w900,
                                  color: scoreInt >= 90 ? AppTheme.accentGreen : AppTheme.accentOrange,
                                ),
                              ),
                            ),
                            const SizedBox(width: 8),
                            Container(
                              padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                              decoration: BoxDecoration(
                                color: AppTheme.surfaceDim,
                                borderRadius: BorderRadius.circular(4),
                              ),
                              child: Text(
                                clip.hookCategory,
                                style: TextStyle(fontSize: 10, color: AppTheme.secondaryText),
                              ),
                            ),
                            const Spacer(),
                            Text(
                              '${clip.duration.toInt()}s',
                              style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.mutedText),
                            ),
                          ],
                        ),
                        const SizedBox(height: 8),
                        Text(
                          clip.displayTitle,
                          style: TextStyle(fontSize: 12.5, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
                        ),
                        const SizedBox(height: 4),
                        Text(
                          clip.summary,
                          maxLines: 2,
                          overflow: TextOverflow.ellipsis,
                          style: TextStyle(fontSize: 11, color: AppTheme.secondaryText),
                        ),
                        const SizedBox(height: 10),
                        Align(
                          alignment: Alignment.centerRight,
                          child: ElevatedButton.icon(
                            icon: const Icon(Icons.edit, size: 13),
                            label: const Text('Open Clip in Editor', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold)),
                            style: ElevatedButton.styleFrom(
                              backgroundColor: AppTheme.accentGreen,
                              foregroundColor: Colors.black,
                              padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
                              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(6)),
                              elevation: 0,
                            ),
                            onPressed: () => _openClipInEditor(clip),
                          ),
                        ),
                      ],
                    ),
                  );
                },
              ),
            ),
          ],
        ],
      ),
    );
  }
}
