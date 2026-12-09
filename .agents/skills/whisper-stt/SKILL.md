---
name: whisper-stt
description: >-
  Deep integration guide for Whisper speech recognition in CapStudio: GGML models,
  quantized inference, native C++ FFI bindings, Web Transformers.js fallback, word timestamps,
  VAD, and language detection.
---

# Whisper Speech-to-Text Integration in CapStudio

CapStudio delivers a 100% offline, local-first speech-to-text pipeline licensed under GNU GPL v3.0 (`GPL-3.0-only`). User audio is processed entirely on-device, preserving total privacy without external telemetry or cloud latency.

## Architecture Overview

CapStudio routes transcription through one of four platform-tailored execution paths based on runtime availability, OS capabilities, and hardware probes:

```
                          ┌─────────────────────────┐
                          │    TranscribeRequest    │
                          └────────────┬────────────┘
                                       │
                      Platform & Environment Resolution
           ┌───────────────────────────┼───────────────────────────┐
           ▼                           ▼                           ▼
      [Native Web]             [Native Mobile]             [Desktop OS]
 ┌───────────────────┐       ┌───────────────────┐                 │
 │   WebWasmBridge   │       │WhisperMobileServ. │      WhisperFfiService
 │(web/whisper_web.js │       │(iOS XCFramework / │      available on host?
 │ Transformers.js)   │       │ Android JNI lib)  │          /         \
 └─────────┬─────────┘       └─────────┬─────────┘       [Yes]        [No/Fail]
           │                           │                   │              │
           │                           │           ┌───────▼──────┐ ┌─────▼──────┐
           │                           │           │WhisperFfiServ│ │Subprocess  │
           │                           │           │ (Dynamic FFI)│ │whisper-cli │
           │                           │           └───────┬──────┘ └─────┬──────┘
           │                           │                   │              │
           └───────────────────────────┴───────────────────┴──────────────┘
                                       │
                                       ▼
                          ┌─────────────────────────┐
                          │   Word-Level Alignment  │
                          │   Timestamps & VAD JSON │
                          └─────────────────────────┘
```

## Key Components

1. **[`WhisperService`](../../../lib/core/whisper/whisper_service.dart)** (`lib/core/whisper/whisper_service.dart`)
   - Central singleton facade accessed via `WhisperService.instance`.
   - **Public Methods**:
     - `cancelActiveTranscription()`: Kills active background native FFI worker tokens and OS subprocesses immediately.
     - `extractAudio(videoPath, tempDir, {ffmpegCliPath})`: Extracts 16 kHz 16-bit mono PCM WAV using bundled FFmpeg or mobile platform runtime.
     - `transcribe(...)`: Orchestrates FFI, Web, Mobile, or CLI execution pipelines with granular progress reporting.
     - `parseTranscriptionJson(jsonString, expectedDuration)`: Normalizes token timestamps, confidence scores, and hardware clock drift.
     - `sanitizeLanguage(lang)`: Cleans language ISO codes (strips irregular characters, returns `'auto'` if invalid or null).
     - `isGpuFailure(stderr)`: Identifies GPU runtime or driver initialization failures (CUDA, Vulkan, OpenCL, GGML backend, OOM).
   - **Properties & Getters**: `whisperCliPath` (via [`WhisperLocator`](../../../lib/core/whisper/whisper_locator.dart)), `ffmpegCliPath` (via [`FfmpegLocator`](../../../lib/core/ffmpeg/ffmpeg_locator.dart)), `modelPath`.
   - **Configuration Hooks**: `configureCli(path)`, `configureFfmpeg(path)`, `configureModel(path)`.

2. **[`WhisperFfiService`](../../../lib/core/whisper/whisper_ffi_service.dart)** (`lib/core/whisper/whisper_ffi_service.dart`)
   - Direct interop with native shared libraries: `whisper.dll` (Windows), `libwhisper.dylib` (macOS), `libwhisper.so` (Linux).
   - Offloads audio parsing and heavy `whisper_full` execution to a background Dart isolate via `Isolate.run()` to prevent UI stutter.
   - **Audio Normalization & Streaming WAV Support**: `_readWavPcm()` (Desktop FFI), `read_wav_file()` (`whisper_jni.cpp` on Android), and `readWavFile()` (`WhisperBridge.swift` on iOS) parse RIFF/WAVE chunks, resolve streaming WAV headers (`dataSize == 0xFFFFFFFF` or `0`) from actual file size up to 1 GB (~8.9 hours), and convert 16-bit signed integer samples to `Float32List` normalized in `[-1.0, 1.0]`.

3. **WhisperFfiCancellationToken** (in [whisper_ffi_service.dart](../../../lib/core/whisper/whisper_ffi_service.dart) & stub in [whisper_ffi_stub.dart](../../../lib/core/whisper/whisper_ffi_stub.dart))
   - Allocates an atomic `Pointer<Int8>` in native heap via `calloc<Int8>()`.
   - **Cross-Isolate Safety**: Native pointers cross isolate boundaries by raw memory integer address (`token.address`), allowing `abort_callback` to poll cancellation flags without locking overhead.
   - Throws `TranscriptionCancelledException` on cancellation request.

4. **[`WhisperFfiBindings`](../../../lib/core/whisper/whisper_ffi_bindings.dart)** (`lib/core/whisper/whisper_ffi_bindings.dart`)
   - Native C ABI structs: [`WhisperContext`](../../../lib/core/whisper/whisper_ffi_bindings.dart#L7), [`WhisperContextParams`](../../../lib/core/whisper/whisper_ffi_bindings.dart#L10), [`WhisperFullParams`](../../../lib/core/whisper/whisper_ffi_bindings.dart#L51), [`WhisperVadParams`](../../../lib/core/whisper/whisper_ffi_bindings.dart#L33), [`WhisperTokenData`](../../../lib/core/whisper/whisper_ffi_bindings.dart#L226).
   - Native entry points: `whisper_init_from_file_with_params`, `whisper_full`, `whisper_free`, `whisper_full_n_segments`, `whisper_full_get_segment_text`, `whisper_full_get_token_text`, `whisper_full_get_token_data`, `whisper_full_lang_id`, `whisper_lang_str`.

5. **[`WhisperMobileService`](../../../lib/core/whisper/whisper_mobile_service.dart)** (`lib/core/whisper/whisper_mobile_service.dart`)
   - Bridges iOS XCFramework (`whisper.xcframework`) and Android NDK JNI shared libraries (`libwhisper.so`).

6. **[`WhisperLocator`](../../../lib/core/whisper/whisper_locator.dart)** (`lib/core/whisper/whisper_locator.dart`)
   - Discovers standalone `whisper-cli` binaries across dev directories, app support folders, and system paths.

7. **[`WhisperFfiStub`](../../../lib/core/whisper/whisper_ffi_stub.dart)** (`lib/core/whisper/whisper_ffi_stub.dart`)
   - Zero-dependency compilation stub for web environments where `dart:ffi` is unavailable.

## Supported Models & Quality Modes

Models are defined in [`whisper_model.dart`](../../../lib/core/whisper/whisper_model.dart) via `kWhisperModels`:

| Model Name | Display Name | Size | Speed (1-10) | Accuracy (1-10) | Description |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `tiny` | Tiny (Multilingual) | 75 MB | 9 | 3 | Fastest multilingual model, minimal memory footprint |
| `base` | Base (Multilingual) | 142 MB | 7 | 5 | Fast general-purpose multilingual transcription |
| `small` | Small (Multilingual) | 466 MB | 4 | 7 | Balanced daily driver for non-English creators |
| `medium` | Medium (Multilingual) | 1530 MB | 2 | 9 | High accuracy studio transcription, demanding on CPU/RAM |
| `large-v3-turbo` | Large v3 Turbo (Multilingual) | 1540 MB | 3 | 10 | SOTA accuracy with optimized decoder steps |

### Hardware Presets (`QualityMode`)
CapStudio determines appropriate models dynamically via `QualityMode.getRecommended(SystemHardwareInfo info)`:
- `QualityMode.fast`: Maps to `tiny` (75 MB; requires 1 GB+ RAM). Best for rapid preview drafts.
- `QualityMode.standard`: Maps to `base` (142 MB; requires 2 GB+ RAM). Default daily driver.
- `QualityMode.balanced`: Maps to `small` (466 MB; requires 2.5 GB+ RAM). High accuracy multilingual work.
- `QualityMode.high`: Maps to `medium` (1530 MB; requires 6 GB+ RAM). Professional studio subtitles.
- `QualityMode.professional`: Maps to `large-v3-turbo` (1540 MB; requires 10 GB+ RAM). Max accuracy and turbo decoder speed.

**Model Artifacts**:
- Download Source: `https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-{name}.bin`
- Binary Format: Standard GGML 16-bit float binary format.

## Language Support

CapStudio includes 102 ISO-639-1 language definitions in `kWhisperLanguages` ([`whisper_languages.dart`](../../../lib/core/whisper/whisper_languages.dart)).
- **Automatic Detection**: Set `language='auto'` to activate Whisper's built-in language identification classifier.
- **Representative Codes**: `en` (English), `es` (Spanish), `fr` (French), `de` (German), `it` (Italian), `pt` (Portuguese), `hi` (Hindi), `ja` (Japanese), `zh` (Chinese), `ko` (Korean), `ar` (Arabic), `ru` (Russian), `nl` (Dutch), `pl` (Polish), `tr` (Turkish), `uk` (Ukrainian), `vi` (Vietnamese), `id` (Indonesian), `th` (Thai), `sv` (Swedish), `he` (Hebrew), `el` (Greek).

## Web Transcription Fallback

When compiling for Flutter Web (`kIsWeb`):
- Native C++ GGML binaries and `dart:ffi` are excluded from the deployment bundle, saving ~75+ MB bandwidth.
- Background worker execution runs in `web/whisper_web.js` using `@xenova/transformers` with ONNX quantized weights (`whisper-tiny.en` or `whisper-base`).
- Audio is extracted and resampled via the browser `AudioContext` without blocking the main browser thread.
- Offline browser vendors bundle `web/vendor/transformers.min.js`.

## Timestamp Processing & Hardware Clock Drift

`WhisperService.parseTranscriptionJson()` standardizes timing across all platforms:
- **Centisecond vs. Millisecond Heuristic**: Detects whether offsets represent milliseconds or seconds using duration heuristics (`avgWordDuration` and `expectedDuration`).
- **Dynamic Time Warping (DTW)**: Reads token-level `t_dtw` alignments from `WhisperTokenData` when available for precise word bounds.
- **Hardware Clock Drift Correction**: Compensates for audio/video clock mismatch on long media (>1000s) by matching ratios:
  - `48000 / 44100` (~1.08843) or `44100 / 48000` (~0.91875) sample rate mismatch.
  - `25 / 24` (~1.04166) or `24 / 25` (~0.96000) PAL/Film framerate conversion drift.

## GPU Failure Detection & Auto-Recovery

During CLI subprocess fallback execution:
- `isGpuFailure(stderr)` inspects output for `cuda`, `vulkan`, `opencl`, `ggml_backend`, `failed to initialize gpu`, `clcreatecontext`, `clgetplatformids`, and `out of memory`.
- When GPU initialization fails, `WhisperService` transparently appends `-ng` (no-GPU) to re-execute transcription via CPU SIMD instructions without crashing the app.

## Development Rules

- **Audio Format Guarantee**: Whisper strictly accepts 16,000 Hz, 16-bit, mono PCM audio.
  ```bash
  ffmpeg -y -i input.mp4 -vn -ac 1 -ar 16000 -acodec pcm_s16le output.wav
  ```
- **Token Passing**: Always pass a `WhisperFfiCancellationToken` to avoid orphan threads when users cancel operations.
- **Memory Safety**: Always invoke `whisper_free(ctx)` in native dispose routines to prevent native heap memory leaks.
- **License Compliance**: CapStudio is licensed under GNU GPL v3.0 (`GPL-3.0-only`). Ensure all native binary linkages comply with copyleft provisions.
