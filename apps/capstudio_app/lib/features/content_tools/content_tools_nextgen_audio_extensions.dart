// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'content_tools_catalog.dart';

/// Post-2027 Zero-GPL Neural Audio & Realtime Speech tools extending
/// [ContentToolsCatalog.allTools] from 77 to 79 unique offline-capable utilities.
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
    ];
