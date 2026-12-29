// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'content_tools_catalog.dart';

/// Extended story, viral auto-edit, SEO, and podcast creator tools (8 tools, 2 per category),
/// bringing [ContentToolsCatalog.allTools] from 16 to 24 (6 per category).
const List<ContentToolDefinition> kM28ExtendedContentTools =
    <ContentToolDefinition>[
      // --- CREATION (+2 -> 6 total) ---
      ContentToolDefinition(
        id: 'horror_story_studio',
        title: 'Horror & Faceless Story Studio',
        description:
            'Generate SKILL.md-driven storyboard beats, puppet rigs, camera moves, and suspense audio cues.',
        category: ContentToolCategory.creation,
        offlineCapable: true,
        icon: Icons.auto_stories_outlined,
        inputPlaceholder: 'Story title, premise, genre, and scene count',
        defaultSampleInput: 'The Midnight Attic · Horror · 6 scenes',
        estimatedSeconds: 12,
        pipelineStages: <String>[
          'Load Apache-2.0 genre SKILL.md ruleset and resolve scene tension arc',
          'Synthesize deterministic room/set, puppet rig, and camera choreography per beat',
          'Attach ambience/SFX cues, -14 LUFS VO pacing, and ASS caption hooks',
        ],
      ),
      ContentToolDefinition(
        id: 'url_pdf_to_video',
        title: 'URL & PDF-to-Video',
        description:
            'Convert local PDFs, docs, or pasted web articles into narrated, captioned vertical videos.',
        category: ContentToolCategory.creation,
        offlineCapable: true,
        icon: Icons.picture_as_pdf_outlined,
        inputPlaceholder: 'Local PDF path, Markdown file, or article URL',
        defaultSampleInput: 'docs/creator_launch_brief.pdf (9:16, 60s)',
        estimatedSeconds: 11,
        pipelineStages: <String>[
          'Extract clean headings, key facts, and citations from source document',
          'Distill script into hook-led narration beats with B-roll visual prompts',
          'Build Rational64 multi-track timeline ready for instant caption styling',
        ],
      ),

      // --- EDITING (+2 -> 6 total) ---
      ContentToolDefinition(
        id: 'viral_auto_edit_iris',
        title: '1-Click Viral Auto-Edit',
        description:
            'Apply silence trimming, dynamic zoom punches, emoji pops, and SFX risers in one pass.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.bolt_rounded,
        inputPlaceholder: 'Raw talking-head clip or active timeline ID',
        defaultSampleInput: 'raw_creator_take_03.mp4 (High-Energy Shorts)',
        estimatedSeconds: 9,
        pipelineStages: <String>[
          'Cut pauses >320ms and align remaining speech to beat-grid cadence',
          'Insert 1.08x-1.15x dynamic zoom punches at hook and emphasis words',
          'Layer kinetic captions, CLDR emoji callouts, and ducked transition SFX',
        ],
      ),
      ContentToolDefinition(
        id: 'eye_contact_retake_cutter',
        title: 'Eye-Contact & Retake Cutter',
        description:
            'Detect stumbled retakes and gaze drift to keep the sharpest studio-ready take automatically.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.visibility_outlined,
        inputPlaceholder: 'Multi-take clip path and retake sensitivity',
        defaultSampleInput: 'script_read_multi_take.mov (strict dedupe)',
        estimatedSeconds: 10,
        pipelineStages: <String>[
          'Cluster repeated sentences and score each take by clarity and pacing',
          'Measure eye-gaze stability and keep highest-engagement take segments',
          'Generate non-destructive EDL with 40ms audio crossfades at every join',
        ],
      ),

      // --- GROWTH (+2 -> 6 total) ---
      ContentToolDefinition(
        id: 'seo_title_hashtags_chapters',
        title: 'SEO Title, Hashtags & Chapters',
        description:
            'Produce ranked video titles, searchable description blocks, hashtags, and exact chapters.',
        category: ContentToolCategory.growth,
        offlineCapable: true,
        icon: Icons.trending_up_rounded,
        inputPlaceholder: 'Topic, target keyword, or transcript summary',
        defaultSampleInput: 'Faceless horror storytelling workflow for YouTube',
        estimatedSeconds: 4,
        pipelineStages: <String>[
          'Score keyword intent and compose 5 high-CTR title candidates (<60 chars)',
          'Generate tiered hashtag set covering broad, niche, and format tags',
          'Build timestamped YouTube chapter block snapped to Rational64 markers',
        ],
      ),
      ContentToolDefinition(
        id: 'subtitle_translator_118',
        title: '118-Lang Subtitle Translator',
        description:
            'Translate SRT/VTT/ASS captions across 118 languages with RTL layout and timing parity.',
        category: ContentToolCategory.growth,
        offlineCapable: true,
        icon: Icons.translate_rounded,
        inputPlaceholder: 'Source SRT/VTT path and target ISO locales',
        defaultSampleInput: 'captions_en.srt -> hi, ar, es, fr, de, ja',
        estimatedSeconds: 6,
        pipelineStages: <String>[
          'Preserve cue start/end timestamps and speaker labels across locales',
          'Apply RTL bidi markers automatically for Arabic, Hebrew, and Urdu tracks',
          'Export multi-language SRT/VTT sidecars verified for line-length safety',
        ],
      ),

      // --- DISTRIBUTION (+2 -> 6 total) ---
      ContentToolDefinition(
        id: 'podcast_audiogram_studio',
        title: 'Podcast Audiogram Studio',
        description:
            'Turn audio episodes into reactive waveform videos with speaker badges and synced captions.',
        category: ContentToolCategory.distribution,
        offlineCapable: true,
        icon: Icons.podcasts_rounded,
        inputPlaceholder: 'Podcast WAV/MP3 path and highlight time range',
        defaultSampleInput: 'episode_18_highlight.wav (01:20 - 02:15)',
        estimatedSeconds: 8,
        pipelineStages: <String>[
          'Extract FFT amplitude bands and RMS envelope at 60fps preview cadence',
          'Compose reactive waveform ring, cover art frame, and speaker pill',
          'Burn frame-accurate karaoke captions for 9:16, 1:1, and 16:9 exports',
        ],
      ),
      ContentToolDefinition(
        id: 'teleprompter_voice_studio',
        title: 'Teleprompter & Voice Studio',
        description:
            'Voice-tracked scrolling teleprompter paired with local narration check and retake markers.',
        category: ContentToolCategory.distribution,
        offlineCapable: true,
        icon: Icons.record_voice_over_outlined,
        inputPlaceholder: 'Paste script and choose target WPM pace',
        defaultSampleInput: '60s hook script · 150 WPM · Mirror OFF',
        estimatedSeconds: 5,
        pipelineStages: <String>[
          'Segment script into breath-friendly lines with bold emphasis markers',
          'Sync scroll velocity to target WPM with pause-friendly voice gating',
          'Drop instant retake timeline markers for zero-friction post editing',
        ],
      ),
    ];
