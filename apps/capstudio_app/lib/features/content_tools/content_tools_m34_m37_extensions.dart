// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'content_tools_catalog.dart';

/// Milestones 34–37 extended creator tools (16 tools), bringing
/// [ContentToolsCatalog.allTools] from 46 to 62 tools.
const List<ContentToolDefinition> kM34M37ExtendedContentTools =
    <ContentToolDefinition>[
      // M34: Broadcast & HDR Finishing QC (4)
      ContentToolDefinition(
        id: 'pse_gamut_broadcast_qc',
        title: 'PSE Flash & Broadcast Gamut QC',
        description:
            'Audit ITU-R BT.1702 photosensitive flashes and EBU R103 legal gamut bounds with auto-mitigation.',
        category: ContentToolCategory.distribution,
        offlineCapable: true,
        icon: Icons.verified_user_outlined,
        inputPlaceholder: 'Frame rate (24/25/30/60) & EBU R103 gamut limits',
        defaultSampleInput: 'BT.1702 PSE Flash Guard · EBU R103 10-bit Legalizer',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Scan luminance transitions against ITU-R BT.1702 3 Hz flash limit',
          'Check EBU R103 RGB/luma legal bounds across all active frames',
          'Apply deterministic contrast soft-mitigation on offending spans',
        ],
      ),
      ContentToolDefinition(
        id: 'aces2_dolby_vision_trim',
        title: 'ACES 2.0 & Dolby Vision Trim',
        description:
            'Evaluate ACES 2.0 CAM/JMh tone mapping and validate SMPTE ST 2094-10 L1/L2 trim metadata.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.hdr_on_outlined,
        inputPlaceholder: 'Mastering peak nits (1000/4000) & SDR target nits',
        defaultSampleInput: 'ACES 2.0 JMh Roll-off · ST 2094-10 L1/L2 Trim Pass',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Run ACES 2.0 JMh perceptual rendering transform on HDR frames',
          'Validate Dolby Vision L1 min/mid/max and L2 trim bounds',
          'Emit deterministic HDR-to-SDR verification telemetry',
        ],
      ),
      ContentToolDefinition(
        id: 'broadcast_r128_loudness_guard',
        title: 'EBU R128 / ATSC A/85 Loudness Guard',
        description:
            'Verify integrated LUFS, short-term max, loudness range (LRA), and true-peak dBTP broadcast specs.',
        category: ContentToolCategory.distribution,
        offlineCapable: true,
        icon: Icons.graphic_eq_outlined,
        inputPlaceholder: 'Target LUFS (-23 EBU / -24 ATSC) & true-peak ceiling',
        defaultSampleInput: 'EBU R128 -23 LUFS · -1.0 dBTP True-Peak Limiter',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Measure BS.1770-4 gated loudness and 4x oversampled true peak',
          'Audit dialogue anchor and loudness range against broadcast spec',
          'Apply phase-coherent ceiling guard with zero clipping',
        ],
      ),
      ContentToolDefinition(
        id: 'proxy_conform_frame_audit',
        title: 'Proxy Conform Frame-Exact Audit',
        description:
            'Verify frame-accurate proxy-to-camera-original relink, reel metadata, and cadence pull-down.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.compare_arrows_outlined,
        inputPlaceholder: 'Source fps (23.976/24/30) & master reel manifest',
        defaultSampleInput: '24fps Master Conform · Zero-Drift Frame Hash Audit',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Match proxy timecodes and reel IDs to camera originals',
          'Verify rational-time frame-exact boundaries with zero drift',
          'Generate deterministic conform receipt for delivery sign-off',
        ],
      ),
      // M35: Code2Video & Faceless Shorts (4)
      ContentToolDefinition(
        id: 'code2video_archetype_studio',
        title: 'Code2Video Archetype Studio',
        description:
            'Compile deterministic multi-scene explainer, stickman, and kinetic-code video blueprints offline.',
        category: ContentToolCategory.creation,
        offlineCapable: true,
        icon: Icons.code_outlined,
        inputPlaceholder: 'Archetype (explainer/stickman/diagram) & topic',
        defaultSampleInput: 'Explainer Blueprint · Anti-Slop Quality Gate',
        estimatedSeconds: 3,
        pipelineStages: <String>[
          'Generate structured scene beats with deterministic layout grid',
          'Validate visual density and anti-slop retention thresholds',
          'Emit render-ready procedural scene graph JSON',
        ],
      ),
      ContentToolDefinition(
        id: 'gameplay_story_blueprint',
        title: 'Gameplay Story Blueprint',
        description:
            'Pair viral story scripts with split-screen gameplay pacing, tension arcs, and visual hook beats.',
        category: ContentToolCategory.creation,
        offlineCapable: true,
        icon: Icons.sports_esports_outlined,
        inputPlaceholder: 'Story premise, hook beat & target short duration',
        defaultSampleInput: 'Night Shift Story · 3-Act Micro-Hook · 9:16 Split',
        estimatedSeconds: 3,
        pipelineStages: <String>[
          'Structure 3-second hook, escalation beats, and twist payoff',
          'Verify contact-sheet visual safety and pacing coverage',
          'Bind split-screen layout tracks and kinetic caption cues',
        ],
      ),
      ContentToolDefinition(
        id: 'word_sync_short_bridge',
        title: 'Word-Sync Shorts Bridge',
        description:
            'Warp word-level transcript timestamps onto kinetic short-form captions with zero drift.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.subtitles_outlined,
        inputPlaceholder: 'Duration (s) & word-level timing cues',
        defaultSampleInput: '15s Short · Word-Exact Active Highlight Cues',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Align transcript tokens to speech pauses and beat markers',
          'Compute active-word highlight windows inside 9:16 safe zone',
          'Export deterministic caption tracks for native renderer',
        ],
      ),
      ContentToolDefinition(
        id: 'faceless_channel_kit',
        title: 'Faceless Channel Visual Kit',
        description:
            'Package consistent palette, typography, stickman rigs, and pacing presets for faceless series.',
        category: ContentToolCategory.growth,
        offlineCapable: true,
        icon: Icons.palette_outlined,
        inputPlaceholder: 'Channel niche, palette theme & cadence preset',
        defaultSampleInput: 'Creator Series Kit · Locked Palette & Safe Margins',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Lock brand palette, stroke weights, and safe-zone typography',
          'Validate cross-episode visual consistency rules',
          'Export reusable offline channel template bundle',
        ],
      ),
      // M36: Writing Intelligence & Toon Horror Studio (4)
      ContentToolDefinition(
        id: 'writing_intelligence_auditor',
        title: 'Writing Intelligence & Hook Auditor',
        description:
            'Score Flesch-Kincaid readability, hook punchiness, human-likeness, and brand voice tolerance.',
        category: ContentToolCategory.growth,
        offlineCapable: true,
        icon: Icons.psychology_outlined,
        inputPlaceholder: 'Paste script or opening hook paragraph',
        defaultSampleInput: 'Hook Score · Readability Grade · Human Voice Audit',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Compute Flesch-Kincaid grade level and sentence cadence variance',
          'Evaluate 3-second hook strength and human-likeness score',
          'Flag AI-slop clichés and verify brand voice tolerance',
        ],
      ),
      ContentToolDefinition(
        id: 'toon_horror_studio_dsl',
        title: 'Toon Horror Studio DSL Planner',
        description:
            'Author deterministic 2D toon-horror storyboards with character continuity and dread lighting.',
        category: ContentToolCategory.creation,
        offlineCapable: true,
        icon: Icons.theater_comedy_outlined,
        inputPlaceholder: 'Episode title, cast rigs & dread lighting mood',
        defaultSampleInput: 'Midnight Subway · Zero Continuity Violations',
        estimatedSeconds: 3,
        pipelineStages: <String>[
          'Parse and validate declarative toon-horror scene DSL',
          'Audit character prop, wardrobe, and lighting continuity',
          'Generate deterministic S-roll horror SFX cue sheet',
        ],
      ),
      ContentToolDefinition(
        id: 'toon_horror_archetype_pack',
        title: 'Toon Horror Archetype Engine',
        description:
            'Build creepypasta, analog-horror, and urban-legend episode structures with deterministic seeds.',
        category: ContentToolCategory.creation,
        offlineCapable: true,
        icon: Icons.auto_stories_outlined,
        inputPlaceholder: 'Archetype (creepypasta/analog/urban) & seed',
        defaultSampleInput: 'Creepypasta Archetype · Seed-Locked Tension Curve',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Instantiate tension curve and atmospheric dread beats',
          'Verify deterministic seed replay across scene shots',
          'Bind suspense pauses and ambient bed automation',
        ],
      ),
      ContentToolDefinition(
        id: 'studio_shot_qa_bridge',
        title: 'Studio Shot QA & Resumable Cache',
        description:
            'Validate multi-shot visual QA gates and resumable frame-chunk caching for long-form renders.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.movie_filter_outlined,
        inputPlaceholder: 'Shot ID & resumable frame-chunk budget',
        defaultSampleInput: 'Shot 01 · Deterministic Media QA · Resumable Cache',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Run automated media QA checks on rendered shot frames',
          'Fingerprint shot inputs for resumable chunk caching',
          'Emit shot verification receipt for timeline assembly',
        ],
      ),
      // M37: VIDEO.md Declarative IR, MCP Verifier & Canvas QA (4)
      ContentToolDefinition(
        id: 'video_md_ir_compiler',
        title: 'VIDEO.md Declarative IR Compiler',
        description:
            'Compile token-budgeted VIDEO.md shot sheets with Bayesian shot-class fusion and skill preflight.',
        category: ContentToolCategory.creation,
        offlineCapable: true,
        icon: Icons.description_outlined,
        inputPlaceholder: 'Project title & token budget (e.g. 2048)',
        defaultSampleInput: 'VIDEO.md IR · Bayesian Shot Fusion · Preflight OK',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Fuse detector and VLM posteriors with temporal hard constraints',
          'Emit compact token-budgeted VIDEO.md declarative IR bundle',
          'Validate SKILL.md preflight against Zero-GPL & schema rules',
        ],
      ),
      ContentToolDefinition(
        id: 'mcp_chat_edit_verifier',
        title: 'MCP Chat-to-Edit Two-Pass Verifier',
        description:
            'Verify chat-driven ripple/gap timeline edits using MCP Annotate chips and structural+visual proofs.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.fact_check_outlined,
        inputPlaceholder: 'Gap mode (ripple/lift) & referenced clip chips',
        defaultSampleInput: 'MCP 2026-07-28 Annotate Chips · Two-Pass Proof',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Validate MCP Annotate clip/range chips against timeline state',
          'Execute deterministic ripple or lift removal plan',
          'Verify structural and visual-audio post-edit proof receipts',
        ],
      ),
      ContentToolDefinition(
        id: 'canvas_short_film_qa',
        title: 'Canvas Short-Film QA & Loop Seam',
        description:
            'Audit text-box collisions, camera motion axes, pause-aligned lines, and seamless loop closure.',
        category: ContentToolCategory.distribution,
        offlineCapable: true,
        icon: Icons.loop_outlined,
        inputPlaceholder: 'Total frames & safe-margin collision tolerance',
        defaultSampleInput: '120 Frames · 0 Collisions · Seamless Loop Verified',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Detect overlapping timed text regions across active frames',
          'Classify camera axis motion and align captions to speech pauses',
          'Verify loop-seam frame continuity and resumable chunk plan',
        ],
      ),
      ContentToolDefinition(
        id: 'agent_skill_preflight_guard',
        title: 'Agent Skill Preflight & License Guard',
        description:
            'Audit local agent SKILL.md bundles for Apache-2.0/MIT compliance, file caps, and frontmatter.',
        category: ContentToolCategory.distribution,
        offlineCapable: true,
        icon: Icons.security_outlined,
        inputPlaceholder: 'SKILL.md bundle path & permissive license check',
        defaultSampleInput: 'SKILL.md Preflight · Zero-GPL · Schema Verified',
        estimatedSeconds: 1,
        pipelineStages: <String>[
          'Parse SKILL.md YAML frontmatter and required metadata fields',
          'Enforce strict permissive-license (Zero-GPL) policy check',
          'Verify bundle file count and path-traversal safety',
        ],
      ),
    ];
