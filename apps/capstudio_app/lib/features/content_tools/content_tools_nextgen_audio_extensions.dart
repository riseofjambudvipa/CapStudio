// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'content_tools_catalog.dart';

/// Post-2027 Zero-GPL Neural Audio & Realtime Speech tools extending
/// [ContentToolsCatalog.allTools] with offline-capable audio & live captioning utilities.
const List<ContentToolDefinition> kNextGenAudioContentTools =
    <ContentToolDefinition>[
      ContentToolDefinition(
        id: 'neural_stem_separator_4stem',
        title: 'Neural 4-Stem Audio Separator (HTDemucs)',
        description:
            'Separate vocals, drums, bass, and harmonic stems offline with MIT HTDemucs INT8, exact sample-conserving remixing, and 0-LSB unity bypass.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.multitrack_audio_rounded,
        inputPlaceholder: 'model=htdemucs_ft_int8; vocals=1.0; drums=0.8; bass=1.0',
        defaultSampleInput:
            'model=htdemucs_ft_int8; vocals=1.0; drums=0.8; bass=1.0; other=1.0',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Verify MIT HTDemucs license firewall and <=128 MiB mobile RAM budget',
          'Separate mono/stereo PCM into sample-conserving vocals/drums/bass/other stems',
          'Apply per-stem mute/solo/gain remix with 0-LSB unity bypass check',
        ],
      ),
      ContentToolDefinition(
        id: 'realtime_speech_voxtral',
        title: 'Realtime Sub-200ms Speech Stream (Voxtral)',
        description:
            'Transcribe live narration under 200 ms latency offline via Apache-2.0 Voxtral Mini 4B Realtime INT8 with multilingual VAD endpointing.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.record_voice_over_rounded,
        inputPlaceholder: 'model=voxtral_mini_4b_realtime; chunk_ms=80; lang=en',
        defaultSampleInput:
            'model=voxtral_mini_4b_realtime; chunk_ms=80; lang=hi; chunks=4',
        estimatedSeconds: 1,
        pipelineStages: <String>[
          'Verify Apache-2.0 Voxtral license firewall and streaming SHA-256 integrity',
          'Run energy/ZCR VAD on 80 ms audio chunks within <200 ms latency budget',
          'Emit partial and endpoint-finalized multilingual caption deltas',
        ],
      ),
      ContentToolDefinition(
        id: 'realtime_speech_live_captions',
        title: 'Realtime Speech Live Captions (<200ms)',
        description:
            'Generate word-timed SRT and WebVTT live captions under 200 ms offline via Apache-2.0 Voxtral Mini 4B Realtime INT8 with 0-LSB silence bypass.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.closed_caption_rounded,
        inputPlaceholder: 'model=voxtral-mini-4b-realtime-int8; format=srt; lang=en',
        defaultSampleInput:
            'model=voxtral-mini-4b-realtime-int8; chunk_ms=80; format=web_vtt; lang=hi',
        estimatedSeconds: 1,
        pipelineStages: <String>[
          'Verify Apache-2.0/MIT license firewall and <=128 MiB mobile RAM budget',
          'Stream 80 ms VAD chunks with sub-200 ms latency and 0-LSB silence bypass',
          'Wrap and format word-timed SRT/WebVTT cues for live timeline caption tracks',
        ],
      ),
      ContentToolDefinition(
        id: 'neural_stem_six_remix',
        title: '6-Stem Neural Remix & Vocal Duck',
        description:
            'Separate vocals, drums, bass, guitar, piano, and other offline via MIT HTDemucs-6s INT8 with dialogue-priority instrumental ducking and 0-LSB bypass.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.equalizer_rounded,
        inputPlaceholder: 'model=htdemucs-6s-int8; guitar=0.7; vocal_duck_db=9.0',
        defaultSampleInput:
            'model=htdemucs-6s-int8; vocals=1.0; guitar=0.7; piano=0.8; vocal_duck_db=9.0',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Verify MIT HTDemucs-6s license firewall and <=128 MiB mobile RAM budget',
          'Separate mono PCM into 6 sample-conserving stems (vocals/drums/bass/guitar/piano/other)',
          'Apply per-stem solo/gain remix and vocal-priority instrumental ducking with 0-LSB bypass',
        ],
      ),
      ContentToolDefinition(
        id: 'realtime_diarized_fts_index',
        title: 'Realtime Diarized Speech-to-FTS5 Index',
        description:
            'Stream <200ms multi-speaker diarized speech turns directly into SQLite FTS5 transcript segments and speaker-tagged WebVTT (Voxtral Mini 4B Realtime Apache-2.0, <=128 MiB RAM, 0-LSB silence bypass).',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.spatial_audio_off_rounded,
        inputPlaceholder: 'speakers=3; chunk_ms=80; lang=hi; chunks=8',
        defaultSampleInput:
            'model=voxtral-mini-4b-realtime-int8; speakers=3; chunk_ms=80; lang=hi',
        estimatedSeconds: 1,
        pipelineStages: <String>[
          'Verify Apache-2.0 Voxtral/MIT Whisper allowlist and <=128 MiB mobile RAM cap',
          'Stream 80 ms VAD chunks with multi-speaker turn clustering under <200 ms SLA',
          'Emit FTS5-ready transcript records and speaker-tagged WebVTT with 0-LSB bypass',
        ],
      ),
    ];
