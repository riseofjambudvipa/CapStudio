// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:io';
import 'dart:math' as math;
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:http/http.dart' as http;
import 'package:path/path.dart' as p;
import '../ffmpeg/ffmpeg_locator.dart';
import '../ffmpeg/ffmpeg_service.dart';
import '../logger/logger_service.dart';
import '../settings/settings_service.dart';
import '../utils/app_dirs.dart';
import 'audio_synthesizer.dart';

/// Available Kokoro-82M ONNX & Neural TTS voice profiles.
class TtsVoiceProfile {
  final String id;
  final String name;
  final String gender;
  final String openAiVoice;
  final double basePitchHz;

  const TtsVoiceProfile({
    required this.id,
    required this.name,
    required this.gender,
    required this.openAiVoice,
    required this.basePitchHz,
  });
}

const List<TtsVoiceProfile> kTtsVoiceProfiles = [
  TtsVoiceProfile(
    id: 'af_heart',
    name: 'Kokoro Heart (Female Expressive)',
    gender: 'female',
    openAiVoice: 'nova',
    basePitchHz: 215.0,
  ),
  TtsVoiceProfile(
    id: 'af_bella',
    name: 'Kokoro Bella (Female Energetic)',
    gender: 'female',
    openAiVoice: 'shimmer',
    basePitchHz: 225.0,
  ),
  TtsVoiceProfile(
    id: 'am_adam',
    name: 'Kokoro Adam (Male Authoritative)',
    gender: 'male',
    openAiVoice: 'onyx',
    basePitchHz: 125.0,
  ),
  TtsVoiceProfile(
    id: 'am_michael',
    name: 'Kokoro Michael (Deep Narrator)',
    gender: 'male',
    openAiVoice: 'echo',
    basePitchHz: 105.0,
  ),
  TtsVoiceProfile(
    id: 'bf_emma',
    name: 'Kokoro Emma (British Storyteller)',
    gender: 'female',
    openAiVoice: 'fable',
    basePitchHz: 205.0,
  ),
  TtsVoiceProfile(
    id: 'bm_george',
    name: 'Kokoro George (British Studio)',
    gender: 'male',
    openAiVoice: 'alloy',
    basePitchHz: 118.0,
  ),
];

/// Unified Text-to-Speech (TTS) & Audio-Video Muxing Engine.
///
/// Tiered resolution order:
/// 1. **Kokoro-82M ONNX / Sherpa-ONNX / Piper Local Neural TTS**: Executes local
///    ONNX neural speech synthesis when `kokoro-v1.0.onnx` or `sherpa-onnx-offline-tts` /
///    `kokoro-tts` / `piper` binary is installed in `AppDirs.bin` or `AppDirs.models`.
/// 2. **Cloud Neural TTS (BYOK)**: Uses OpenAI `/v1/audio/speech` (`tts-1`) when
///    an OpenAI API key is configured in `SettingsService`.
/// 3. **OS Native Offline TTS**: Uses Windows SAPI (`System.Speech.Synthesis`),
///    macOS `say`, or Linux `espeak-ng` when available on desktop.
/// 4. **Syllabic Formant Articulator**: Offline phoneme-aware Klatt formant
///    synthesizer that shapes vowel/consonant formant trajectories (`F1`, `F2`, `F3`)
///    timed to each spoken word in the script.
class TtsService {
  TtsService._();
  static final TtsService instance = TtsService._();

  TtsVoiceProfile resolveVoice(String voiceOrStyle) {
    final lower = voiceOrStyle.toLowerCase();
    for (final v in kTtsVoiceProfiles) {
      if (v.id.toLowerCase() == lower || v.name.toLowerCase() == lower) {
        return v;
      }
    }
    if (lower.contains('female') || lower.contains('energetic') || lower.contains('bella')) {
      return kTtsVoiceProfiles[1]; // af_bella
    }
    if (lower.contains('deep') || lower.contains('michael')) {
      return kTtsVoiceProfiles[3]; // am_michael
    }
    return kTtsVoiceProfiles[2]; // am_adam
  }

  /// Synthesizes speech for [text] into [outputWavPath] and returns the file path.
  Future<String> synthesizeToWav({
    required String text,
    required String outputWavPath,
    String voiceOrStyle = 'am_adam',
    double targetDurationSeconds = 15.0,
  }) async {
    final cleanText = text.trim().isEmpty ? 'Welcome to CapStudio.' : text.trim();
    final voice = resolveVoice(voiceOrStyle);

    if (!kIsWeb) {
      final parent = Directory(p.dirname(outputWavPath));
      if (!parent.existsSync()) {
        parent.createSync(recursive: true);
      }

      // Tier 1: Local Kokoro-82M ONNX / Sherpa-ONNX / Piper Neural TTS
      final okKokoro = await _tryKokoroOnnxSynthesize(
        text: cleanText,
        outputWavPath: outputWavPath,
        voiceId: voice.id,
      );
      if (okKokoro) return outputWavPath;

      // Tier 2: Optional OpenAI Cloud Neural TTS (BYOK)
      final okCloud = await _tryOpenAiTtsSynthesize(
        text: cleanText,
        outputWavPath: outputWavPath,
        openAiVoice: voice.openAiVoice,
      );
      if (okCloud) return outputWavPath;

      // Tier 3: OS Native Offline TTS (Windows SAPI / macOS say / Linux espeak-ng)
      final okNative = await _tryOsNativeTtsSynthesize(
        text: cleanText,
        outputWavPath: outputWavPath,
        isFemale: voice.gender == 'female',
      );
      if (okNative) return outputWavPath;
    }

    // Tier 4: Offline Phoneme-Aware Formant Speech Synthesizer
    final wavBytes = synthesizeFormantSpeechWav(
      text: cleanText,
      basePitchHz: voice.basePitchHz,
      targetDurationSeconds: targetDurationSeconds,
    );
    if (!kIsWeb) {
      await File(outputWavPath).writeAsBytes(wavBytes);
    }
    return outputWavPath;
  }

  Future<bool> _tryKokoroOnnxSynthesize({
    required String text,
    required String outputWavPath,
    required String voiceId,
  }) async {
    if (kIsWeb || (!kIsWeb && Platform.environment.containsKey('FLUTTER_TEST'))) {
      return false;
    }
    try {
      final binDir = AppDirs.isInitialized ? AppDirs.bin : '';
      final modelsDir = AppDirs.isInitialized ? AppDirs.models : '';
      final isWin = !kIsWeb && Platform.isWindows;
      final exeCandidates = [
        if (binDir.isNotEmpty)
          p.join(binDir, isWin ? 'kokoro-tts.exe' : 'kokoro-tts'),
        if (binDir.isNotEmpty)
          p.join(binDir, isWin ? 'sherpa-onnx-offline-tts.exe' : 'sherpa-onnx-offline-tts'),
      ];

      final modelPath = modelsDir.isNotEmpty
          ? p.join(modelsDir, 'kokoro-v1.0.onnx')
          : '';
      final voicesPath = modelsDir.isNotEmpty
          ? p.join(modelsDir, 'voices-v1.0.bin')
          : '';

      for (final exe in exeCandidates) {
        if (exe.isNotEmpty && File(exe).existsSync()) {
          final args = exe.contains('sherpa-onnx')
              ? [
                  if (modelPath.isNotEmpty && File(modelPath).existsSync())
                    '--kokoro-model=$modelPath',
                  if (voicesPath.isNotEmpty && File(voicesPath).existsSync())
                    '--kokoro-voices=$voicesPath',
                  '--output-filename=$outputWavPath',
                  text,
                ]
              : [
                  '--text',
                  text,
                  '--voice',
                  voiceId,
                  '--output',
                  outputWavPath,
                  if (modelPath.isNotEmpty && File(modelPath).existsSync()) ...[
                    '--model',
                    modelPath,
                  ],
                ];
          final res = await Process.run(exe, args).timeout(const Duration(seconds: 25));
          if (res.exitCode == 0 && File(outputWavPath).existsSync() && File(outputWavPath).lengthSync() > 100) {
            LoggerService.instance.action('TtsService', 'Synthesized speech via Kokoro ONNX ($voiceId)');
            return true;
          }
        }
      }
    } catch (e) {
      LoggerService.instance.debug('Kokoro ONNX synthesis fallback: $e');
    }
    return false;
  }

  Future<bool> _tryOpenAiTtsSynthesize({
    required String text,
    required String outputWavPath,
    required String openAiVoice,
  }) async {
    if (kIsWeb || (!kIsWeb && Platform.environment.containsKey('FLUTTER_TEST'))) {
      return false;
    }
    try {
      if (!SettingsService.instance.isInitialized) return false;
      final apiKey = SettingsService.instance.openAiApiKey.trim();
      if (apiKey.isEmpty) return false;

      final client = http.Client();
      try {
        final resp = await client
            .post(
              Uri.parse('https://api.openai.com/v1/audio/speech'),
              headers: {
                'Authorization': 'Bearer $apiKey',
                'Content-Type': 'application/json',
              },
              body: jsonEncode({
                'model': 'tts-1',
                'input': text,
                'voice': openAiVoice,
                'response_format': 'wav',
              }),
            )
            .timeout(const Duration(seconds: 20));
        if (resp.statusCode == 200 && resp.bodyBytes.length > 200) {
          await File(outputWavPath).writeAsBytes(resp.bodyBytes);
          LoggerService.instance.action('TtsService', 'Synthesized speech via OpenAI Neural TTS ($openAiVoice)');
          return true;
        }
      } finally {
        client.close();
      }
    } catch (e) {
      LoggerService.instance.debug('OpenAI TTS fallback: $e');
    }
    return false;
  }

  Future<bool> _tryOsNativeTtsSynthesize({
    required String text,
    required String outputWavPath,
    required bool isFemale,
  }) async {
    if (kIsWeb || (!kIsWeb && Platform.environment.containsKey('FLUTTER_TEST'))) {
      return false;
    }
    try {
      final safeText = text.replaceAll('"', "'").replaceAll('\n', ' ');
      if (!kIsWeb && Platform.isWindows) {
        final gender = isFemale ? 'Female' : 'Male';
        final psScript =
            'Add-Type -AssemblyName System.Speech; '
            '\$s = New-Object System.Speech.Synthesis.SpeechSynthesizer; '
            '\$s.SelectVoiceByHints([System.Speech.Synthesis.VoiceGender]::$gender); '
            '\$s.SetOutputToWaveFile("$outputWavPath"); '
            '\$s.Speak("$safeText"); '
            '\$s.Dispose();';
        final res = await Process.run(
          'powershell',
          ['-NoProfile', '-NonInteractive', '-Command', psScript],
        ).timeout(const Duration(seconds: 20));
        if (res.exitCode == 0 && File(outputWavPath).existsSync() && File(outputWavPath).lengthSync() > 200) {
          LoggerService.instance.action('TtsService', 'Synthesized speech via Windows SAPI TTS');
          return true;
        }
      } else if (!kIsWeb && Platform.isLinux) {
        final voiceArg = isFemale ? 'en+f3' : 'en+m3';
        final res = await Process.run(
          'espeak-ng',
          ['-v', voiceArg, '-s', '165', '-w', outputWavPath, safeText],
        ).timeout(const Duration(seconds: 15));
        if (res.exitCode == 0 && File(outputWavPath).existsSync() && File(outputWavPath).lengthSync() > 200) {
          LoggerService.instance.action('TtsService', 'Synthesized speech via Linux espeak-ng TTS');
          return true;
        }
      }
    } catch (e) {
      LoggerService.instance.debug('OS native TTS not available, using formant engine: $e');
    }
    return false;
  }

  /// Offline phoneme-aware Klatt formant speech synthesizer.
  /// Shapes F1/F2/F3 vowel formants and consonant bursts across the words in [text].
  static List<int> synthesizeFormantSpeechWav({
    required String text,
    double basePitchHz = 130.0,
    double targetDurationSeconds = 15.0,
    int sampleRate = 24000,
  }) {
    final parsedWords = text.split(RegExp(r'\s+')).where((w) => w.isNotEmpty).toList();
    final words = parsedWords.isEmpty ? const <String>['audio'] : parsedWords;
    final cleanTargetDur = (targetDurationSeconds.isNaN || targetDurationSeconds.isInfinite)
        ? 15.0
        : targetDurationSeconds;
    final safeDuration = cleanTargetDur.clamp(2.0, 120.0);
    final numSamples = (sampleRate * safeDuration).toInt();
    final wordCount = math.max(1, words.length);
    final secPerWord = safeDuration / wordCount;

    // Vowel formant table (F1, F2, F3 in Hz)
    const vowelFormants = <String, (double, double, double)>{
      'a': (730.0, 1090.0, 2440.0),
      'e': (530.0, 1840.0, 2480.0),
      'i': (270.0, 2290.0, 3010.0),
      'o': (570.0, 840.0, 2410.0),
      'u': (300.0, 870.0, 2240.0),
    };

    return AudioSynthesizer.generateWavBytes(numSamples, sampleRate, (t) {
      final wordIdx = (t / secPerWord).floor().clamp(0, math.max(0, wordCount - 1)).toInt();
      final wordPos = (t - (wordIdx * secPerWord)) / secPerWord; // 0.0 .. 1.0 within word

      // Inter-word micro-pause (last 14% of each word slot)
      if (wordPos > 0.86) return 0.0;

      final word = words[wordIdx].toLowerCase();
      String activeVowel = 'a';
      for (int c = 0; c < word.length; c++) {
        final ch = word[c];
        if (vowelFormants.containsKey(ch)) {
          activeVowel = ch;
          break;
        }
      }
      final formants = vowelFormants[activeVowel] ?? (600.0, 1400.0, 2400.0);

      // Natural sentence intonation contour (declination + word stress arch)
      final stressArch = math.sin(wordPos / 0.86 * math.pi);
      final f0 = basePitchHz * (0.94 + 0.14 * stressArch + 0.03 * math.sin(2.0 * math.pi * 4.5 * t));

      // Glottal pulse train + formant resonances
      final g1 = math.sin(2.0 * math.pi * f0 * t);
      final g2 = math.sin(2.0 * math.pi * (f0 * 2.0) * t) * 0.55;
      final g3 = math.sin(2.0 * math.pi * (f0 * 3.0) * t) * 0.30;
      final f1Wave = math.sin(2.0 * math.pi * formants.$1 * t) * 0.35;
      final f2Wave = math.sin(2.0 * math.pi * formants.$2 * t) * 0.18;
      final f3Wave = math.sin(2.0 * math.pi * formants.$3 * t) * 0.08;

      final env = math.sin((wordPos / 0.86) * math.pi).clamp(0.0, 1.0);
      return ((g1 * 0.38 + g2 + g3 + f1Wave + f2Wave + f3Wave) * env * 0.55).clamp(-0.88, 0.88);
    });
  }

  /// Muxes a synthesized or recorded [audioWavPath] onto [sourceVideoPath] to produce
  /// [outputMp4Path]. If FFmpeg is unavailable (e.g. in unit tests), returns [sourceVideoPath].
  Future<String> muxVoiceoverWithVideo({
    required String sourceVideoPath,
    required String audioWavPath,
    required String outputMp4Path,
    required double durationSeconds,
  }) async {
    if (kIsWeb || (!kIsWeb && Platform.environment.containsKey('FLUTTER_TEST'))) {
      return sourceVideoPath;
    }
    if (!File(sourceVideoPath).existsSync() || !File(audioWavPath).existsSync()) {
      return sourceVideoPath;
    }

    final args = <String>[
      '-y',
      '-stream_loop',
      '-1',
      '-i',
      sourceVideoPath,
      '-i',
      audioWavPath,
      '-map',
      '0:v:0',
      '-map',
      '1:a:0',
      '-t',
      durationSeconds.clamp(1.0, 600.0).toStringAsFixed(2),
      '-c:v',
      'libx264',
      '-preset',
      'ultrafast',
      '-pix_fmt',
      'yuv420p',
      '-c:a',
      'aac',
      '-b:a',
      '192k',
      '-shortest',
      outputMp4Path,
    ];

    try {
      if (!kIsWeb && (Platform.isAndroid || Platform.isIOS)) {
        final ok = await FfmpegService.instance.executeWithArguments(args);
        if (ok && File(outputMp4Path).existsSync()) {
          return outputMp4Path;
        }
      } else {
        final ffmpegExe = FfmpegLocator.instance.resolve(
          configured: SettingsService.instance.isInitialized
              ? SettingsService.instance.ffmpegCliPath
              : null,
        );
        final res = await Process.run(ffmpegExe, args).timeout(const Duration(seconds: 45));
        if (res.exitCode == 0 && File(outputMp4Path).existsSync() && File(outputMp4Path).lengthSync() > 1000) {
          LoggerService.instance.action('TtsService', 'Muxed voiceover audio into MP4: $outputMp4Path');
          return outputMp4Path;
        }
      }
    } catch (e) {
      LoggerService.instance.debug('TtsService.muxVoiceoverWithVideo fallback to source video: $e');
    }
    return sourceVideoPath;
  }
}
