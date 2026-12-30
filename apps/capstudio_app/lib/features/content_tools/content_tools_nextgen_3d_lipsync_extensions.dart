// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'content_tools_catalog.dart';

/// Post-2027 Zero-GPL 3D/4D Gaussian Splatting & Zero-Shot Lip-Sync tools
/// extending [ContentToolsCatalog.allTools] from 79 to 82 unique offline utilities.
const List<ContentToolDefinition> kNextGen3dLipSyncContentTools =
    <ContentToolDefinition>[
      ContentToolDefinition(
        id: 'gaussian_splat_3d_relight',
        title: '3D/4D Gaussian Splatting & Relighting (gsplat)',
        description:
            'Render interactive 3D/4D Gaussian splats with WebGPU compute sorting, studio key/rim relighting, and 0-LSB bypass via Apache-2.0 gsplat.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.view_in_ar_rounded,
        inputPlaceholder: 'model=gsplat-webgpu-v1; splats=4; time_sec=0.0',
        defaultSampleInput:
            'model=gsplat-webgpu-v1; splats=4; key_light=0.85; rim_light=0.25',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Verify Apache-2.0 gsplat license firewall and <=128 MiB mobile VRAM cap',
          'Sort 3D/4D splats back-to-front and evaluate temporal velocity offsets',
          'Composite relit Gaussian splats with exact 0-LSB opacity bypass check',
        ],
      ),
      ContentToolDefinition(
        id: 'musetalk_zero_shot_lipsync',
        title: 'Zero-Shot Local Lip-Sync (MuseTalk)',
        description:
            'Synchronize dubbed speech to speaker mouth articulation offline via Apache-2.0 MuseTalk 1.5 INT8 with ROI preservation and 0-LSB silence bypass.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.face_retouching_natural_rounded,
        inputPlaceholder: 'model=musetalk-1.5-int8; blend=0.85; fps=25',
        defaultSampleInput:
            'model=musetalk-1.5-int8; blend=0.85; audio_amp=0.45; fps=25',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Verify Apache-2.0 MuseTalk license firewall and <=128 MiB RAM cap',
          'Extract per-frame RMS dBFS, ZCR, and jaw/lip articulation trajectories',
          'Synthesize feathered mouth ROI with exact 0-LSB silence bypass',
        ],
      ),
      ContentToolDefinition(
        id: 'dubbing_lipsync_localize',
        title: 'Multilingual Dubbing & Lip-Sync Localizer',
        description:
            'Couple WSOLA dubbing isochrony with Apache-2.0 MuseTalk 1.5 lip-sync alignment and 0-LSB voice-over bypass for local multilingual creator dubbing.',
        category: ContentToolCategory.distribution,
        offlineCapable: true,
        icon: Icons.translate_rounded,
        inputPlaceholder: 'locale=hi-IN; shot=close_up; src_ms=2000; tgt_ms=2150',
        defaultSampleInput:
            'locale=hi-IN; shot=medium_wide; src_ms=2000; tgt_ms=2150',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Verify Apache-2.0 MuseTalk license firewall and <=128 MiB RAM cap',
          'Compute shot-aware WSOLA dubbing isochrony ratio and silence gates',
          'Synchronize dubbed speech with feathered mouth ROI or 0-LSB voice-over bypass',
        ],
      ),
    ];
