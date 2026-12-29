// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'content_tools_catalog.dart';

/// Spring motion graphics, TTML chapters, batch repurpose, and deflicker tools (4 tools), bringing
/// [ContentToolsCatalog.allTools] from 42 to 46 tools.
const List<ContentToolDefinition> kM33ExtendedContentTools =
    <ContentToolDefinition>[
      ContentToolDefinition(
        id: 'spring_kinetic_motion_graphics',
        title: 'Spring Physics Motion Graphics',
        description:
            'Animate callouts, counters, and lower-thirds with exact analytical spring physics and 180-deg shutter blur.',
        category: ContentToolCategory.creation,
        offlineCapable: true,
        icon: Icons.animation_outlined,
        inputPlaceholder: 'Stiffness (k), damping (c) & shutter angle (0-360 deg)',
        defaultSampleInput: 'Underdamped k=100 c=8 · 180deg Shutter · 9:16 Safe Zone',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Solve closed-form damped harmonic oscillator across all 3 regimes',
          'Sample symmetric shutter-angle velocity blur offsets',
          'Clamp motion-graphic bounding box strictly inside 9:16 safe zone',
        ],
      ),
      ContentToolDefinition(
        id: 'ttml_imsc11_mp4_chapters',
        title: 'TTML/IMSC 1.1 & MP4 Chapters',
        description:
            'Export broadcast-compliant W3C TTML/IMSC 1.1 captions and binary MP4 chpl/tx3g chapter tracks.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.closed_caption_outlined,
        inputPlaceholder: 'Language tag (BCP-47), caption cues & chapter timestamps',
        defaultSampleInput: 'IMSC 1.1 Text Profile · XXE-Safe · MP4 chpl v1 + tx3g',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Emit escaped W3C TTML/IMSC 1.1 XML with HH:MM:SS.mmm clock times',
          'Validate fail-closed against XXE, DTD, control chars & depth limits',
          'Encode big-endian MP4 chpl v1 (100ns ticks) and tx3g sample entry',
        ],
      ),
      ContentToolDefinition(
        id: 'multi_aspect_batch_repurpose',
        title: 'Multi-Aspect Batch Repurpose',
        description:
            'Turn one 16:9 master into 9:16, 1:1, and 4:5 deliverables with WIS-DP highlights and shot-cut crop snap.',
        category: ContentToolCategory.growth,
        offlineCapable: true,
        icon: Icons.aspect_ratio_outlined,
        inputPlaceholder: 'Target aspects (9:16, 1:1, 4:5) & max highlight clips',
        defaultSampleInput: '16:9 Master -> 9:16 + 1:1 + 4:5 · Shot-Cut Snap Tracking',
        estimatedSeconds: 4,
        pipelineStages: <String>[
          'Select non-overlapping viral highlights via exact WIS-DP',
          'Smooth subject crop centers with instant snap across shot cuts',
          'Bind per-aspect platform safe-zone overlays to each delivery plan',
        ],
      ),
      ContentToolDefinition(
        id: 'temporal_deflicker_pip_shadow',
        title: 'Temporal Deflicker & PiP Shadow',
        description:
            'Stabilize LED/timelapse flicker with scene-cut reset and render rounded-rect PiP cards with analytical Gaussian shadows.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.picture_in_picture_alt_outlined,
        inputPlaceholder: 'EMA alpha, corner radius px & shadow blur sigma',
        defaultSampleInput: 'Deflicker EMA 0.75 · Gain [0.7, 1.4] · Rounded PiP Shadow',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Compute EMA deflicker gain clamped to [0.7, 1.4] with cut reset',
          'Apply 0.85 soft-knee highlight protection and 0-LSB bypass guard',
          'Composite rounded-box SDF PiP with analytical erf Gaussian shadow',
        ],
      ),
    ];
