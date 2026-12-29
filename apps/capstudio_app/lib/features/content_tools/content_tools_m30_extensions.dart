// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'content_tools_catalog.dart';

/// Transitions Gallery v2, speed-ramp, safe-zone, and voice foley creator tools (4 tools), bringing
/// [ContentToolsCatalog.allTools] from 30 to 34 tools.
const List<ContentToolDefinition> kM30ExtendedContentTools =
    <ContentToolDefinition>[
      ContentToolDefinition(
        id: 'pro_transitions_gallery_v2',
        title: 'Pro Transitions Gallery v2',
        description:
            'Apply 8 linear-light WGSL GPU transitions with 0-LSB endpoints and optical-flow parity.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.auto_awesome_motion,
        inputPlaceholder: 'Preset (zoom_through, glitch_cut, luma_matte_wipe, light_leak_flash)',
        defaultSampleInput: 'Zoom Through · Linear-Light 48B Uniforms · t=0.50',
        estimatedSeconds: 3,
        pipelineStages: <String>[
          'Validate 8 linear-light WGSL transitions via naga with 48-byte uniforms',
          'Evaluate exact sRGB<->linear optical flow and 0-LSB t=0/t=1 endpoints',
          'Render deterministic GPU/CPU parity transition preview in real time',
        ],
      ),
      ContentToolDefinition(
        id: 'speed_ramp_curve_editor',
        title: 'Speed-Ramp Curve Editor',
        description:
            'Shape cubic Hermite velocity curves (0.25x-4.0x) with exact RationalTime duration preservation.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.speed,
        inputPlaceholder: 'Preset (montage, hero_time, bullet, jump_cut, boomerang)',
        defaultSampleInput: 'Hero Time · 0.25x-4.0x Hermite · Shutter-Blur ON',
        estimatedSeconds: 3,
        pipelineStages: <String>[
          'Integrate cubic Hermite velocity profile with exact RationalTime lock',
          'Couple directional shutter motion blur to instantaneous ramp speed',
          'Emit frame-accurate remap table with zero timeline drift',
        ],
      ),
      ContentToolDefinition(
        id: 'vroll_safe_zone_designer',
        title: '9:16 V-Roll Safe-Zone Designer',
        description:
            'Clamp vertical Reels, Shorts, and TikTok motion overlays into strict 1080x1920 safe zones.',
        category: ContentToolCategory.creation,
        offlineCapable: true,
        icon: Icons.crop_portrait,
        inputPlaceholder: 'Overlay rect & platform (reels_shorts_tiktok)',
        defaultSampleInput: '1080x1920 Safe Zone · x=0.111..0.722, y=0.150..0.650',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Detect legacy y=0.72..0.88 caption/HUD overlap violations',
          'Clamp KineticCallout, SplitCard, LowerThirdSafe, and BrollFrameInFrame rects',
          'Verify strict cross-platform 9:16 safe-zone clearance bounds',
        ],
      ),
      ContentToolDefinition(
        id: 'voice_fx_sroll_foley',
        title: 'Voice FX & S-Roll Auto-Foley',
        description:
            'Apply 6 pure-Rust Voice FX presets and 3-layer -26/-18/-13 dB procedural foley with 12 kHz LPF.',
        category: ContentToolCategory.growth,
        offlineCapable: true,
        icon: Icons.graphic_eq,
        inputPlaceholder: 'Voice preset (podcast_warm, radio_walkie, telephone, robot_ring_mod)',
        defaultSampleInput: 'Podcast Warm · 3-Layer Auto-Foley · 12 kHz Mobile LPF',
        estimatedSeconds: 3,
        pipelineStages: <String>[
          'Process vocal track through zero-alloc pure-Rust DSP voice preset',
          'Synthesize -26 dB ambient, -18 dB foley, and -13 dB transition impact bed',
          'Filter master foley through 24 dB/oct 12 kHz phone-speaker LPF',
        ],
      ),
    ];
