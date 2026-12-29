// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'content_tools_catalog.dart';

/// Depth bokeh, face retouch, auto-reframe, and magic erase brush creator tools (4 tools), bringing
/// [ContentToolsCatalog.allTools] from 34 to 38 tools.
const List<ContentToolDefinition> kM31ExtendedContentTools =
    <ContentToolDefinition>[
      ContentToolDefinition(
        id: 'background_depth_bokeh_fx',
        title: 'Background & Depth Bokeh FX',
        description:
            'Decontaminate foreground edges, apply light-wrap, and render depth-aware background bokeh.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.blur_on,
        inputPlaceholder: 'Bokeh radius (0-24px) & light-wrap strength',
        defaultSampleInput: 'MODNet/BiRefNet Matte · Depth Anything V2 Small · Bokeh 8px',
        estimatedSeconds: 3,
        pipelineStages: <String>[
          'Validate 48-byte background_depth_fx WGSL uniforms via naga',
          'Decontaminate foreground edge spill and blend background light-wrap',
          'Render depth-aware Circle-of-Confusion bokeh in linear light',
        ],
      ),
      ContentToolDefinition(
        id: 'guided_face_retouch_studio',
        title: 'Guided-Filter Face Retouch',
        description:
            'Smooth skin tone via frequency separation while preserving >=65% micro-texture and protecting eyes/lips.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.face_retouching_natural,
        inputPlaceholder: 'Smooth strength (0-1) & texture preserve (>=0.65)',
        defaultSampleInput: 'YuNet/MediaPipe ROI · Texture Alpha 0.75 · Eyes/Lips Protected',
        estimatedSeconds: 3,
        pipelineStages: <String>[
          'Rasterize elliptical face ROI mask with anatomical eye/lip exclusion',
          'Decompose skin into O(N) guided-filter low-freq tone and high-freq pores',
          'Recombine with strict texture_preserve_alpha >= 0.65 anti-plastic floor',
        ],
      ),
      ContentToolDefinition(
        id: 'one_euro_smart_reframe_916',
        title: 'OneEuro 9:16 Smart Auto-Reframe',
        description:
            'Track subjects into vertical 9:16 crops with jitter-free OneEuroFilter and instant shot-cut snap.',
        category: ContentToolCategory.distribution,
        offlineCapable: true,
        icon: Icons.center_focus_strong,
        inputPlaceholder: 'Source 16:9 clip · FPS & OneEuro cutoff Hz',
        defaultSampleInput: '1920x1080 -> 608x1080 (9:16) · OneEuro 0.7 Hz · Shot Snap ON',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Detect primary subject via commercial-safe Apache-2.0/MIT vision registry',
          'Smooth pan trajectory with adaptive OneEuroFilter and hard-cut snap',
          'Clamp every 9:16 crop strictly inside frame bounds with zero overshoot',
        ],
      ),
      ContentToolDefinition(
        id: 'magic_erase_brush_canvas',
        title: 'Interactive Magic Erase Brush',
        description:
            'Paint custom object-removal strokes directly on canvas with temporal propagation and Telea FMM.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.brush,
        inputPlaceholder: 'Paint strokes on preview canvas & adjust brush radius',
        defaultSampleInput: 'Normalized Brush Polylines · Temporal Neighbor + Telea Fallback',
        estimatedSeconds: 3,
        pipelineStages: <String>[
          'Capture interactive canvas polylines in normalized [0.0, 1.0] coordinates',
          'Rasterize soft brush mask with undo/clear and temporal collar matching',
          'Fill occluded region via Rust C-ABI temporal propagation + Telea FMM',
        ],
      ),
    ];
