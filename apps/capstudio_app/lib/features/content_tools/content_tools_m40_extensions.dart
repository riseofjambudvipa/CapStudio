// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'content_tools_catalog.dart';

/// Temporal denoise, Dugan automixer, retention pacing, and perceptual QC tools extending [ContentToolsCatalog.allTools]
/// from 70 to 74 unique tools (1 per category).
const List<ContentToolDefinition> kM40ExtendedContentTools =
    <ContentToolDefinition>[
      ContentToolDefinition(
        id: 'temporal_denoise_tetrahedral_lut',
        title: 'Temporal Denoise & 3D Tetrahedral LUT',
        description:
            'Apply motion-compensated WGSL temporal denoising with ghost rejection and 3D tetrahedral .cube/.clf LUT grading.',
        category: ContentToolCategory.creation,
        offlineCapable: true,
        icon: Icons.gradient_rounded,
        inputPlaceholder: 'width=1920; height=1080; blend=0.25',
        defaultSampleInput: 'width=1920; height=1080; lut_size=33; blend=0.25',
        estimatedSeconds: 3,
        pipelineStages: <String>[
          'Estimate block motion & ghost-reject history',
          'Accumulate temporal variance-clamped WGSL pass',
          'Evaluate 3D tetrahedral .cube/.clf color transform',
        ],
      ),
      ContentToolDefinition(
        id: 'dugan_automixer_dubbing_isochrony',
        title: 'Dugan Automixer & Dubbing Isochrony',
        description:
            'Balance up to 16 podcast microphones with constant-gain Dugan sharing and formant-locked YIN+WSOLA dubbing sync.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.spatial_audio_off_rounded,
        inputPlaceholder: 'channels=4; target_ms=1000',
        defaultSampleInput: 'channels=4; target_ms=1000; formant_lock=true',
        estimatedSeconds: 3,
        pipelineStages: <String>[
          'Compute RMS Dugan gain-sharing weights (unity sum)',
          'Detect pitch period via YIN autocorrelation',
          'Time-stretch dubbing dialogue with WSOLA isochrony',
        ],
      ),
      ContentToolDefinition(
        id: 'retention_pacing_repair_studio',
        title: 'Retention Drop-Off & Auto Pacing Repair',
        description:
            'Predict viewer drop-off dead zones from silence and scene density, then apply atomic Undo/Redo timeline pacing repairs.',
        category: ContentToolCategory.growth,
        offlineCapable: true,
        icon: Icons.trending_up_rounded,
        inputPlaceholder: 'duration_ms=20000; auto_trim=true',
        defaultSampleInput: 'duration_ms=20000; auto_trim=true; hook_sec=3.0',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Score hook velocity & visual cut density',
          'Locate dead-air / low-engagement segments',
          'Commit atomic Undo/Redo CommandBus pacing repairs',
        ],
      ),
      ContentToolDefinition(
        id: 'perceptual_ssimulacra2_rate_control',
        title: 'SSIMULACRA2 / XPSNR & 2-Pass Rate Control',
        description:
            'Measure pure-Rust perceptual quality (SSIMULACRA2 & XPSNR) and solve 2-pass VBV-safe CRF/bitrate export ladders.',
        category: ContentToolCategory.distribution,
        offlineCapable: true,
        icon: Icons.speed_rounded,
        inputPlaceholder: 'target_ssim2=85.0; max_kbps=8000',
        defaultSampleInput: 'target_ssim2=85.0; max_kbps=8000; codec=av1',
        estimatedSeconds: 3,
        pipelineStages: <String>[
          'Compute multi-scale XYB SSIMULACRA2 & XPSNR',
          'Fit log-linear perceptual rate-distortion curve',
          'Solve VBV-bounded 2-pass CRF/bitrate allocation',
        ],
      ),
    ];
