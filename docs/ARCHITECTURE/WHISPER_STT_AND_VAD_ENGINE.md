# Whisper Speech-to-Text (STT) & Voice Activity Detection (VAD)

## 1. Cross-Platform Neural Inference (`lib/core/whisper/`)

1. **Desktop (`Windows`, `macOS`, `Linux`)**:
   - In-process Dart FFI binding (`WhisperFfiService`) running inside a background isolate with real-time progress streaming and atomic cancellation.
   - Automatic CLI fallback (`WhisperService`) with CPU feature detection (`AVX2` vs `No-AVX` vs `ARM64`).
2. **Mobile (`Android`, `iOS`)**:
   - Android JNI (`libwhisper.so` compiled from `android/app/src/main/cpp/whisper_jni.cpp` with ARM NEON).
   - iOS/macOS Swift bridge (`ios/Runner/WhisperBridge.swift` with Apple Metal acceleration).
3. **Web (`Browser PWA`)**:
   - Client-side WebAssembly (`web/whisper_web.js` via `transformers.js` + `OfflineAudioContext` 16 kHz mono resampling).

## 2. Inline Captions STT Studio (`WordPanel`)

Rather than occupying a separate sidebar tab, **STT (`Speech-to-Text & Retranscribe`)** is integrated directly into the Captions panel (`WordPanel`) header bar **immediately to the left of the `Find & Replace` button**:
- Clicking the **`STT`** pill button (or clicking `AUTO-TRANSCRIBE AUDIO (STT)` in `EmptyCaptionsView`) opens the `SPEECH-TO-TEXT (STT) STUDIO` dialog containing `TranscriptionPanel` and a 1-click `Import SRT/VTT` button.
- Users can also configure `Auto-Apply Magic Emojis` and `Auto-Apply Magic Sound Effects (SFX)` in `Settings -> Transcription` (`TranscriptionSettingsSection`), which automatically enrich newly imported videos in `DashboardController.importVideo`.
