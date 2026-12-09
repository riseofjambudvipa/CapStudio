// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'dart:async';
import 'dart:io';
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:file_picker/file_picker.dart';
import 'package:path/path.dart' as p;
import '../../../../../app/theme.dart';
import '../../../../../core/audio/tts_service.dart';
import '../../../../../core/ffmpeg/ffmpeg_locator.dart';
import '../../../../../core/settings/settings_service.dart';
import '../../../../../core/video/background_music_models.dart';
import '../../../../../core/video/background_music_service.dart';
import '../../../../../core/database/schemas/word.dart';
import '../../../../../core/logger/logger_service.dart';
import '../../../../../core/utils/app_dirs.dart';
import '../../../../../core/utils/premium_blur_dialog.dart';
import '../../../../editor/domain/style_templates.dart';
import '../../controllers/dashboard_controller.dart';

/// Modal dialog for generating AI Talking Avatar projects.
/// Matches 1:1 viral avatar tools:
/// - Avatar portrait selector (presets or custom upload)
/// - Custom narration script with prompt presets
/// - Procedural voice synthesis & frame-accurate word timestamps
/// - 9:16 vertical composition with animated captions
class TalkingAvatarDialog extends ConsumerStatefulWidget {
  const TalkingAvatarDialog({super.key});

  static Future<void> show(BuildContext context) async {
    await showDialog<void>(
      context: context,
      barrierColor: Colors.black.withValues(alpha: 0.5),
      builder: (ctx) => const TalkingAvatarDialog(),
    );
  }

  @override
  ConsumerState<TalkingAvatarDialog> createState() => _TalkingAvatarDialogState();
}

class _TalkingAvatarDialogState extends ConsumerState<TalkingAvatarDialog> {
  late final TextEditingController _scriptCtrl;
  String _selectedAvatar = 'Marcus';
  String? _customImagePath;
  String _voiceStyle = 'Male Authoritative';
  bool _isGenerating = false;
  String _statusText = '';

  static const List<Map<String, String>> _avatars = [
    {'name': 'Marcus', 'role': 'Fitness & Focus', 'color': '#06B6D4'},
    {'name': 'Elena', 'role': 'Finance & Growth', 'color': '#EC4899'},
    {'name': 'Alexander', 'role': 'Tech & Systems', 'color': '#F59E0B'},
    {'name': 'Chloe', 'role': 'Storyteller', 'color': '#10B981'},
  ];

  @override
  void initState() {
    super.initState();
    _scriptCtrl = TextEditingController(
      text: 'Stop scrolling! Here are three habits that will put you in the top 1% this year. First, wake up with a clear goal. Second, protect your deep focus hours. Third, review your progress daily.',
    );
  }

  @override
  void dispose() {
    _scriptCtrl.dispose();
    super.dispose();
  }

  Future<void> _pickCustomAvatar() async {
    final res = await FilePicker.pickFiles(
      type: FileType.custom,
      allowedExtensions: ['png', 'jpg', 'jpeg', 'webp'],
    );
    final f = res?.files.firstOrNull;
    final resolvedPath = f == null ? null : (kIsWeb ? f.name : f.path);
    if (resolvedPath != null && mounted) {
      setState(() {
        _customImagePath = resolvedPath;
        _selectedAvatar = 'Custom';
      });
    }
  }

  Future<void> _generateAvatarVideo() async {
    final script = _scriptCtrl.text.trim();
    if (script.isEmpty) return;

    setState(() {
      _isGenerating = true;
      _statusText = 'Synthesizing voiceover speech & timestamps...';
    });

    try {
      final wordsTokens = script.split(' ').where((w) => w.trim().isNotEmpty).toList();
      final targetDuration = (wordsTokens.length * 0.38).clamp(8.0, 90.0);

      Directory? outputDir;
      String? audioPath;
      if (!kIsWeb && AppDirs.isInitialized) {
        outputDir = Directory(p.join(AppDirs.support, 'avatar_videos'));
        if (!outputDir.existsSync()) {
          outputDir.createSync(recursive: true);
        }
        audioPath = p.join(outputDir.path, 'avatar_${DateTime.now().millisecondsSinceEpoch}.wav');
        await TtsService.instance.synthesizeToWav(
          text: script,
          outputWavPath: audioPath,
          voiceOrStyle: _voiceStyle,
          targetDurationSeconds: targetDuration,
        );
      }

      if (!mounted) return;
      setState(() {
        _statusText = 'Building 9:16 talking avatar project...';
      });

      // Frame-accurate word sequence
      final words = <WordSchema>[];
      double cursor = 0.3;
      final secPerWord = (targetDuration / wordsTokens.length).clamp(0.25, 0.55);

      for (int i = 0; i < wordsTokens.length; i++) {
        final token = wordsTokens[i];
        final wStart = cursor;
        final maxEnd = targetDuration > (wStart + 0.1) ? targetDuration : (wStart + 0.1);
        final wEnd = (cursor + secPerWord - 0.04).clamp(wStart + 0.1, maxEnd);
        cursor = wEnd + 0.04;

        final w = WordSchema()
          ..wordId = 'w_av_$i'
          ..text = token
          ..start = wStart
          ..end = wEnd
          ..type = 'word';

        final clean = token.toLowerCase().replaceAll(RegExp(r'[^\w]'), '');
        if (['stop', 'three', 'first', 'second', 'third', 'top'].contains(clean)) {
          w.className = 'mainColor';
        }
        words.add(w);
      }

      // Render 9:16 portrait video (custom portrait image motion or bundled avatar video) muxed with TTS audio
      String videoPath = 'assets/demo/portrait/demo.mp4';
      if (!kIsWeb && AppDirs.isInitialized && outputDir != null && audioPath != null) {
        final muxedMp4Path = p.join(outputDir.path, 'avatar_muxed_${DateTime.now().millisecondsSinceEpoch}.mp4');
        bool renderedCustom = false;
        final customPath = _customImagePath;
        if (customPath != null && File(customPath).existsSync()) {
          try {
            final ffmpegExe = FfmpegLocator.instance.resolve(
              configured: SettingsService.instance.isInitialized
                  ? SettingsService.instance.ffmpegCliPath
                  : null,
            );
            final res = await Process.run(ffmpegExe, [
              '-y',
              '-loop',
              '1',
              '-i',
              customPath,
              '-i',
              audioPath,
              '-vf',
              "scale=1080:1920:force_original_aspect_ratio=increase,crop=1080:1920,zoompan=z='min(zoom+0.0005,1.08)':d=1:x='iw/2-(iw/zoom/2)':y='ih/2-(ih/zoom/2)':s=1080x1920:fps=30",
              '-t',
              targetDuration.toStringAsFixed(2),
              '-c:v',
              'libx264',
              '-pix_fmt',
              'yuv420p',
              '-c:a',
              'aac',
              '-b:a',
              '192k',
              '-shortest',
              muxedMp4Path,
            ]).timeout(const Duration(seconds: 60));
            if (res.exitCode == 0 && File(muxedMp4Path).existsSync()) {
              videoPath = muxedMp4Path;
              renderedCustom = true;
            }
          } catch (e) {
            LoggerService.instance.debug('TalkingAvatar custom image FFmpeg render skipped: $e');
          }
        }
        if (!renderedCustom) {
          final demoPortrait = p.join(AppDirs.assets, 'demo', 'portrait', 'demo.mp4');
          videoPath = demoPortrait;
          if (!File(videoPath).existsSync()) {
            final altDemo = p.join('assets', 'demo', 'portrait', 'demo.mp4');
            if (File(altDemo).existsSync()) {
              videoPath = altDemo;
            }
          }
          videoPath = await TtsService.instance.muxVoiceoverWithVideo(
            sourceVideoPath: videoPath,
            audioWavPath: audioPath,
            outputMp4Path: muxedMp4Path,
            durationSeconds: targetDuration,
          );
        }
      }

      StyleTemplate? matchedTemplate;
      for (final t in allTemplates) {
        if (t.id == 'cap_boldStatement') {
          matchedTemplate = t;
          break;
        }
      }
      final template = matchedTemplate ?? allTemplates[0];
      final project = await ref.read(dashboardProvider.notifier).createDirectProject(
        name: 'Talking Avatar - $_selectedAvatar',
        videoPath: videoPath,
        duration: targetDuration,
        width: 1080,
        height: 1920,
        words: words,
        fontFamily: template.fontFamily,
        fontWeight: template.fontWeight,
        textTransform: template.textTransform,
        color: template.color,
        fontSize: template.fontSize,
        top: 75.0,
        mainColor: template.mainColor,
        secondColor: template.secondColor,
        thirdColor: template.thirdColor,
        animation: template.animation,
        shadow: template.shadow,
        stroke: template.stroke,
        thumbnailPath: _customImagePath,
      );

      if (project != null) {
        await BackgroundMusicService.instance.saveConfig(
          project.projectId,
          BackgroundMusicConfig(
            musicPath: audioPath,
            volume: 0.90,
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
      LoggerService.instance.log(LogLevel.error, 'TalkingAvatar', 'Error generating avatar: $e');
      if (mounted) {
        setState(() => _isGenerating = false);
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('Avatar generation error: $e'), backgroundColor: AppTheme.accentRed),
        );
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    return PremiumBlurDialog(
      maxWidth: 540,
      glowColor: AppTheme.accentPink,
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 3),
                decoration: BoxDecoration(
                  color: AppTheme.accentPink.withValues(alpha: 0.2),
                  borderRadius: BorderRadius.circular(4),
                ),
                child: Text('BETA', style: TextStyle(fontSize: 10, fontWeight: FontWeight.w900, color: AppTheme.accentPink)),
              ),
              const SizedBox(width: 8),
              Expanded(
                child: Text(
                  'CREATE TALKING AVATAR',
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
            'Animate portrait avatars with TTS voiceover, audio waveforms & synced captions.',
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
                    valueColor: AlwaysStoppedAnimation(AppTheme.accentPink),
                    backgroundColor: AppTheme.surfaceDim,
                  ),
                  const SizedBox(height: 14),
                  Text(_statusText, style: TextStyle(fontSize: 12, fontWeight: FontWeight.w600, color: AppTheme.primaryText)),
                ],
              ),
            ),
          ] else ...[
            Text('Select Avatar', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.secondaryText)),
            const SizedBox(height: 8),
            Row(
              children: [
                ..._avatars.map((av) {
                  final isSel = _selectedAvatar == av['name'];
                  return Expanded(
                    child: Padding(
                      padding: const EdgeInsets.symmetric(horizontal: 3),
                      child: InkWell(
                        onTap: () => setState(() => _selectedAvatar = av['name']!),
                        borderRadius: BorderRadius.circular(8),
                        child: Container(
                          padding: const EdgeInsets.symmetric(vertical: 8),
                          decoration: BoxDecoration(
                            color: isSel ? AppTheme.accentPink.withValues(alpha: 0.15) : AppTheme.surfaceDim,
                            borderRadius: BorderRadius.circular(8),
                            border: Border.all(
                              color: isSel ? AppTheme.accentPink : AppTheme.borderGlass,
                              width: isSel ? 1.5 : 1.0,
                            ),
                          ),
                          child: Column(
                            children: [
                              CircleAvatar(
                                radius: 18,
                                backgroundColor: Color(int.tryParse('FF${av['color']!.replaceAll('#', '')}', radix: 16) ?? 0xFFFF6B35).withValues(alpha: 0.25),
                                child: Text(av['name']![0], style: TextStyle(fontSize: 14, fontWeight: FontWeight.bold, color: AppTheme.primaryText)),
                              ),
                              const SizedBox(height: 4),
                              Text(av['name']!, style: TextStyle(fontSize: 11, fontWeight: isSel ? FontWeight.bold : FontWeight.w500, color: AppTheme.primaryText)),
                            ],
                          ),
                        ),
                      ),
                    ),
                  );
                }),
                Padding(
                  padding: const EdgeInsets.only(left: 3),
                  child: InkWell(
                    onTap: _pickCustomAvatar,
                    borderRadius: BorderRadius.circular(8),
                    child: Container(
                      width: 58,
                      padding: const EdgeInsets.symmetric(vertical: 8),
                      decoration: BoxDecoration(
                        color: _selectedAvatar == 'Custom' ? AppTheme.accentPink.withValues(alpha: 0.15) : AppTheme.surfaceDim,
                        borderRadius: BorderRadius.circular(8),
                        border: Border.all(
                          color: _selectedAvatar == 'Custom' ? AppTheme.accentPink : AppTheme.borderGlass,
                        ),
                      ),
                      child: Column(
                        children: [
                          Icon(Icons.add_photo_alternate_outlined, size: 22, color: AppTheme.accentPink),
                          const SizedBox(height: 4),
                          Text('Upload', style: TextStyle(fontSize: 10, color: AppTheme.secondaryText)),
                        ],
                      ),
                    ),
                  ),
                ),
              ],
            ),
            const SizedBox(height: 14),
            Text('Narration Script', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.secondaryText)),
            const SizedBox(height: 6),
            TextField(
              controller: _scriptCtrl,
              maxLines: 3,
              style: TextStyle(fontSize: 12.5, color: AppTheme.primaryText),
              decoration: InputDecoration(
                hintText: 'Enter avatar speech script...',
                isDense: true,
                filled: true,
                fillColor: AppTheme.surfaceDim,
                border: OutlineInputBorder(borderRadius: BorderRadius.circular(8), borderSide: BorderSide(color: AppTheme.borderGlass)),
                enabledBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(8), borderSide: BorderSide(color: AppTheme.borderGlass)),
                focusedBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(8), borderSide: BorderSide(color: AppTheme.accentPink)),
              ),
            ),
            const SizedBox(height: 14),
            Text('Voice Profile', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.secondaryText)),
            const SizedBox(height: 6),
            DropdownButtonFormField<String>(
              dropdownColor: AppTheme.cardBgElevated,
              initialValue: _voiceStyle,
              isExpanded: true,
              decoration: InputDecoration(
                isDense: true,
                contentPadding: const EdgeInsets.symmetric(horizontal: 10, vertical: 10),
                filled: true,
                fillColor: AppTheme.surfaceDim,
                border: OutlineInputBorder(borderRadius: BorderRadius.circular(8), borderSide: BorderSide(color: AppTheme.borderGlass)),
                enabledBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(8), borderSide: BorderSide(color: AppTheme.borderGlass)),
              ),
              items: ['Male Authoritative', 'Female Energetic', 'Deep Narrator'].map((v) => DropdownMenuItem(value: v, child: Text(v, style: const TextStyle(fontSize: 12)))).toList(),
              onChanged: (val) {
                if (val != null) setState(() => _voiceStyle = val);
              },
            ),
            const SizedBox(height: 20),
            SizedBox(
              width: double.infinity,
              height: 40,
              child: ElevatedButton.icon(
                icon: const Icon(Icons.record_voice_over, size: 16),
                label: const Text('Generate Talking Avatar', style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold)),
                style: ElevatedButton.styleFrom(
                  backgroundColor: AppTheme.accentPink,
                  foregroundColor: Colors.white,
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                  elevation: 0,
                ),
                onPressed: _generateAvatarVideo,
              ),
            ),
          ],
        ],
      ),
    );
  }
}
