// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:path/path.dart' as p;
import '../../../../../../core/utils/app_dirs.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../../../../../../app/theme.dart';
import '../../../../../../core/audio/audio_service.dart';
import '../../../../../../core/audio/tts_service.dart';
import '../../../../../../core/video/background_music_models.dart';
import '../../../../../../core/video/background_music_service.dart';
import '../../../../../../core/database/schemas/project.dart';
import '../../../../../../core/fonts/font_service.dart';
import '../../../../../../core/logger/logger_service.dart';
import '../../../../../../core/video/transcript_ai_enrichment_service.dart';
import '../../../controllers/editor_controller.dart';

/// Language item representation for video translation.
class TranslationLanguage {
  final String code;
  final String name;

  const TranslationLanguage({required this.code, required this.name});
}

/// Floating popover dialog for AI video translation.
///
/// 1:1 match to viral studio architecture (Screenshots 4 & 5):
/// - Header: "Translate your video" with close button
/// - Language dropdown selector with country code badges:
///   `FR French`, `ES Spanish`, `DE German`, `IT Italian`, `PT Portuguese`,
///   `RU Russian`, `JA Japanese`, `KO Korean`, `ZH Chinese`, `HI Hindi`,
///   `AR Arabic`, `LT Lithuanian`, `NL Dutch`, `TR Turkish`
/// - "Translate Caption" switch toggle (default ON)
/// - "Translate Voice" switch toggle (AI voice dubbing, default OFF)
/// - Footer actions: "Cancel" and "Translate +1" (orange pill button)
class TranslateVideoDialog extends ConsumerStatefulWidget {
  final Project project;

  const TranslateVideoDialog({super.key, required this.project});

  static const List<TranslationLanguage> supportedLanguages = [
    TranslationLanguage(code: 'FR', name: 'French'),
    TranslationLanguage(code: 'ES', name: 'Spanish'),
    TranslationLanguage(code: 'DE', name: 'German'),
    TranslationLanguage(code: 'IT', name: 'Italian'),
    TranslationLanguage(code: 'PT', name: 'Portuguese'),
    TranslationLanguage(code: 'RU', name: 'Russian'),
    TranslationLanguage(code: 'JA', name: 'Japanese'),
    TranslationLanguage(code: 'KO', name: 'Korean'),
    TranslationLanguage(code: 'ZH', name: 'Chinese Simplified'),
    TranslationLanguage(code: 'ZH-TW', name: 'Chinese Traditional'),
    TranslationLanguage(code: 'HI', name: 'Hindi'),
    TranslationLanguage(code: 'AR', name: 'Arabic'),
    TranslationLanguage(code: 'NL', name: 'Dutch'),
    TranslationLanguage(code: 'TR', name: 'Turkish'),
    TranslationLanguage(code: 'PL', name: 'Polish'),
    TranslationLanguage(code: 'ID', name: 'Indonesian'),
    TranslationLanguage(code: 'VI', name: 'Vietnamese'),
    TranslationLanguage(code: 'TH', name: 'Thai'),
    TranslationLanguage(code: 'HE', name: 'Hebrew'),
    TranslationLanguage(code: 'UR', name: 'Urdu'),
    TranslationLanguage(code: 'BN', name: 'Bengali'),
    TranslationLanguage(code: 'TA', name: 'Tamil'),
    TranslationLanguage(code: 'TE', name: 'Telugu'),
    TranslationLanguage(code: 'MR', name: 'Marathi'),
    TranslationLanguage(code: 'GU', name: 'Gujarati'),
    TranslationLanguage(code: 'KN', name: 'Kannada'),
    TranslationLanguage(code: 'ML', name: 'Malayalam'),
    TranslationLanguage(code: 'PA', name: 'Punjabi'),
    TranslationLanguage(code: 'SV', name: 'Swedish'),
    TranslationLanguage(code: 'NO', name: 'Norwegian'),
    TranslationLanguage(code: 'DA', name: 'Danish'),
    TranslationLanguage(code: 'FI', name: 'Finnish'),
    TranslationLanguage(code: 'EL', name: 'Greek'),
    TranslationLanguage(code: 'CS', name: 'Czech'),
    TranslationLanguage(code: 'RO', name: 'Romanian'),
    TranslationLanguage(code: 'HU', name: 'Hungarian'),
    TranslationLanguage(code: 'UK', name: 'Ukrainian'),
    TranslationLanguage(code: 'FA', name: 'Persian'),
    TranslationLanguage(code: 'NE', name: 'Nepali'),
    TranslationLanguage(code: 'SI', name: 'Sinhala'),
    TranslationLanguage(code: 'MY', name: 'Burmese'),
    TranslationLanguage(code: 'KM', name: 'Khmer'),
    TranslationLanguage(code: 'LO', name: 'Lao'),
    TranslationLanguage(code: 'KA', name: 'Georgian'),
    TranslationLanguage(code: 'HY', name: 'Armenian'),
    TranslationLanguage(code: 'AM', name: 'Amharic'),
    TranslationLanguage(code: 'TL', name: 'Filipino (Tagalog)'),
    TranslationLanguage(code: 'MS', name: 'Malay'),
    TranslationLanguage(code: 'SW', name: 'Swahili'),
    TranslationLanguage(code: 'LT', name: 'Lithuanian'),
  ];

  static Future<void> show(BuildContext context, {required Project project}) async {
    await showDialog<void>(
      context: context,
      barrierColor: Colors.black.withValues(alpha: 0.35),
      builder: (ctx) => Dialog(
        backgroundColor: AppTheme.cardBgElevated,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(14),
          side: BorderSide(color: AppTheme.borderGlass, width: 1.2),
        ),
        insetPadding: const EdgeInsets.symmetric(horizontal: 24, vertical: 24),
        child: SizedBox(
          width: 340,
          child: TranslateVideoDialog(project: project),
        ),
      ),
    );
  }

  @override
  ConsumerState<TranslateVideoDialog> createState() => _TranslateVideoDialogState();
}

class _TranslateVideoDialogState extends ConsumerState<TranslateVideoDialog> {
  late TranslationLanguage _selectedLanguage;
  bool _translateCaption = true;
  bool _translateVoice = false;
  final String _selectedVoiceId = kTtsVoiceProfiles.first.id;
  bool _isTranslating = false;

  @override
  void initState() {
    super.initState();
    _selectedLanguage = TranslateVideoDialog.supportedLanguages.first; // FR French
  }

  Future<void> _performTranslation() async {
    setState(() => _isTranslating = true);
    unawaited(AudioService.instance.playSfx('click', 0.4));

    try {
      var activeWords = widget.project.words;
      if ((_translateCaption || _translateVoice) && activeWords.isNotEmpty) {
        final translatedWords = await TranscriptAiEnrichmentService.instance.translateWords(
          words: activeWords,
          targetLanguageCode: _selectedLanguage.code,
          targetLanguageName: _selectedLanguage.name,
        );
        activeWords = translatedWords;
        if (_translateCaption) {
          ref.read(editorProvider.notifier).importSubtitles(translatedWords);
          final suggestedFont = suggestFontForLanguage(_selectedLanguage.code);
          await FontService.instance.ensureLanguageFontLoaded(suggestedFont);
          ref.read(editorProvider.notifier).setFontFamily(suggestedFont);
        }
        LoggerService.instance.action(
          'TranslateVideoDialog',
          'Translated ${translatedWords.length} words to ${_selectedLanguage.name}',
        );
      }

      if (_translateVoice && activeWords.isNotEmpty) {
        final fullScript = activeWords
            .where((w) => w.hidden != true)
            .map((w) => w.text ?? '')
            .where((s) => s.trim().isNotEmpty)
            .join(' ');
        if (fullScript.isNotEmpty) {
          final targetDur = widget.project.duration > 1.0 ? widget.project.duration : 15.0;
          String resolvedDubPath;
          if (kIsWeb) {
            final voice = TtsService.instance.resolveVoice(_selectedVoiceId);
            final wavBytes = TtsService.synthesizeFormantSpeechWav(
              text: fullScript,
              basePitchHz: voice.basePitchHz,
              targetDurationSeconds: targetDur,
            );
            resolvedDubPath = 'data:audio/wav;base64,${base64Encode(wavBytes)}';
          } else {
            final baseDir = AppDirs.isInitialized ? AppDirs.support : Directory.systemTemp.path;
            final outWav = p.join(baseDir, 'tts_dub_${widget.project.projectId}_${_selectedLanguage.code}.wav');
            resolvedDubPath = await TtsService.instance.synthesizeToWav(
              text: fullScript,
              outputWavPath: outWav,
              voiceOrStyle: _selectedVoiceId,
              targetDurationSeconds: targetDur,
            );
          }
          final dubConfig = BackgroundMusicConfig(
            musicPath: resolvedDubPath,
            volume: 0.95,
            loop: false,
            enableDucking: false,
          );
          await BackgroundMusicService.instance.saveConfig(widget.project.projectId, dubConfig);
          ref.read(editorProvider.notifier).setBackgroundMusicConfig(dubConfig);
        }
      }

      unawaited(AudioService.instance.playSfx('ding', 0.5));

      if (mounted) {
        Navigator.pop(context);
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(
              _translateVoice
                  ? 'Translated captions and generated AI voice dub in ${_selectedLanguage.name}!'
                  : 'Successfully translated captions to ${_selectedLanguage.name}!',
            ),
            backgroundColor: AppTheme.accentGreen,
          ),
        );
      }
    } catch (e) {
      LoggerService.instance.error('TranslateVideoDialog', 'Translation failed: $e');
      if (mounted) {
        setState(() => _isTranslating = false);
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text('Translation error: $e'),
            backgroundColor: AppTheme.accentOrange,
          ),
        );
      }
    }
  }



  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          // Header
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Text(
                'Translate your video',
                style: TextStyle(
                  fontSize: 13,
                  fontWeight: FontWeight.bold,
                  color: AppTheme.primaryText,
                ),
              ),
              GestureDetector(
                onTap: () => Navigator.pop(context),
                child: Icon(Icons.close, size: 16, color: AppTheme.mutedText),
              ),
            ],
          ),
          const SizedBox(height: 14),

          // Language Selector Dropdown Row
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Text(
                'Language',
                style: TextStyle(fontSize: 12, fontWeight: FontWeight.w500, color: AppTheme.secondaryText),
              ),
              PopupMenuButton<TranslationLanguage>(
                initialValue: _selectedLanguage,
                color: AppTheme.cardBgElevated,
                shape: RoundedRectangleBorder(
                  borderRadius: BorderRadius.circular(10),
                  side: BorderSide(color: AppTheme.borderGlass),
                ),
                onSelected: (lang) => setState(() => _selectedLanguage = lang),
                itemBuilder: (ctx) => TranslateVideoDialog.supportedLanguages.map((lang) {
                  final isSelected = lang.code == _selectedLanguage.code;
                  return PopupMenuItem(
                    value: lang,
                    child: Row(
                      children: [
                        if (isSelected)
                          Icon(Icons.check, size: 14, color: AppTheme.accentOrange)
                        else
                          const SizedBox(width: 14),
                        const SizedBox(width: 6),
                        Container(
                          padding: const EdgeInsets.symmetric(horizontal: 4, vertical: 1),
                          decoration: BoxDecoration(
                            color: AppTheme.surfaceDim,
                            borderRadius: BorderRadius.circular(4),
                          ),
                          child: Text(
                            lang.code,
                            style: TextStyle(
                              fontSize: 9,
                              fontWeight: FontWeight.bold,
                              color: AppTheme.secondaryText,
                            ),
                          ),
                        ),
                        const SizedBox(width: 8),
                        Text(
                          lang.name,
                          style: TextStyle(
                            fontSize: 12,
                            fontWeight: isSelected ? FontWeight.bold : FontWeight.normal,
                            color: isSelected ? AppTheme.accentOrange : AppTheme.primaryText,
                          ),
                        ),
                      ],
                    ),
                  );
                }).toList(),
                child: Container(
                  padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                  decoration: BoxDecoration(
                    color: AppTheme.cardBg,
                    borderRadius: BorderRadius.circular(8),
                    border: Border.all(color: AppTheme.borderGlass),
                  ),
                  child: Row(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      Container(
                        padding: const EdgeInsets.symmetric(horizontal: 4, vertical: 1),
                        decoration: BoxDecoration(
                          color: AppTheme.surfaceDim,
                          borderRadius: BorderRadius.circular(4),
                        ),
                        child: Text(
                          _selectedLanguage.code,
                          style: TextStyle(
                            fontSize: 9,
                            fontWeight: FontWeight.bold,
                            color: AppTheme.secondaryText,
                          ),
                        ),
                      ),
                      const SizedBox(width: 6),
                      Text(
                        _selectedLanguage.name,
                        style: TextStyle(
                          fontSize: 12,
                          fontWeight: FontWeight.bold,
                          color: AppTheme.primaryText,
                        ),
                      ),
                      const SizedBox(width: 6),
                      Icon(Icons.keyboard_arrow_down, size: 14, color: AppTheme.mutedText),
                    ],
                  ),
                ),
              ),
            ],
          ),
          const SizedBox(height: 14),

          // Translate Caption Switch
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Text(
                'Translate Caption',
                style: TextStyle(fontSize: 12, fontWeight: FontWeight.w500, color: AppTheme.secondaryText),
              ),
              Switch(
                value: _translateCaption,
                activeTrackColor: AppTheme.accentOrange,
                activeThumbColor: AppTheme.onAccentText,
                onChanged: (val) => setState(() => _translateCaption = val),
              ),
            ],
          ),
          const SizedBox(height: 10),

          // Translate Voice Switch
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Text(
                'Translate Voice',
                style: TextStyle(fontSize: 12, fontWeight: FontWeight.w500, color: AppTheme.secondaryText),
              ),
              Switch(
                value: _translateVoice,
                activeTrackColor: AppTheme.accentOrange,
                activeThumbColor: AppTheme.onAccentText,
                onChanged: (val) => setState(() => _translateVoice = val),
              ),
            ],
          ),
          const SizedBox(height: 16),
          Divider(color: AppTheme.dividerColor, height: 1),
          const SizedBox(height: 12),

          // Footer Action Buttons: Cancel + Translate +1
          Row(
            mainAxisAlignment: MainAxisAlignment.end,
            children: [
              TextButton(
                onPressed: () => Navigator.pop(context),
                style: TextButton.styleFrom(
                  foregroundColor: AppTheme.secondaryText,
                  padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 8),
                ),
                child: const Text('Cancel', style: TextStyle(fontSize: 12)),
              ),
              const SizedBox(width: 8),
              ElevatedButton(
                onPressed: _isTranslating ? null : _performTranslation,
                style: ElevatedButton.styleFrom(
                  backgroundColor: AppTheme.accentOrange,
                  foregroundColor: AppTheme.onAccentText,
                  elevation: 0,
                  padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(18)),
                ),
                child: _isTranslating
                    ? const SizedBox(
                        width: 14,
                        height: 14,
                        child: CircularProgressIndicator(strokeWidth: 2, color: Colors.white),
                      )
                    : Row(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          const Text('Translate', style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold)),
                          const SizedBox(width: 4),
                          Container(
                            padding: const EdgeInsets.symmetric(horizontal: 4, vertical: 1),
                            decoration: BoxDecoration(
                              color: Colors.white.withValues(alpha: 0.25),
                              borderRadius: BorderRadius.circular(4),
                            ),
                            child: const Text(
                              '+1',
                              style: TextStyle(fontSize: 10, fontWeight: FontWeight.w900),
                            ),
                          ),
                        ],
                      ),
              ),
            ],
          ),
        ],
      ),
    );
  }
}
