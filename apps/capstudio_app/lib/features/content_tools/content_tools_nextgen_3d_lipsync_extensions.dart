// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'content_tools_catalog.dart';

/// Post-2027 Zero-GPL 3D/4D Gaussian Splatting & Zero-Shot Lip-Sync tools
/// extending [ContentToolsCatalog.allTools] from 79 to 84 unique offline utilities.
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
      ContentToolDefinition(
        id: 'gaussian_splat_bitonic_sort',
        title: '3DGS WebGPU Bitonic Depth Sort',
        description:
            'Plan and execute back-to-front WebGPU compute bitonic depth sorting for 3D/4D Gaussian splats under the 128 MiB mobile VRAM cap via Apache-2.0 gsplat.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.layers_rounded,
        inputPlaceholder: 'splats=64; time_sec=0.0; near=0.1; far=500.0',
        defaultSampleInput:
            'model=gsplat-webgpu-v1; splats=64; time_sec=0.25; near=0.1; far=500.0',
        estimatedSeconds: 1,
        pipelineStages: <String>[
          'Verify Apache-2.0 gsplat license firewall and Naga-validated WGSL sort kernel',
          'Compute power-of-two bitonic compare-and-swap dispatch schedule within 128 MiB VRAM',
          'Emit deterministic back-to-front 4D splat ordering with camera frustum culling',
        ],
      ),
      ContentToolDefinition(
        id: 'gaussian_splat_flythrough',
        title: '3DGS Camera Fly-Through (100+ FPS)',
        description:
            'Animate smooth Catmull-Rom 3D/4D Gaussian splat camera fly-throughs with frustum culling, bitonic depth sorting, studio relighting, and 0-LSB bypass via Apache-2.0 gsplat.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.videocam_rounded,
        inputPlaceholder: 'splats=64; frames=12; fps=60; z_end=4.0',
        defaultSampleInput:
            'model=gsplat-webgpu-v1; splats=64; frames=12; fps=60; key_light=0.85',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Verify Apache-2.0 gsplat license firewall and <=128 MiB mobile VRAM cap',
          'Evaluate Catmull-Rom 3D camera trajectory with frustum culling and bitonic depth sort',
          'Verify 100+ FPS frame budget and 0-LSB bypass with RFC 6902 dry-run patch preview',
        ],
      ),
      ContentToolDefinition(
        id: 'render_3d_splat_relight',
        title: '3DGS Virtual Studio Relight & Fly-To',
        description:
            'Run 100+ FPS 3-point virtual studio relighting, parabolic flyTo camera arcs, and CSG cutaway clipping on 3D/4D Gaussian splats (Apache-2.0 gsplat, <=128 MiB VRAM, 0-LSB bypass).',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.wb_incandescent_rounded,
        inputPlaceholder: 'splats=1024; frames=12; kelvin=3200; cutaway=0.0',
        defaultSampleInput:
            'model=gsplat-webgpu-v1; splats=1024; key_light=0.90; kelvin=5600',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Verify Apache-2.0 gsplat positive allowlist and <=128 MiB mobile VRAM cap',
          'Evaluate parabolic flyTo camera trajectory and optional CSG cutaway stencil clip',
          'Shade 3-point linear studio relighting (key/fill/rim) with 0-LSB bypass proof',
        ],
      ),
          ContentToolDefinition(
        id: 'dubbing_timeline_plan',
        title: 'Batch Multilingual Dubbing & Lip-Sync Plan',
        description:
            'Schedule multi-segment, multi-locale offline dubbing tracks with shot-aware WSOLA isochrony bounds, overlap/trim QA, and Apache-2.0 MuseTalk 1.5 lip-sync (<=128 MiB RAM, 0-LSB bypass).',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.translate_rounded,
        inputPlaceholder: 'locales=hi-IN,es-ES,ar-SA; segments=4; fps=30',
        defaultSampleInput:
            'model=musetalk-1.5-int8; locales=hi-IN,es-ES,ar-SA; segments=4',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Verify Apache-2.0 MuseTalk allowlist, Zero-GPL firewall, and <=128 MiB mobile RAM cap',
          'Compute per-segment shot-aware WSOLA stretch ratios, overlap collisions, and trim warnings',
          'Schedule multi-locale mouth-ROI lip-sync frames with VoiceOver 0-LSB bypass',
        ],
      ),
    ];
