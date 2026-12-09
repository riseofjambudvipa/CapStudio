import '../../../../core/audio/audio_service.dart';
import '../../../../core/database/schemas/project.dart';

/// Helper to handle polyphonic sound effect cross-checks and playback
/// during video scrubbing and timeline playback.
class EditorSfxPlaybackHelper {
  double _lastSfxCheckTime = 0.0;
  final Set<String> _playedSfxWordIds = {};

  /// Resets sound effect playback tracking state (e.g. on manual seek).
  void reset() {
    _lastSfxCheckTime = 0.0;
    _playedSfxWordIds.clear();
  }

  /// Polyphonic Sound Effect Cross-check and Trigger.
  ///
  /// Checks whether any words between [_lastSfxCheckTime] and [currentTime]
  /// have sound effects attached, and triggers playback via [AudioService].
  void checkAndPlayWordSfx({
    required double currentTime,
    required Project? project,
    required bool isPlaying,
  }) {
    if (project == null || !isPlaying) return;

    // Reset check boundaries if user seeks backwards or jumps significantly
    if (currentTime < _lastSfxCheckTime || (currentTime - _lastSfxCheckTime).abs() > 0.5) {
      _lastSfxCheckTime = currentTime;
      _playedSfxWordIds.clear();
      return;
    }

    // Verify words are sorted by start time
    bool isSorted = true;
    for (int i = 0; i < project.words.length - 1; i++) {
      if ((project.words[i].start ?? 0.0) > (project.words[i + 1].start ?? 0.0)) {
        isSorted = false;
        break;
      }
    }

    if (!isSorted) {
      for (final word in project.words) {
        final start = word.start ?? 0.0;
        if (start >= _lastSfxCheckTime && start <= currentTime) {
          final sfx = word.soundEffect;
          if (sfx != null && sfx.isNotEmpty && word.wordId != null) {
            if (!_playedSfxWordIds.contains(word.wordId)) {
              _playedSfxWordIds.add(word.wordId!);
              final sfxData = SfxData.parse(sfx, fallbackVolume: word.soundVolume ?? 100);
              if (sfxData.chunk != null) {
                AudioService.instance.playSfx(sfxData.chunk!.name, sfxData.chunk!.volume / 100.0);
              }
              if (sfxData.word != null) {
                AudioService.instance.playSfx(sfxData.word!.name, sfxData.word!.volume / 100.0);
              }
            }
          }
        }
      }
      _lastSfxCheckTime = currentTime;
      return;
    }

    // Binary search for the first word starting at or after _lastSfxCheckTime
    int low = 0;
    int high = project.words.length - 1;
    int startIndex = project.words.length;

    while (low <= high) {
      final mid = (low + high) >> 1;
      final wordStart = project.words[mid].start ?? 0.0;
      if (wordStart >= _lastSfxCheckTime) {
        startIndex = mid;
        high = mid - 1;
      } else {
        low = mid + 1;
      }
    }

    for (int i = startIndex; i < project.words.length; i++) {
      final word = project.words[i];
      final start = word.start ?? 0.0;
      if (start > currentTime) break; // Words are sorted by time; stop early
      final sfx = word.soundEffect;
      if (sfx != null && sfx.isNotEmpty && word.wordId != null) {
        if (!_playedSfxWordIds.contains(word.wordId)) {
          _playedSfxWordIds.add(word.wordId!);
          final sfxData = SfxData.parse(sfx, fallbackVolume: word.soundVolume ?? 100);
          if (sfxData.chunk != null) {
            AudioService.instance.playSfx(sfxData.chunk!.name, sfxData.chunk!.volume / 100.0);
          }
          if (sfxData.word != null) {
            AudioService.instance.playSfx(sfxData.word!.name, sfxData.word!.volume / 100.0);
          }
        }
      }
    }
    _lastSfxCheckTime = currentTime;
  }
}
