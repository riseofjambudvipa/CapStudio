// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_palettes.dart';
import 'creator_polish_studio_card.dart';
import 'magic_erase_brush_canvas_card.dart';
import 'magic_erase_fx_card.dart';
import 'multi_roll_director_card.dart';
import 'story_studio_screen.dart';
import 'transitions_gallery_v2_card.dart';
import 'm34_m37_studio_suite_card.dart';
import 'm38_nextgen_studio_card.dart';
import 'm39_pro_studio_card.dart';
import 'm40_nextgen_studio_card.dart';
import 'nextgen_3d_lipsync_studio_card.dart';
import 'nextgen_audio_studio_card.dart';
import 'nextgen_vision_studio_card.dart';
import 'voice_foley_card.dart';

/// Unified Pro Studio Labs launcher mounting all interactive offline creator
/// cards including Story Studio, Multi-Roll, VFX, Broadcast QA, Next-Gen Vision,
/// Next-Gen Audio, and 3DGS & Zero-Shot Lip-Sync.
class ProStudioLabsSheet extends StatefulWidget {
  const ProStudioLabsSheet({
    super.key,
    required this.engine,
    required this.l10n,
    required this.palette,
  });

  final CapStudioEngineService engine;
  final CapStudioL10n l10n;
  final StudioPalette palette;

  @override
  State<ProStudioLabsSheet> createState() => _ProStudioLabsSheetState();
}

class _ProStudioLabsSheetState extends State<ProStudioLabsSheet> {
  int _selectedLab = 0;

  static const List<String> _labLabels = <String>[
    'Story Studio',
    'Multi-Roll',
    'Magic Erase FX',
    'Transitions v2',
    'Voice & Foley',
    'Brush Canvas',
    'Broadcast & QA Suite',
    'Review & Motion',
    'Optics & Delivery',
    'Neural & Perceptual',
    'Next-Gen Vision',
    'Next-Gen Audio',
    '3DGS & Lip-Sync',
    'Creator Polish',
  ];

  @override
  Widget build(BuildContext context) {
    final StudioPalette p = widget.palette;
    return Container(
      padding: const EdgeInsets.all(12),
      decoration: BoxDecoration(
        color: p.surface,
        border: Border.all(color: p.border),
        borderRadius: BorderRadius.circular(12),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        mainAxisSize: MainAxisSize.min,
        children: <Widget>[
          Semantics(
            header: true,
            child: Text(
              'Pro Studio Labs',
              style: TextStyle(
                color: p.secondaryText,
                fontWeight: FontWeight.w700,
                fontSize: 13,
              ),
            ),
          ),
          const SizedBox(height: 8),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: <Widget>[
              for (int i = 0; i < _labLabels.length; i++)
                ChoiceChip(
                  key: ValueKey<String>('pro_studio_lab_chip_$i'),
                  label: Text(_labLabels[i], style: const TextStyle(fontSize: 11)),
                  selected: _selectedLab == i,
                  onSelected: (_) => setState(() => _selectedLab = i),
                ),
            ],
          ),
          const SizedBox(height: 10),
          _buildActiveLab(),
        ],
      ),
    );
  }

  Widget _buildActiveLab() {
    final String localeCode = widget.l10n.localeCode;
    switch (_selectedLab) {
      case 0:
        return LayoutBuilder(
          builder: (BuildContext _, BoxConstraints box) {
            final double h = box.maxHeight.isFinite
                ? math.min(320.0, math.max(120.0, box.maxHeight - 16.0))
                : 320.0;
            return SizedBox(
              height: h,
              child: StoryStudioScreen(
                engineService: widget.engine,
                initialLocale: localeCode,
              ),
            );
          },
        );
      case 1:
        return MultiRollDirectorCard(
          engine: widget.engine,
          localeCode: localeCode,
        );
      case 2:
        return MagicEraseFxCard(
          engine: widget.engine,
          localeCode: localeCode,
        );
      case 3:
        return TransitionsGalleryV2Card(
          engine: widget.engine,
          l10n: widget.l10n,
        );
      case 4:
        return VoiceFoleyCard(
          engine: widget.engine,
          l10n: widget.l10n,
        );
      case 5:
        return MagicEraseBrushCanvasCard(
          engine: widget.engine,
          localeCode: localeCode,
        );
      case 6:
        return M34M37StudioSuiteCard(
          engine: widget.engine,
          l10n: widget.l10n,
        );
      case 7:
        return M38NextGenStudioCard(
          engine: widget.engine,
          l10n: widget.l10n,
        );
      case 8:
        return M39ProStudioCard(
          engine: widget.engine,
          l10n: widget.l10n,
        );
      case 9:
        return M40NextGenStudioCard(
          engine: widget.engine,
          l10n: widget.l10n,
        );
      case 10:
        return NextGenVisionStudioCard(
          engine: widget.engine,
          l10n: widget.l10n,
          palette: widget.palette,
        );
      case 11:
        return NextGenAudioStudioCard(
          engine: widget.engine,
          l10n: widget.l10n,
          palette: widget.palette,
        );
      case 12:
        return NextGen3dLipSyncStudioCard(
          engine: widget.engine,
          l10n: widget.l10n,
          palette: widget.palette,
        );
      default:
        return CreatorPolishStudioCard(
          engine: widget.engine,
          l10n: widget.l10n,
          palette: widget.palette,
        );
    }
  }
}
