// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'content_tools_m28_extensions.dart';
import 'content_tools_m29_extensions.dart';
import 'content_tools_m30_extensions.dart';
import 'content_tools_m31_extensions.dart';
import 'content_tools_m32_extensions.dart';
import 'content_tools_m33_extensions.dart';
import 'content_tools_m34_m37_extensions.dart';
import 'content_tools_m38_extensions.dart';
import 'content_tools_m39_extensions.dart';
import 'content_tools_m40_extensions.dart';
import 'content_tools_nextgen_3d_lipsync_extensions.dart';
import 'content_tools_nextgen_audio_extensions.dart';
import 'content_tools_nextgen_vision_extensions.dart';

/// Functional category for the 24 CapStudio Viral Creator Content Tools.
enum ContentToolCategory {
  creation,
  editing,
  growth,
  distribution,
}

/// Immutable specification for a single CapStudio Viral Creator Content Tool.
class ContentToolDefinition {
  const ContentToolDefinition({
    required this.id,
    required this.title,
    required this.description,
    required this.category,
    required this.offlineCapable,
    required this.icon,
    required this.inputPlaceholder,
    required this.defaultSampleInput,
    required this.estimatedSeconds,
    required this.pipelineStages,
  });

  final String id;
  final String title;
  final String description;
  final ContentToolCategory category;
  final bool offlineCapable;
  final IconData icon;
  final String inputPlaceholder;
  final String defaultSampleInput;
  final int estimatedSeconds;
  final List<String> pipelineStages;

  String get capabilityBadge => offlineCapable ? 'Offline' : 'Hybrid';
}

/// Deterministic output produced by a tool dry-run execution.
class ToolDryRunResult {
  const ToolDryRunResult({
    required this.toolId,
    required this.toolTitle,
    required this.normalizedInput,
    required this.offlineExecuted,
    required this.estimatedSeconds,
    required this.steps,
    required this.outputSummary,
    required this.checksum,
  });

  final String toolId;
  final String toolTitle;
  final String normalizedInput;
  final bool offlineExecuted;
  final int estimatedSeconds;
  final List<String> steps;
  final String outputSummary;
  final String checksum;
}

/// Registry and deterministic dry-run executor for all 16 Viral Creator Tools.
class ContentToolsCatalog {
  ContentToolsCatalog._();

  /// Complete ordered catalog of all 16 Viral Creator Content Tools.
  static const List<ContentToolDefinition> allTools = <ContentToolDefinition>[
    // --- CREATION (4) ---
    ContentToolDefinition(
      id: 'faceless_video_creator',
      title: 'Faceless Video Creator',
      description:
          'Generate voiceover, stickman/B-roll scenes, and captions in one pipeline.',
      category: ContentToolCategory.creation,
      offlineCapable: true,
      icon: Icons.movie_creation_outlined,
      inputPlaceholder: 'Topic or 60-second script prompt',
      defaultSampleInput: '5 productivity habits for solo creators in 2026',
      estimatedSeconds: 18,
      pipelineStages: <String>[
        'Parse script into beat-aligned Rational64 scene blocks',
        'Synthesize local TTS narration track and peak-normalize to -14 LUFS',
        'Assemble layered motion-graphic timeline with burned-in ASS captions',
      ],
    ),
    ContentToolDefinition(
      id: 'ai_thumbnail_studio',
      title: 'AI Thumbnail Studio',
      description:
          'Compose high-CTR 16:9 and 9:16 thumbnails with contrast-checked typography.',
      category: ContentToolCategory.creation,
      offlineCapable: false,
      icon: Icons.photo_size_select_actual_outlined,
      inputPlaceholder: 'Video title and focal subject',
      defaultSampleInput: 'I Edited a Viral Short in 10 Minutes',
      estimatedSeconds: 9,
      pipelineStages: <String>[
        'Extract keyframe candidates with peak facial expression and sharpness',
        'Compute WCAG-AA foreground headline overlay and rim-light mask',
        'Export 1280x720 PNG and 1080x1920 vertical cover variants',
      ],
    ),
    ContentToolDefinition(
      id: 'script_to_storyboard',
      title: 'Script-to-Storyboard',
      description:
          'Break scripts into timed shot cards with camera notes and B-roll cues.',
      category: ContentToolCategory.creation,
      offlineCapable: true,
      icon: Icons.view_carousel_outlined,
      inputPlaceholder: 'Paste narration script or bullet outline',
      defaultSampleInput: 'Hook -> Problem -> 3-step demo -> Call to action',
      estimatedSeconds: 6,
      pipelineStages: <String>[
        'Segment script into hook, body beats, and retention resets',
        'Assign exact Rational64 duration estimates at 155 WPM pacing',
        'Emit shot list JSON with framing, motion, and overlay cues',
      ],
    ),
    ContentToolDefinition(
      id: 'brand_kit_extractor',
      title: 'Brand Kit Extractor',
      description:
          'Extract WCAG-verified colors, fonts, and lower-third presets from assets.',
      category: ContentToolCategory.creation,
      offlineCapable: true,
      icon: Icons.palette_outlined,
      inputPlaceholder: 'Logo file path or reference frame',
      defaultSampleInput: 'assets/channel_logo.png',
      estimatedSeconds: 5,
      pipelineStages: <String>[
        'Quantize dominant palette clusters from reference media',
        'Validate foreground/background contrast pairs at >= 4.5:1',
        'Write portable brand_kit.json with typography and safe-area tokens',
      ],
    ),

    // --- EDITING (4) ---
    ContentToolDefinition(
      id: 'viral_shorts_clipper',
      title: 'Viral Shorts Clipper',
      description:
          'Detect high-energy moments in long-form videos and slice vertical clips.',
      category: ContentToolCategory.editing,
      offlineCapable: true,
      icon: Icons.content_cut_rounded,
      inputPlaceholder: 'Long-form video path or timeline ID',
      defaultSampleInput: 'podcast_episode_42.mp4',
      estimatedSeconds: 14,
      pipelineStages: <String>[
        'Scan transcript and RMS audio peaks for 25-55s hook windows',
        'Rank top 5 clip candidates by speech density and topic closure',
        'Create non-destructive sub-timelines with 9:16 crop keyframes',
      ],
    ),
    ContentToolDefinition(
      id: 'silence_remover',
      title: 'Silence Remover',
      description:
          'Trim dead air and filler pauses using frame-accurate Rational64 cuts.',
      category: ContentToolCategory.editing,
      offlineCapable: true,
      icon: Icons.graphic_eq_rounded,
      inputPlaceholder: 'Audio/video track path and dB threshold',
      defaultSampleInput: 'talking_head_raw.mov (-36dB, 250ms pad)',
      estimatedSeconds: 7,
      pipelineStages: <String>[
        'Measure speech activity envelope across 20ms sliding windows',
        'Mark silence spans exceeding 350ms with 60ms crossfade padding',
        'Generate ripple-delete edit decision list without re-encoding',
      ],
    ),
    ContentToolDefinition(
      id: 'auto_reframe_9_16',
      title: 'Auto-Reframe 9:16',
      description:
          'Track active speakers and pan 16:9 footage smoothly into vertical 9:16.',
      category: ContentToolCategory.editing,
      offlineCapable: true,
      icon: Icons.crop_portrait_rounded,
      inputPlaceholder: 'Horizontal 16:9 clip path',
      defaultSampleInput: 'studio_interview_4k.mp4',
      estimatedSeconds: 11,
      pipelineStages: <String>[
        'Detect subject bounding boxes and shot-cut boundaries',
        'Smooth pan trajectory with damped spring interpolation',
        'Attach 1080x1920 transform keyframes to timeline clip',
      ],
    ),
    ContentToolDefinition(
      id: 'b_roll_matcher',
      title: 'B-Roll Matcher',
      description:
          'Match spoken keywords in your transcript to local B-roll library clips.',
      category: ContentToolCategory.editing,
      offlineCapable: true,
      icon: Icons.video_library_outlined,
      inputPlaceholder: 'Transcript keywords or media folder',
      defaultSampleInput: 'coffee pouring, desk setup, coding closeup',
      estimatedSeconds: 8,
      pipelineStages: <String>[
        'Extract noun phrases and timestamps from active caption track',
        'Score local B-roll metadata tags against visual beat intents',
        'Place matched cutaway clips on overlay track V2 with 120ms fades',
      ],
    ),

    // --- GROWTH (4) ---
    ContentToolDefinition(
      id: 'hook_title_generator',
      title: 'Hook Title Generator',
      description:
          'Craft curiosity-gap hooks and SEO titles tailored to Shorts and YouTube.',
      category: ContentToolCategory.growth,
      offlineCapable: false,
      icon: Icons.title_rounded,
      inputPlaceholder: 'Video topic and target audience',
      defaultSampleInput: 'Offline video editing on budget Android phones',
      estimatedSeconds: 4,
      pipelineStages: <String>[
        'Analyze topic keywords for search intent and scroll-stop angle',
        'Draft 5 title variants under 60 characters with power-word openers',
        'Pair each title with a 3-second spoken opening hook',
      ],
    ),
    ContentToolDefinition(
      id: 'chapter_generator',
      title: 'Chapter Generator',
      description:
          'Auto-generate timestamped YouTube chapters directly from timeline beats.',
      category: ContentToolCategory.growth,
      offlineCapable: true,
      icon: Icons.format_list_numbered_rounded,
      inputPlaceholder: 'Transcript or timeline marker summary',
      defaultSampleInput: '00:00 Intro, 01:15 Setup, 04:30 Export Tips',
      estimatedSeconds: 4,
      pipelineStages: <String>[
        'Cluster transcript segments by semantic topic shifts',
        'Snap chapter timestamps to exact frame boundaries starting at 00:00',
        'Format copy-ready YouTube description chapter block',
      ],
    ),
    ContentToolDefinition(
      id: 'magic_emoji_injector',
      title: 'Magic Emoji Injector',
      description:
          'Sync UHD vector emoji callouts to high-impact words in your captions.',
      category: ContentToolCategory.growth,
      offlineCapable: true,
      icon: Icons.emoji_emotions_outlined,
      inputPlaceholder: 'Caption lines or SRT path',
      defaultSampleInput: 'This 10x speed boost changed my editing workflow!',
      estimatedSeconds: 5,
      pipelineStages: <String>[
        'Match caption tokens against local CLDR emoji keyword index',
        'Throttle density to max 1 emoji overlay per 2.5 seconds',
        'Bind spring pop-in keyframes synced to word start timestamps',
      ],
    ),
    ContentToolDefinition(
      id: 'caption_sfx_sync',
      title: 'Caption SFX Sync',
      description:
          'Align whooshes, pops, and risers automatically to caption emphasis cues.',
      category: ContentToolCategory.growth,
      offlineCapable: true,
      icon: Icons.surround_sound_outlined,
      inputPlaceholder: 'Caption emphasis cues and SFX pack',
      defaultSampleInput: 'Pop on stats, whoosh on scene transitions',
      estimatedSeconds: 6,
      pipelineStages: <String>[
        'Detect emphasized words, numbers, and hard scene cuts',
        'Place royalty-free SFX stems on dedicated audio bus A3',
        'Apply -18 dB ducking curve so dialogue stays crystal clear',
      ],
    ),

    // --- DISTRIBUTION (4) ---
    ContentToolDefinition(
      id: 'retention_heatmap',
      title: 'Retention Heatmap',
      description:
          'Predict drop-off zones from pacing, silence gaps, and visual change rate.',
      category: ContentToolCategory.distribution,
      offlineCapable: true,
      icon: Icons.show_chart_rounded,
      inputPlaceholder: 'Timeline ID or cut cadence summary',
      defaultSampleInput: '90s tutorial timeline (14 cuts, 2 long pauses)',
      estimatedSeconds: 6,
      pipelineStages: <String>[
        'Measure visual cut interval and speech-rate variance per 5s bucket',
        'Flag flat segments exceeding 8 seconds without visual change',
        'Emit actionable pacing score and timestamped fix recommendations',
      ],
    ),
    ContentToolDefinition(
      id: 'c2pa_signer',
      title: 'C2PA Signer',
      description:
          'Attach Content Credentials provenance manifests to exported masters.',
      category: ContentToolCategory.distribution,
      offlineCapable: true,
      icon: Icons.verified_user_outlined,
      inputPlaceholder: 'Exported MP4 path and creator handle',
      defaultSampleInput: 'exports/final_master_4k.mp4 (@capstudio)',
      estimatedSeconds: 5,
      pipelineStages: <String>[
        'Compute SHA-256 asset digest and collect edit-history assertions',
        'Build C2PA JUMBF provenance manifest with tool attribution',
        'Verify detached signature integrity before final packaging',
      ],
    ),
    ContentToolDefinition(
      id: 'portable_bundle_exporter',
      title: 'Portable Bundle Exporter',
      description:
          'Package timeline JSON, fonts, captions, and proxy media into a ZIP bundle.',
      category: ContentToolCategory.distribution,
      offlineCapable: true,
      icon: Icons.archive_outlined,
      inputPlaceholder: 'Project name and target archive preset',
      defaultSampleInput: 'episode_07_portable_kit.zip',
      estimatedSeconds: 10,
      pipelineStages: <String>[
        'Resolve relative asset links and verify zero hardcoded paths',
        'Bundle timeline.json, captions.srt, brand tokens, and render recipe',
        'Write manifest checksums for 6-platform reproducible import',
      ],
    ),
    ContentToolDefinition(
      id: 'multi_platform_cross_poster',
      title: 'Multi-Platform Cross-Poster',
      description:
          'Prepare spec-compliant metadata and crops for YouTube, Reels, and TikTok.',
      category: ContentToolCategory.distribution,
      offlineCapable: false,
      icon: Icons.share_outlined,
      inputPlaceholder: 'Campaign title and target platforms',
      defaultSampleInput: 'Launch Trailer -> YouTube Shorts, Reels, TikTok',
      estimatedSeconds: 8,
      pipelineStages: <String>[
        'Validate safe-zone margins for Shorts, Reels, and TikTok HUDs',
        'Generate per-platform title, hashtag, and aspect-ratio manifests',
        'Export staged upload packets ready for manual creator review',
      ],
    ),
    ...kM28ExtendedContentTools,
    ...kM29ExtendedContentTools,
    ...kM30ExtendedContentTools,
    ...kM31ExtendedContentTools,
    ...kM32ExtendedContentTools,
    ...kM33ExtendedContentTools,
    ...kM34M37ExtendedContentTools,
    ...kM38ExtendedContentTools,
    ...kM39ExtendedContentTools,
    ...kM40ExtendedContentTools,
    ...kNextGenVisionContentTools,
    ...kNextGenAudioContentTools,
    ...kNextGen3dLipSyncContentTools,
  ];

  /// Filters tools by optional search [query], [category], and [offlineOnly].
  static List<ContentToolDefinition> filter({
    String query = '',
    ContentToolCategory? category,
    bool offlineOnly = false,
  }) {
    final String normalizedQuery = query.trim().toLowerCase();
    return allTools.where((ContentToolDefinition tool) {
      if (category != null && tool.category != category) {
        return false;
      }
      if (offlineOnly && !tool.offlineCapable) {
        return false;
      }
      if (normalizedQuery.isEmpty) {
        return true;
      }
      return tool.title.toLowerCase().contains(normalizedQuery) ||
          tool.description.toLowerCase().contains(normalizedQuery) ||
          tool.id.toLowerCase().contains(normalizedQuery);
    }).toList(growable: false);
  }

  /// Looks up a tool by exact [id], returning `null` if not found.
  static ContentToolDefinition? byId(String id) {
    for (final ContentToolDefinition tool in allTools) {
      if (tool.id == id) {
        return tool;
      }
    }
    return null;
  }

  /// Executes a deterministic dry-run plan for [tool] with optional [input].
  static ToolDryRunResult executeDryRun(
    ContentToolDefinition tool, {
    String input = '',
  }) {
    final String effectiveInput =
        input.trim().isEmpty ? tool.defaultSampleInput : input.trim();
    final String checksum = _fnv1aHex('${tool.id}|$effectiveInput');
    final List<String> steps = <String>[
      for (int i = 0; i < tool.pipelineStages.length; i++)
        '${i + 1}. ${tool.pipelineStages[i]}',
    ];
    final String mode = tool.offlineCapable ? 'offline' : 'hybrid-dry-run';
    final String summary =
        '[${tool.title}] ($mode, ~${tool.estimatedSeconds}s) '
        'prepared ${steps.length} steps for "$effectiveInput" [#$checksum].';

    return ToolDryRunResult(
      toolId: tool.id,
      toolTitle: tool.title,
      normalizedInput: effectiveInput,
      offlineExecuted: tool.offlineCapable,
      estimatedSeconds: tool.estimatedSeconds,
      steps: steps,
      outputSummary: summary,
      checksum: checksum,
    );
  }

  static String _fnv1aHex(String value) {
    int hash = 0x811c9dc5;
    for (final int unit in value.codeUnits) {
      hash ^= unit;
      hash = (hash * 0x01000193) & 0xffffffff;
    }
    return hash.toRadixString(16).padLeft(8, '0');
  }
}
