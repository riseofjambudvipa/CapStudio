// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'content_tools_catalog.dart';

/// Next-Gen Studio 2027 Vision tools extending [ContentToolsCatalog.allTools]
/// from 74 to 77 unique offline-capable creator utilities.
const List<ContentToolDefinition> kNextGenVisionContentTools =
    <ContentToolDefinition>[
      ContentToolDefinition(
        id: 'cinefocus_rack_bokeh_studio',
        title: 'CineFocus Rack Focus & Depth Bokeh',
        description:
            'Apply temporally stabilized Video Depth Anything Small rack focus, 12-tap Golden-Angle Vogel bokeh, and directional key-light shaping.',
        category: ContentToolCategory.creation,
        offlineCapable: true,
        icon: Icons.camera_outlined,
        inputPlaceholder: 'focus_depth=0.45; f_stop=2.0; max_coc_px=12',
        defaultSampleInput:
            'focus_depth=0.45; f_stop=2.0; max_coc_px=12; bypass=false',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Estimate temporally stabilized Apache-2.0 depth map with scene-cut reset',
          'Compute linear-light Circle-of-Confusion and 12-tap Vogel bokeh gather',
          'Evaluate screen-space depth-normal key/rim relighting pass',
        ],
      ),
      ContentToolDefinition(
        id: 'intellisearch_semantic_broll',
        title: 'IntelliSearch Semantic Clip & B-Roll Finder',
        description:
            'Search local footage offline via Apache-2.0 SigLIP 2 INT8 embeddings fused with SQLite FTS5 BM25 Hybrid RRF and RFC 6902 B-roll patches.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.manage_search_rounded,
        inputPlaceholder: 'query=golden hour mountain drone; mode=hybrid',
        defaultSampleInput:
            'query=golden hour mountain drone; mode=hybrid; broll_patch=true',
        estimatedSeconds: 1,
        pipelineStages: <String>[
          'Encode multimodal query with SigLIP 2 INT8 (768-d L2-normalized)',
          'Fuse visual cosine similarity and FTS5 transcript BM25 via RRF (k=60)',
          'Generate fail-closed RFC 6902 dry-run timeline B-roll patch',
        ],
      ),
      ContentToolDefinition(
        id: 'prompt_to_mask_rotoscope',
        title: 'Prompt-to-Mask Interactive Rotoscoping',
        description:
            'Segment moving subjects from a single point prompt via Apache-2.0 SAM 2.1 Hiera-Tiny INT8 with bidirectional optical-flow propagation and SHA-256 R8 cache.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.auto_fix_high_rounded,
        inputPlaceholder: 'x=0.50; y=0.50; frames=4; positive=true',
        defaultSampleInput: 'x=0.50; y=0.50; frames=4; positive=true',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Decode interactive point prompt via SAM 2.1 Hiera-Tiny INT8 adapter',
          'Refine hair and soft boundaries with O(1) guided filter matting',
          'Propagate R8 alpha strip via optical-flow occlusion gate into SHA-256 cache',
        ],
      ),
      ContentToolDefinition(
        id: 'cine_focus_rack_relight',
        title: 'CineFocus Keyframe Rack-Focus & Relight',
        description:
            'Animate smooth cubic rack-focus pulls and directional Sobel depth-normal key-light sweeps via Apache-2.0 Video Depth Anything Small within a 32 MiB mobile VRAM cap.',
        category: ContentToolCategory.creation,
        offlineCapable: true,
        icon: Icons.center_focus_strong_rounded,
        inputPlaceholder: 'start_depth=0.25; end_depth=0.78; f_stop=2.0; frames=12',
        defaultSampleInput:
            'start_depth=0.25; end_depth=0.78; f_stop=2.0; azimuth=35..115; frames=12',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Validate Apache-2.0 Small depth model & 32 MiB mobile VRAM ceiling',
          'Interpolate smoothstep rack-focus plane and key-light azimuth keyframes',
          'Verify Naga WGSL parity, scene-cut resets, and 0-LSB bypass flag',
        ],
      ),
      ContentToolDefinition(
        id: 'prompt_mask_temporal_track',
        title: 'Prompt-to-Mask Temporal Track & Alpha Cache',
        description:
            'Track interactive SAM 2.1 Hiera-Tiny Apache-2.0 masks across shots with Brox occlusion gating, scene-cut re-keyframing, 0-LSB bypass, and SHA-256 R8 alpha caching.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.layers_outlined,
        inputPlaceholder: 'x=0.50; y=0.50; frames=16; scene_cut=true',
        defaultSampleInput:
            'model=sam2.1-hiera-tiny-int8; x=0.50; y=0.50; frames=16; scene_cut=true',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Validate Apache-2.0 SAM 2.1 Hiera-Tiny model & 128 MiB mobile RAM ceiling',
          'Propagate guided-filter R8 alpha strips with Brox cycle-consistency & scene-cut resets',
          'Persist deterministic SHA-256 content-addressed alpha strips for instant replay',
        ],
      ),
          ContentToolDefinition(
        id: 'semantic_broll_auto_plan',
        title: 'IntelliSearch Auto-B-Roll Cutaway Planner',
        description:
            'Assemble non-overlapping, beat-snapped B-roll cutaways offline from transcript cues using Apache-2.0 SigLIP 2 INT8 + FTS5 BM25 Hybrid RRF within 128 MiB RAM and exact 0-LSB bypass.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.auto_awesome_motion_rounded,
        inputPlaceholder: 'min_ms=1200; max_ms=4500; snap_ms=180; gap_ms=500',
        defaultSampleInput:
            'model=siglip2-base-patch16-224; min_ms=1200; max_ms=4500; snap_ms=180; bypass=false',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Validate Apache-2.0 SigLIP 2 INT8 model & 128 MiB mobile RAM ceiling',
          'Fuse visual cosine similarity & FTS5 BM25 scores via Hybrid RRF (k=60)',
          'Schedule non-overlapping, beat-snapped B-roll cutaways with RFC 6902 dry-run patch',
        ],
      ),
      ContentToolDefinition(
        id: 'nextgen_onnx_pipeline_planner',
        title: 'Next-Gen ONNX LRU Pipeline Planner',
        description:
            'Plan sequential LRU residency across all 7 commercial-safe 2027 & Post-2027 INT8 ONNX models (SigLIP 2, SAM 2.1, Video Depth Anything Small, HTDemucs, Voxtral Realtime, gsplat, MuseTalk) under 128 MiB RAM.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.memory_rounded,
        inputPlaceholder: 'ram_ceiling_mib=128; stages=siglip2,sam21,depth_small; bypass=false',
        defaultSampleInput:
            'ram_ceiling_mib=128; stages=siglip2-base-patch16-int8,sam2.1-hiera-tiny-int8,video-depth-anything-small-int8',
        estimatedSeconds: 1,
        pipelineStages: <String>[
          'Enforce positive commercial-safe model-family allowlist & SPDX firewall',
          'Simulate deterministic sequential LRU eviction under 128 MiB mobile RAM ceiling',
          'Emit verified residency schedule with 0-LSB bypass & RFC 6902 dry-run patch',
        ],
      ),
      ContentToolDefinition(
        id: 'prompt_mask_behind_subject_composite',
        title: 'Behind-Subject Captions & Selective Grade',
        description:
            'Sandwich behind-subject captions and selective background/subject color grading behind SAM 2.1 Hiera-Tiny (Apache-2.0, <= 128 MiB) mattes with exact 0-LSB bypass.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.layers_rounded,
        inputPlaceholder: 'bg_desaturate=0.35; bg_gain=0.85; caption_opacity=0.90; feather=1',
        defaultSampleInput:
            'model=sam2.1-hiera-tiny-int8; bg_desaturate=0.35; bg_gain=0.85; subject_gain=1.05; caption_opacity=0.90',
        estimatedSeconds: 1,
        pipelineStages: <String>[
          'Validate SAM 2.1 Apache-2.0 license firewall and <= 128 MiB mobile cap',
          'Grade background and sandwich behind-subject caption plate',
          'Blend feathered foreground subject with exact 0-LSB bypass verification',
        ],
      ),
    ];
