# Audio DSP, Mastering & Studio SFX Library

## 1. 53 Studio Sound Effects (`AudioService` & `AudioSynthesizer`)

CapStudio includes **44 procedural `.wav` sound effects** plus **9 studio `.mp3` clips** (`blip.mp3`, `bubble.mp3`, `chime.mp3`, `click.mp3`, `pop.mp3`, `shutter.mp3`, `swoosh.mp3`, `tap.mp3`, `type.mp3`) in `assets/sfx/`, with deterministic procedural WAV synthesis fallback in `AudioSynthesizer` (`lib/core/audio/audio_synthesizer.dart`):
- **Transitions (8)**: `whoosh_fast`, `whoosh_slow`, `whoosh`, `swipe_left`, `swipe_right`, `sweep_up`, `sweep_down`, `sweep`.
- **Impacts (6)**: `pop`, `pop_deep`, `boom`, `thud`, `punch`, `stamp`.
- **Notifications (6)**: `bell`, `chime`, `blip`, `ding`, `ping`, `drop`.
- **Playful (6)**: `boing`, `bounce`, `squeak`, `coin`, `sparkle`, `glitch`.
- **Cinematic (6)**: `rise`, `tension`, `drop_bass`, `reverse`, `echo`, `tape_stop`.
- **Viral & Game (6)**: `level_up`, `fail`, `correct`, `wrong`, `power_up`, `game_over`.
- **Studio & Sci-Fi (6)**: `swish_futuristic`, `sparkle_magical`, `cymbal_swell`, `laser_shot`, `heavy_impact`, `synth_chime`.
- **Built-in Aliases**: `click -> blip`, `camera_click -> pop`, `shutter -> pop`, `whoosh_mid -> whoosh`, `bass_drop -> drop_bass`.

## 2. Studio Sound Mastering & BGM Ducking (`FfmpegAudioMixer`)

During video export, `FfmpegAudioMixer` constructs a sample-accurate FFmpeg audio filtergraph supporting:
- **AI Studio Sound / Voice Denoising**: High-pass rumble filter (`highpass=f=80`), FFT spectral denoise (`afftdn`), vocal presence EQ, and dynamic compressor.
- **EBU R128 Loudness Normalization**: Targets `-14 LUFS` for social video platforms (`TikTok`, `Reels`, `Shorts`) or `-16 LUFS` for broadcast.
- **Background Music Auto-Ducking**: Lowers background music volume automatically during active spoken word intervals.
