// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'content_tools_catalog.dart';

/// CRDT review, dotLottie v2 reactive shader, beat-sync music, and ADM EAR QC tools extending [ContentToolsCatalog.allTools]
/// from 62 to 66 unique tools (1 per category).
const List<ContentToolDefinition> kM38ExtendedContentTools =
    <ContentToolDefinition>[
      ContentToolDefinition(
        id: 'crdt_review_loop_sync',
        title: 'CRDT Frame Review & MCP Patch Loop',
        description:
            'Sync Loro 1.0 review branches, OTIO/Frame.io V4 markers, and RFC 6902 patch receipts.',
        category: ContentToolCategory.distribution,
        offlineCapable: true,
        icon: Icons.rate_review_outlined,
        inputPlaceholder: 'branch=cut_v3; fps=24',
        defaultSampleInput: 'branch=cut_v3; fps=24; markers=frameio_v4',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Loro 1.0 CRDT Merge',
          'OTIO/Frame.io V4 Sync',
          'MCP Receipt Resolve',
        ],
      ),
      ContentToolDefinition(
        id: 'dotlottie_reactive_shader',
        title: 'dotLottie v2 Rig & Audio-Reactive WGSL',
        description:
            'Inspect Zip-Slip-safe .lottie v2 rigs with Oklab themes and Rhai-driven WGSL shaders.',
        category: ContentToolCategory.creation,
        offlineCapable: true,
        icon: Icons.auto_awesome_motion,
        inputPlaceholder: 'bass=0.8; onset=0.5; theme=#1E88E5',
        defaultSampleInput: 'bass=0.8; onset=0.5; theme=#1E88E5',
        estimatedSeconds: 3,
        pipelineStages: <String>[
          'dotLottie v2 ZIP & FSM',
          'Oklab Theme Slot',
          'Rhai DAG -> Naga WGSL',
        ],
      ),
      ContentToolDefinition(
        id: 'beat_music_retarget_ambience',
        title: 'Beat-Sync Music Retarget & Ambience',
        description:
            'Retarget music to exact duration via 12-chroma/13-MFCC SSM and carve 1–4 kHz dialogue beds.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.music_note_rounded,
        inputPlaceholder: 'target_secs=5.05; intro_outro=lock',
        defaultSampleInput: 'target_secs=5.05; intro_outro=lock; carve_khz=1-4',
        estimatedSeconds: 4,
        pipelineStages: <String>[
          'Chroma+MFCC SSM DP',
          '±3% Phase-Vocoder Splice',
          'Dialogue 1–4 kHz Carve',
        ],
      ),
      ContentToolDefinition(
        id: 'adm_ear_bt2446_itp_qc',
        title: 'ADM EAR Downmix & BT.2446 ΔE_ITP QC',
        description:
            'Audit 7.1.4->5.1->2.0 ADM loudness/phase, BT.2446-1 HDR-to-SDR, and ICtCp ΔE_ITP skin tones.',
        category: ContentToolCategory.growth,
        offlineCapable: true,
        icon: Icons.verified_outlined,
        inputPlaceholder: 'hdr_ref=203nits; skin_max_itp=3.0',
        defaultSampleInput: 'hdr_ref=203nits; sdr_ref=100nits; skin_max_itp=3.0',
        estimatedSeconds: 3,
        pipelineStages: <String>[
          'BS.2127 ADM EAR Downmix',
          'BT.2446-1 HDR->SDR WGSL',
          'BT.2124 ICtCp ΔE_ITP',
        ],
      ),
    ];
