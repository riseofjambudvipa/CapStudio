// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'content_tools_catalog.dart';

/// Rolling-shutter halation, podcast auto-cam, spectral voice, and C2PA/ABR QC tools extending [ContentToolsCatalog.allTools]
/// from 66 to 70 unique tools (1 per category).
const List<ContentToolDefinition> kM39ExtendedContentTools =
    <ContentToolDefinition>[
      ContentToolDefinition(
        id: 'rolling_shutter_halation_optics',
        title: 'Rolling-Shutter Rectifier & Film Halation',
        description:
            'Rectify row-wise CMOS rolling-shutter skew and apply physically modeled red-orange film halation.',
        category: ContentToolCategory.creation,
        offlineCapable: true,
        icon: Icons.camera_enhance_outlined,
        inputPlaceholder: 'readout_ms=15.0; halation=0.35',
        defaultSampleInput: 'readout_ms=15.0; halation=0.35; scatter=1.8',
        estimatedSeconds: 3,
        pipelineStages: <String>[
          'Estimate row-wise gyro/optical-flow warp',
          'Invert CMOS rolling-shutter skew',
          'Composite film halation scatter bloom',
        ],
      ),
      ContentToolDefinition(
        id: 'podcast_multicam_lipsync',
        title: 'Podcast Auto-Cam & Lip-Sync Viseme',
        description:
            'Switch podcast cameras by active speaker energy and align lip-sync viseme timings.',
        category: ContentToolCategory.editing,
        offlineCapable: true,
        icon: Icons.switch_video_outlined,
        inputPlaceholder: 'cameras=3; min_shot_secs=2.0',
        defaultSampleInput: 'cameras=3; min_shot_secs=2.0; viseme=align',
        estimatedSeconds: 4,
        pipelineStages: <String>[
          'Score speaker VAD & mic bleed suppression',
          'Enforce minimum shot-hold hysteresis',
          'Align mouth viseme keyframes to audio',
        ],
      ),
      ContentToolDefinition(
        id: 'spectral_voice_master_cola',
        title: 'STFT COLA Spectral Voice Mastering',
        description:
            'Apply constant-overlap-add STFT denoising, dynamic de-essing, and loudness mastering.',
        category: ContentToolCategory.growth,
        offlineCapable: true,
        icon: Icons.multitrack_audio_rounded,
        inputPlaceholder: 'target_lufs=-14.0; de_ess_db=4.5',
        defaultSampleInput: 'target_lufs=-14.0; de_ess_db=4.5; fft=2048',
        estimatedSeconds: 3,
        pipelineStages: <String>[
          'Hann STFT COLA analysis/synthesis',
          'Adaptive sibilance de-esser (5–9 kHz)',
          'True-peak loudness normalization',
        ],
      ),
      ContentToolDefinition(
        id: 'c2pa_wit_abr_delivery_qc',
        title: 'C2PA 2.5, WIT Plugin ABI & 2026 ABR QC',
        description:
            'Verify C2PA 2.5 lineage manifests, WIT plugin ABI contracts, and 2026 ABR ladder compliance.',
        category: ContentToolCategory.distribution,
        offlineCapable: true,
        icon: Icons.verified_user_rounded,
        inputPlaceholder: 'profile=abr_2026; c2pa=2.5',
        defaultSampleInput: 'profile=abr_2026; c2pa=2.5; wit_abi=check',
        estimatedSeconds: 2,
        pipelineStages: <String>[
          'Verify C2PA 2.5 ingredient lineage hash',
          'Check WIT Component Model ABI exports',
          'Validate 2026 ABR bitrate & GOP ladder',
        ],
      ),
    ];
