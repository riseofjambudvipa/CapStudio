# FFmpeg Export Engine, ASS Filtergraphs & GPU Hardware Acceleration

## 1. Full-Window `ExportProjectStudioScreen` (`export_dialog_helper.dart`)

Clicking **Export** in the Editor opens `ExportProjectStudioScreen`, a full-window `Scaffold` route covering the entire window (matching the Dashboard → Editor navigation flow):
- **Top Header Bar**: Features a prominent **`<- Back to Editor`** button that pops directly back to the Editor, live project badges (`Resolution`, `Duration`, `Word Count`), and a 1-click **Batch Export (`9:16 / 16:9 / 1:1`)** launcher.
- **Responsive 2-Column Studio Grid (`ExportPanel`)**: On wide screens (`>= 900px`), displays Video Burn-In & Auto-Reframe on the left and Studio Sound Mastering, Subtitle Sidecar Formats (`.SRT`, `.ASS`, `.VTT`, `.TXT`, `.CSV`, `.JSON`), and `.capstudio` Project Bundles on the right.

## 2. Hardware GPU Export Encoder Pipeline (`ffmpeg_execution.dart` & `ffmpeg_desktop_execution.dart`)

CapStudio decouples **GPU Export Encoding** (`settings.gpuEncoder`) from the **NVIDIA CUDA Transcription** toggle (`settings.useGpu`):
- Whenever `settings.useGpu` is enabled **OR** a specific `settings.gpuEncoder` (`h264_nvenc`, `h264_videotoolbox`, `h264_amf`, `h264_qsv`, `h264_mediacodec`) is selected in `Settings -> General`, FFmpeg uses hardware-accelerated encoding.
- **Automatic CPU Fallback**: If a hardware encoder fails at runtime (e.g., unsupported driver or resolution ceiling), `FfmpegExecutor` automatically deletes the `.partial` staging file and retries seamlessly with multi-threaded CPU `libx264` (`-preset ultrafast -crf 23 -pix_fmt yuv420p`).
