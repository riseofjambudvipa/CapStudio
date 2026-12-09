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
import 'package:path/path.dart' as p;
import '../../../../../app/theme.dart';
import '../../../../../core/database/schemas/word.dart';
import '../../../../../core/fonts/font_service.dart';
import '../../../../../core/logger/logger_service.dart';
import '../../../../../core/subtitle/srt_importer.dart';
import '../../../../../core/utils/app_dirs.dart';
import '../../../../../core/utils/premium_blur_dialog.dart';
import '../../../../../core/video/transcript_ai_enrichment_service.dart';
import '../../../../../core/whisper/whisper_service.dart';
import '../../../../editor/domain/style_templates.dart';
import '../../../../editor/presentation/controllers/editor_controller.dart';
import '../../controllers/dashboard_controller.dart';

/// Modal dialog for video translation & localized multi-script subtitling:
/// - Video selector (with sidecar .srt detection or automatic Whisper STT)
/// - Target translation languages with automatic native script font binding
/// - AI/offline transcript translation preserving word-level timestamps
/// - Instant launch into the localized caption studio
class LocaliseVideoDialog extends ConsumerStatefulWidget {
  const LocaliseVideoDialog({super.key});

  static Future<void> show(BuildContext context) async {
    await showDialog<void>(
      context: context,
      barrierColor: Colors.black.withValues(alpha: 0.5),
      builder: (ctx) => const LocaliseVideoDialog(),
    );
  }

  @override
  ConsumerState<LocaliseVideoDialog> createState() => _LocaliseVideoDialogState();
}

class _LocaliseVideoDialogState extends ConsumerState<LocaliseVideoDialog> {
  String _selectedLang = 'es';
  String _videoPath = '';
  String _videoName = '';
  bool _isLocalising = false;
  String _statusText = '';

  static const List<Map<String, String>> _languages = [
    {'code': 'es', 'name': 'Spanish (Español)', 'flag': '🇪🇸'},
    {'code': 'hi', 'name': 'Hindi (हिन्दी)', 'flag': '🇮🇳'},
    {'code': 'fr', 'name': 'French (Français)', 'flag': '🇫🇷'},
    {'code': 'de', 'name': 'German (Deutsch)', 'flag': '🇩🇪'},
    {'code': 'ja', 'name': 'Japanese (日本語)', 'flag': '🇯🇵'},
    {'code': 'pt', 'name': 'Portuguese (Português)', 'flag': '🇧🇷'},
    {'code': 'ru', 'name': 'Russian (Русский)', 'flag': '🇷🇺'},
    {'code': 'ar', 'name': 'Arabic (العربية)', 'flag': '🇸🇦'},
    {'code': 'zh', 'name': 'Chinese Simplified (简体中文)', 'flag': '🇨🇳'},
    {'code': 'zh-tw', 'name': 'Chinese Traditional (繁體中文)', 'flag': '🇹🇼'},
    {'code': 'it', 'name': 'Italian (Italiano)', 'flag': '🇮🇹'},
    {'code': 'ko', 'name': 'Korean (한국어)', 'flag': '🇰🇷'},
    {'code': 'tr', 'name': 'Turkish (Türkçe)', 'flag': '🇹🇷'},
    {'code': 'nl', 'name': 'Dutch (Nederlands)', 'flag': '🇳🇱'},
    {'code': 'pl', 'name': 'Polish (Polski)', 'flag': '🇵🇱'},
    {'code': 'id', 'name': 'Indonesian (Bahasa Indonesia)', 'flag': '🇮🇩'},
    {'code': 'vi', 'name': 'Vietnamese (Tiếng Việt)', 'flag': '🇻🇳'},
    {'code': 'th', 'name': 'Thai (ไทย)', 'flag': '🇹🇭'},
    {'code': 'he', 'name': 'Hebrew (עברית)', 'flag': '🇮🇱'},
    {'code': 'ur', 'name': 'Urdu (اردو)', 'flag': '🇵🇰'},
    {'code': 'bn', 'name': 'Bengali (বাংলা)', 'flag': '🇧🇩'},
    {'code': 'ta', 'name': 'Tamil (தமிழ்)', 'flag': '🇮🇳'},
    {'code': 'te', 'name': 'Telugu (తెలుగు)', 'flag': '🇮🇳'},
    {'code': 'mr', 'name': 'Marathi (मराठी)', 'flag': '🇮🇳'},
    {'code': 'gu', 'name': 'Gujarati (ગુજરાતી)', 'flag': '🇮🇳'},
    {'code': 'kn', 'name': 'Kannada (ಕನ್ನಡ)', 'flag': '🇮🇳'},
    {'code': 'ml', 'name': 'Malayalam (മലയാളം)', 'flag': '🇮🇳'},
    {'code': 'pa', 'name': 'Punjabi (ਪੰਜਾਬੀ)', 'flag': '🇮🇳'},
    {'code': 'sv', 'name': 'Swedish (Svenska)', 'flag': '🇸🇪'},
    {'code': 'no', 'name': 'Norwegian (Norsk)', 'flag': '🇳🇴'},
    {'code': 'da', 'name': 'Danish (Dansk)', 'flag': '🇩🇰'},
    {'code': 'fi', 'name': 'Finnish (Suomi)', 'flag': '🇫🇮'},
    {'code': 'el', 'name': 'Greek (Ελληνικά)', 'flag': '🇬🇷'},
    {'code': 'cs', 'name': 'Czech (Čeština)', 'flag': '🇨🇿'},
    {'code': 'ro', 'name': 'Romanian (Română)', 'flag': '🇷🇴'},
    {'code': 'hu', 'name': 'Hungarian (Magyar)', 'flag': '🇭🇺'},
    {'code': 'uk', 'name': 'Ukrainian (Українська)', 'flag': '🇺🇦'},
    {'code': 'fa', 'name': 'Persian (فارسی)', 'flag': '🇮🇷'},
    {'code': 'ne', 'name': 'Nepali (नेपाली)', 'flag': '🇳🇵'},
    {'code': 'si', 'name': 'Sinhala (සිංහල)', 'flag': '🇱🇰'},
    {'code': 'my', 'name': 'Burmese (မြန်မာ)', 'flag': '🇲🇲'},
    {'code': 'km', 'name': 'Khmer (ខ្មែរ)', 'flag': '🇰🇭'},
    {'code': 'lo', 'name': 'Lao (ລາວ)', 'flag': '🇱🇦'},
    {'code': 'ka', 'name': 'Georgian (ქართული)', 'flag': '🇬🇪'},
    {'code': 'hy', 'name': 'Armenian (Հայերեն)', 'flag': '🇦🇲'},
    {'code': 'am', 'name': 'Amharic (አማርኛ)', 'flag': '🇪🇹'},
    {'code': 'tl', 'name': 'Filipino (Tagalog)', 'flag': '🇵🇭'},
    {'code': 'ms', 'name': 'Malay (Bahasa Melayu)', 'flag': '🇲🇾'},
    {'code': 'sw', 'name': 'Swahili (Kiswahili)', 'flag': '🇰🇪'},
  ];

  @override
  void initState() {
    super.initState();
    if (!kIsWeb && AppDirs.isInitialized) {
      final demoPortrait = p.join(AppDirs.assets, 'demo', 'portrait', 'demo.mp4');
      if (File(demoPortrait).existsSync()) {
        _videoPath = demoPortrait;
        _videoName = 'Sample Creator Video (Portrait)';
      }
    } else if (kIsWeb) {
      _videoPath = 'assets/demo/portrait/demo.mp4';
      _videoName = 'Sample Creator Video (Portrait)';
    }
  }

  Future<void> _pickVideoFile() async {
    final res = await FilePicker.pickFiles(type: FileType.video);
    final f = res?.files.firstOrNull;
    final resolvedPath = f == null ? null : (kIsWeb ? f.name : f.path);
    if (resolvedPath != null && mounted) {
      setState(() {
        _videoPath = resolvedPath;
        _videoName = f!.name.isNotEmpty ? f.name : p.basename(resolvedPath);
      });
    }
  }

  Future<void> _localiseVideo() async {
    if (_videoPath.isEmpty) return;

    setState(() {
      _isLocalising = true;
      _statusText = 'Loading video transcript...';
    });

    String? tempWavPath;
    try {
      final isDemoVideo = p.basename(_videoPath).toLowerCase() == 'demo.mp4' &&
          _videoPath.toLowerCase().contains('demo');
      // 1. Load source words from adjacent .srt sidecar first
      List<WordSchema> sourceWords = [];
      if (!kIsWeb) {
        final srtCandidates = [
          '${p.withoutExtension(_videoPath)}_subtitles.srt',
          '${p.withoutExtension(_videoPath)}.srt',
          if (isDemoVideo && AppDirs.isInitialized)
            p.join(AppDirs.assets, 'demo', 'portrait', 'demo_subtitles.srt'),
        ];

        for (final cand in srtCandidates) {
          final f = File(cand);
          if (f.existsSync()) {
            final bytes = await f.readAsBytes();
            sourceWords = SrtImporter.parseSrtBytes(bytes);
            if (sourceWords.isNotEmpty) break;
          }
        }
      }

      // 2. For real user videos without sidecar .srt, run Whisper transcription
      if (sourceWords.isEmpty && !isDemoVideo && !kIsWeb && File(_videoPath).existsSync()) {
        if (mounted) {
          setState(() => _statusText = 'Transcribing spoken audio via Whisper...');
        }
        final baseDir = AppDirs.isInitialized ? AppDirs.support : Directory.systemTemp.path;
        final isWav = _videoPath.toLowerCase().endsWith('.wav');
        final wavPath = isWav
            ? _videoPath
            : await WhisperService.instance.extractAudio(_videoPath, baseDir);
        if (!isWav) tempWavPath = wavPath;
        final txResult = await WhisperService.instance
            .transcribe(wavPath: wavPath)
            .timeout(const Duration(minutes: 3));
        sourceWords = txResult.words;
      }

      if (sourceWords.isEmpty && isDemoVideo) {
        try {
          final byteData = await rootBundle.load('assets/demo/portrait/demo_subtitles.srt');
          sourceWords = SrtImporter.parseSrtBytes(byteData.buffer.asUint8List(byteData.offsetInBytes, byteData.lengthInBytes));
        } catch (e) {
          LoggerService.instance.debug('Localise demo srt bundle load skipped: $e');
        }
      }

      if (sourceWords.isEmpty) {
        throw Exception('No speech transcript found. Download a Whisper model in Settings or add a matching .srt file.');
      }

      if (!mounted) return;
      setState(() => _statusText = 'Translating subtitles to ${_languages.firstWhere((l) => l['code'] == _selectedLang, orElse: () => _languages.first)['name']}...');
      final translatedWords = await TranscriptAiEnrichmentService.instance.translateWords(
        words: sourceWords,
        targetLanguageCode: _selectedLang,
        targetLanguageName: _languages.firstWhere((l) => l['code'] == _selectedLang, orElse: () => _languages.first)['name'] ?? _selectedLang,
      );

      // Select language-compatible font
      final fontName = suggestFontForLanguage(_selectedLang);
      await FontService.instance.ensureLanguageFontLoaded(fontName);
      StyleTemplate? matchedTemplate;
      for (final t in allTemplates) {
        if (t.id == 'cap_popular_1') {
          matchedTemplate = t;
          break;
        }
      }
      final template = matchedTemplate ?? allTemplates[0];
      final langMeta = _languages.firstWhere((l) => l['code'] == _selectedLang, orElse: () => _languages.first);
      final projectName = 'Localised (${langMeta['name']}) - ${_videoName.isNotEmpty ? _videoName : 'Video'}';

      final dur = sourceWords.isNotEmpty ? (sourceWords.last.end ?? 60.0) : 60.0;
      final project = await ref.read(dashboardProvider.notifier).createDirectProject(
        name: projectName,
        videoPath: _videoPath,
        duration: dur,
        width: 1080,
        height: 1920,
        words: translatedWords,
        fontFamily: fontName,
        fontWeight: '700',
        textTransform: ['ja', 'zh', 'ar', 'hi'].contains(_selectedLang) ? 'none' : 'uppercase',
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
    } catch (e) {
      LoggerService.instance.log(LogLevel.error, 'LocaliseVideo', 'Error localising: $e');
      if (mounted) {
        setState(() => _isLocalising = false);
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('Localisation failed: $e'), backgroundColor: AppTheme.accentRed),
        );
      }
    } finally {
      if (tempWavPath != null) {
        try {
          final f = File(tempWavPath);
          if (f.existsSync()) await f.delete();
        } catch (e) {
          LoggerService.instance.debug('LocaliseVideo temp WAV cleanup skipped: $e');
        }
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    return PremiumBlurDialog(
      maxWidth: 520,
      glowColor: AppTheme.accentOrange,
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 3),
                decoration: BoxDecoration(
                  color: AppTheme.accentOrange.withValues(alpha: 0.2),
                  borderRadius: BorderRadius.circular(4),
                ),
                child: Text('BETA', style: TextStyle(fontSize: 10, fontWeight: FontWeight.w900, color: AppTheme.accentOrange)),
              ),
              const SizedBox(width: 8),
              Expanded(
                child: Text(
                  'LOCALISE MAX',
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
            'Turn one video into many with AI translation, localized fonts & timed captions.',
            style: TextStyle(fontSize: 12, color: AppTheme.secondaryText),
          ),
          const SizedBox(height: 16),
          if (_isLocalising) ...[
            Container(
              padding: const EdgeInsets.all(22),
              decoration: BoxDecoration(
                color: AppTheme.cardBgElevated,
                borderRadius: BorderRadius.circular(10),
                border: Border.all(color: AppTheme.borderGlass),
              ),
              child: Column(
                children: [
                  LinearProgressIndicator(
                    valueColor: AlwaysStoppedAnimation(AppTheme.accentOrange),
                    backgroundColor: AppTheme.surfaceDim,
                  ),
                  const SizedBox(height: 14),
                  Text(_statusText, style: TextStyle(fontSize: 12, fontWeight: FontWeight.w600, color: AppTheme.primaryText)),
                ],
              ),
            ),
          ] else ...[
            Text('Source Video', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.secondaryText)),
            const SizedBox(height: 6),
            Container(
              padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
              decoration: BoxDecoration(
                color: AppTheme.surfaceDim,
                borderRadius: BorderRadius.circular(8),
                border: Border.all(color: AppTheme.borderGlass),
              ),
              child: Row(
                children: [
                  Icon(Icons.video_file_outlined, size: 16, color: AppTheme.accentOrange),
                  const SizedBox(width: 8),
                  Expanded(
                    child: Text(
                      _videoName.isNotEmpty ? _videoName : 'No video selected',
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(fontSize: 12, color: AppTheme.primaryText),
                    ),
                  ),
                  InkWell(
                    onTap: _pickVideoFile,
                    child: Text('Change', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.accentOrange)),
                  ),
                ],
              ),
            ),
            const SizedBox(height: 14),
            Text('Target Language', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.secondaryText)),
            const SizedBox(height: 6),
            DropdownButtonFormField<String>(
              dropdownColor: AppTheme.cardBgElevated,
              initialValue: _selectedLang,
              isExpanded: true,
              decoration: InputDecoration(
                isDense: true,
                contentPadding: const EdgeInsets.symmetric(horizontal: 10, vertical: 10),
                filled: true,
                fillColor: AppTheme.surfaceDim,
                border: OutlineInputBorder(borderRadius: BorderRadius.circular(8), borderSide: BorderSide(color: AppTheme.borderGlass)),
                enabledBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(8), borderSide: BorderSide(color: AppTheme.borderGlass)),
                focusedBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(8), borderSide: BorderSide(color: AppTheme.accentOrange)),
              ),
              items: _languages.map((l) {
                return DropdownMenuItem(
                  value: l['code'],
                  child: Row(
                    children: [
                      Text(l['flag']!, style: const TextStyle(fontSize: 14)),
                      const SizedBox(width: 8),
                      Text(l['name']!, style: const TextStyle(fontSize: 12)),
                    ],
                  ),
                );
              }).toList(),
              onChanged: (val) {
                if (val != null) setState(() => _selectedLang = val);
              },
            ),
            const SizedBox(height: 20),
            SizedBox(
              width: double.infinity,
              height: 40,
              child: ElevatedButton.icon(
                icon: const Icon(Icons.translate, size: 16),
                label: const Text('Localise Video & Subtitles', style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold)),
                style: ElevatedButton.styleFrom(
                  backgroundColor: AppTheme.accentOrange,
                  foregroundColor: AppTheme.onAccentText,
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                  elevation: 0,
                ),
                onPressed: _localiseVideo,
              ),
            ),
          ],
        ],
      ),
    );
  }
}
