// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'content_tools_catalog.dart';

/// Split-wipe exposure assist, gaze fix, dialogue polish, and highlight AI tools (4 tools), bringing
/// [ContentToolsCatalog.allTools] from 38 to 42 tools.
const List<ContentToolDefinition> kM32ExtendedContentTools =
    <ContentToolDefinition>[
      ContentToolDefinition(
        id: 'split_wipe_exposure_assist',
        title: 'A/B Split-Wipe & Exposure Assist',
        description:
            'Compare graded vs. raw footage with angled GPU wipe, Dual-Kawase blur, and preview-only False Color/Zebra.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.compare,
        inputPlaceholder: 'Wipe position (0-1), angle & overlay (false_color/zebra)',
        defaultSampleInput: 'Vertical Split 50% · Dual-Kawase 2-pass · False Color Preview',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Validate split_wipe_kawase WGSL via naga with preview_only export guard',
          'Compute Dual-Kawase 5-tap downsample + 8-tap upsample linear pyramid',
          'Composite angled AA wipe divider and Rec.709 IRE exposure assist',
        ],
      ),
      ContentToolDefinition(
        id: 'ai_eye_contact_mls_warp',
        title: 'Offline Eye-Contact Gaze Fix',
        description:
            'Redirect off-axis teleprompter gaze using Schaefer MLS 2D mesh warp with blink/yaw auto-bypass.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.remove_red_eye_outlined,
        inputPlaceholder: 'Shift X/Y px, strength (0-1) & head-yaw cutoff',
        defaultSampleInput: 'MLS Similarity Warp · Strength 75% · Blink & >25deg Yaw Bypass',
        estimatedSeconds: 3,
        pipelineStages: <String>[
          'Pin 8 outer eyelid contour anchors and clamp iris shift <= 0.20x width',
          'Run binary-search Jacobian fold-over damping (det(J) >= 0.05)',
          'Apply feathered inverse bilinear warp with 0-LSB exterior identity',
        ],
      ),
      ContentToolDefinition(
        id: 'pro_dialogue_polish_agc',
        title: '1-Click Podcast Dialogue Polish',
        description:
            'Level dialogue to -16 LUFS with BS.1770-5 gated AGC, click/breath cleanup, and AR(12) room-tone fill.',
        category: ContentToolCategory.creation,
        offlineCapable: true,
        icon: Icons.mic_external_on_outlined,
        inputPlaceholder: 'Target LUFS (-16/-14) & breath attenuation dB',
        defaultSampleInput: 'Target -16 LUFS · Click Suppress 75% · AR(12) Room-Tone Fill',
        estimatedSeconds: 4,
        pipelineStages: <String>[
          'Suppress 2.5-9 kHz mouth clicks and softly attenuate unvoiced breaths',
          'Apply speech-gated BS.1770-5 K-weighted AGC without boosting silence',
          'Synthesize stable Levinson-Durbin AR(12) room tone across dead air',
        ],
      ),
      ContentToolDefinition(
        id: 'viral_highlight_wis_dp',
        title: 'Viral Highlight Rough-Cut AI',
        description:
            'Score long-form hooks, acoustic energy, and cuts to auto-assemble optimal non-overlapping shorts.',
        category: ContentToolCategory.growth,
        offlineCapable: true,
        icon: Icons.auto_awesome_motion,
        inputPlaceholder: 'Max clips (1-32), target duration & cooldown ms',
        defaultSampleInput: 'Top 5 Clips · 30s Target · 5s Cooldown · WIS-DP Optimal',
        estimatedSeconds: 3,
        pipelineStages: <String>[
          'Score hook density, acoustic excitement, shot cuts & cold-start guard',
          'Solve exact O(N log N + N*K) Weighted Interval Scheduling DP',
          'Emit chronological zero-overlap rough-cut EDL snapped to VAD cuts',
        ],
      ),
    ];
