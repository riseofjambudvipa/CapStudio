// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'content_tools_catalog.dart';

/// Multi-roll director, temporal erase, viral FX, and speed-ramp creator tools (6 tools), bringing
/// [ContentToolsCatalog.allTools] from 24 to 30 tools.
const List<ContentToolDefinition> kM29ExtendedContentTools =
    <ContentToolDefinition>[
      ContentToolDefinition(
        id: 'multi_roll_director',
        title: 'Multi-Roll Director (A/B/C/V/S)',
        description:
            'Compile deterministic A-Roll, B-Roll, C-Roll, V-Roll & S-Roll tracks with J/L-Cuts.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.view_timeline_outlined,
        inputPlaceholder: 'Preset (viral_short, documentary, podcast, faceless)',
        defaultSampleInput: 'Viral Short · 40% B-Roll · J/L-Cuts ON',
        estimatedSeconds: 5,
        pipelineStages: <String>[
          'Score transcript beats for B-Roll cutaways, C-Roll reactions, and V-Roll stats',
          'Apply empirical 40% B-Roll sweet-spot pacing and J/L-Cut audio overlaps',
          'Attach S-Roll transition SFX cues and -14 dB BGM auto-ducking envelopes',
        ],
      ),
      ContentToolDefinition(
        id: 'temporal_magic_erase',
        title: 'Temporal Magic Erase',
        description:
            'Remove unwanted objects, mics, or watermarks with temporal neighbor propagation + Telea FMM.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.auto_fix_high_outlined,
        inputPlaceholder: 'Paint brush strokes or box mask over object to remove',
        defaultSampleInput: 'Brush mask · Collar photometric match + Telea fallback',
        estimatedSeconds: 6,
        pipelineStages: <String>[
          'Rasterize brush/box mask and reject neighbors across hard scene cuts',
          'Propagate clean temporal patches with collar gain/bias lighting match',
          'Fill residual holes via Telea FMM and composite with feathered seams',
        ],
      ),
      ContentToolDefinition(
        id: 'viral_fx_wgsl_pack',
        title: 'Viral FX WGSL Pack (10 FX)',
        description:
            'Apply VHS/CRT, Cyber Glitch, Handheld Shake, Neon Glow, Kaleidoscope, and Orton Soft Focus.',
        category: ContentToolCategory.creation,
        offlineCapable: true,
        icon: Icons.flare_outlined,
        inputPlaceholder: 'Preset (vhs_retro, cyber_glitch, neon_synthwave, dreamy)',
        defaultSampleInput: 'Cyber Glitch · 10-FX naga-validated WGSL stack',
        estimatedSeconds: 3,
        pipelineStages: <String>[
          'Validate single-pass WGSL compute shader with strict naga rules',
          'Evaluate deterministic CPU/GPU parity pass with 0-LSB identity bypass',
          'Stack directional RGB split, scanlines, trauma shake, and Sobel neon',
        ],
      ),
      ContentToolDefinition(
        id: 'vroll_motion_overlays',
        title: 'V-Roll Motion & Safe-Zone HUD',
        description:
            'Place animated stat badges, callouts, and PiP frames inside 9:16 Reels/Shorts safe zones.',
        category: ContentToolCategory.creation,
        offlineCapable: true,
        icon: Icons.layers_outlined,
        inputPlaceholder: 'Overlay layout (Full-Bleed, Rounded Card, Corner PiP)',
        defaultSampleInput: '9:16 Safe-Zone Stat Callout · Snappy Spring',
        estimatedSeconds: 4,
        pipelineStages: <String>[
          'Clamp motion graphics inside strict 1080x1920 Shorts/Reels/TikTok safe zone',
          'Animate entrance with damped spring physics (Snappy Pop k=420)',
          'Sync V-Roll punch-ins to transcript emphasis words and UI pop SFX',
        ],
      ),
      ContentToolDefinition(
        id: 'jl_cut_sroll_foley',
        title: 'J/L-Cut & S-Roll Foley Designer',
        description:
            'Layer conversational audio overlaps with 3-tier SFX risers, whooshes, and ambient beds.',
        category: ContentToolCategory.growth,
        offlineCapable: true,
        icon: Icons.graphic_eq_rounded,
        inputPlaceholder: 'Preset J/L lead-trail ms and SFX intensity',
        defaultSampleInput: 'J-Cut -250ms / L-Cut +260ms · 3-Layer SFX stack',
        estimatedSeconds: 4,
        pipelineStages: <String>[
          'Compute preset-tuned J-Cut lead and L-Cut trail offsets with micro-fades',
          'Balance -26 dB ambient floor, -18 dB foley, and -12 dB transition impacts',
          'Apply 12 kHz phone-speaker LPF for crisp mobile playback',
        ],
      ),
      ContentToolDefinition(
        id: 'speed_ramp_transitions',
        title: 'Speed-Ramp & Pro Transitions',
        description:
            'Pair Montage/Bullet speed curves with Whip-Pan, Crash Zoom, Glitch, and Light-Leak cuts.',
        category: ContentToolCategory.distribution,
        offlineCapable: true,
        icon: Icons.speed_rounded,
        inputPlaceholder: 'Speed preset (Montage, HeroTime, Bullet) + transition',
        defaultSampleInput: 'HeroTime Ramp + Linear-Light Whip-Pan Transition',
        estimatedSeconds: 5,
        pipelineStages: <String>[
          'Integrate cubic Hermite velocity curve for smooth 0.25x-4.0x retiming',
          'Blend linear-light GPU transitions with exact 0-LSB endpoint identity',
          'Auto-trigger velocity-coupled shutter blur on high-speed ramp peaks',
        ],
      ),
    ];
