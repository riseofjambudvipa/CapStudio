// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import '../../../../../../app/theme.dart';

/// Preset definition for inter-scene video cut transitions.
class TransitionPreset {
  final String id;
  final String name;
  final bool isNew;
  final IconData icon;
  final String description;

  const TransitionPreset({
    required this.id,
    required this.name,
    this.isNew = false,
    required this.icon,
    this.description = '',
  });
}

/// Catalog of scene-to-scene cutaway and camera transitions.
const List<TransitionPreset> kTransitionPresets = [
  TransitionPreset(
    id: 'none',
    name: 'None',
    isNew: false,
    icon: Icons.close,
    description: 'Direct cut without transition effect',
  ),
  TransitionPreset(
    id: 'slide_in_top',
    name: 'Slide In Top',
    isNew: true,
    icon: Icons.arrow_downward,
    description: 'Incoming scene slides in from top',
  ),
  TransitionPreset(
    id: 'slide_in_bottom',
    name: 'Slide In Bottom',
    isNew: true,
    icon: Icons.arrow_upward,
    description: 'Incoming scene slides in from bottom',
  ),
  TransitionPreset(
    id: 'slide_in_left',
    name: 'Slide In Left',
    isNew: false,
    icon: Icons.arrow_forward,
    description: 'Incoming scene slides in from left',
  ),
  TransitionPreset(
    id: 'slide_in_right',
    name: 'Slide In Right',
    isNew: true,
    icon: Icons.arrow_back,
    description: 'Incoming scene slides in from right',
  ),
  TransitionPreset(
    id: 'zoom_blur_in',
    name: 'Zoom Blur In',
    isNew: true,
    icon: Icons.zoom_in_map,
    description: 'Radial blur zoom punch into scene',
  ),
  TransitionPreset(
    id: 'zoom_blur_out',
    name: 'Zoom Blur Out',
    isNew: false,
    icon: Icons.zoom_out_map,
    description: 'Radial blur zoom pull out of scene',
  ),
  TransitionPreset(
    id: 'shake_blur',
    name: 'Shake Blur',
    isNew: true,
    icon: Icons.vibration,
    description: 'Organic impact camera shake transition',
  ),
  TransitionPreset(
    id: 'fire_wipe',
    name: 'Fire Wipe',
    isNew: false,
    icon: Icons.local_fire_department_outlined,
    description: 'Warm flame wipe transition',
  ),
  TransitionPreset(
    id: 'paper_tear',
    name: 'Paper Tear',
    isNew: false,
    icon: Icons.content_cut,
    description: 'Textured paper rip reveal',
  ),
  TransitionPreset(
    id: 'paper_slide',
    name: 'Paper Slide',
    isNew: false,
    icon: Icons.layers_outlined,
    description: 'Dynamic paper sheet sliding cut',
  ),
  TransitionPreset(
    id: 'retro_filter',
    name: 'Retro Filter',
    isNew: false,
    icon: Icons.camera_roll_outlined,
    description: 'Vintage 80s film wash transition',
  ),
  TransitionPreset(
    id: 'film_burn',
    name: 'Film Burn',
    isNew: false,
    icon: Icons.wb_incandescent_outlined,
    description: 'Cinematic warm lens flare burn',
  ),
  TransitionPreset(
    id: 'vhs',
    name: 'VHS',
    isNew: false,
    icon: Icons.videocam_outlined,
    description: 'Analog VHS tape tracking distortion',
  ),
  TransitionPreset(
    id: 'swipe_light',
    name: 'Swipe Light',
    isNew: false,
    icon: Icons.flash_on_outlined,
    description: 'Prismatic light beam horizontal sweep',
  ),
  TransitionPreset(
    id: 'dissolve',
    name: 'Dissolve',
    isNew: false,
    icon: Icons.blur_linear,
    description: 'Smooth cross-fade dissolve',
  ),
  TransitionPreset(
    id: 'glitch',
    name: 'Glitch',
    isNew: false,
    icon: Icons.broken_image_outlined,
    description: 'Digital RGB split displacement cut',
  ),
];

/// Transition Explorer & Selector Panel matching viral short-form studio editors.
class TransitionsGalleryView extends StatefulWidget {
  final int boundaryIndex;
  final String currentTransitionId;
  final ValueChanged<String> onSelectTransition;
  final VoidCallback onBack;
  final VoidCallback onApply;

  const TransitionsGalleryView({
    super.key,
    required this.boundaryIndex,
    required this.currentTransitionId,
    required this.onSelectTransition,
    required this.onBack,
    required this.onApply,
  });

  @override
  State<TransitionsGalleryView> createState() => _TransitionsGalleryViewState();
}

class _TransitionsGalleryViewState extends State<TransitionsGalleryView> {
  late String _selectedId;

  @override
  void initState() {
    super.initState();
    _selectedId = widget.currentTransitionId.isNotEmpty ? widget.currentTransitionId : 'paper_slide';
  }

  void _chooseTransition(String id) {
    setState(() => _selectedId = id);
    widget.onSelectTransition(id);
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      backgroundColor: Colors.transparent,
      body: Column(
        children: [
          // ── Header Bar ──────────────────────────────────────────────────────
          Container(
            padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 12),
            decoration: BoxDecoration(
              color: AppTheme.cardBgElevated.withValues(alpha: 0.35),
              border: Border(bottom: BorderSide(color: AppTheme.borderGlass)),
            ),
            child: Row(
              children: [
                InkWell(
                  onTap: widget.onBack,
                  borderRadius: BorderRadius.circular(8),
                  child: Padding(
                    padding: const EdgeInsets.all(4.0),
                    child: Icon(Icons.arrow_back_ios_new, size: 15, color: AppTheme.primaryText),
                  ),
                ),
                const SizedBox(width: 8),
                Text(
                  'Transition',
                  style: TextStyle(
                    fontSize: 16,
                    fontWeight: FontWeight.bold,
                    color: AppTheme.primaryText,
                  ),
                ),
                const SizedBox(width: 8),
                Container(
                  padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                  decoration: BoxDecoration(
                    color: AppTheme.surfaceDim,
                    borderRadius: BorderRadius.circular(4),
                  ),
                  child: Text(
                    'Cut ${(widget.boundaryIndex + 1)}',
                    style: TextStyle(fontSize: 11, color: AppTheme.mutedText),
                  ),
                ),
                const Spacer(),
                ElevatedButton(
                  onPressed: widget.onApply,
                  style: ElevatedButton.styleFrom(
                    backgroundColor: AppTheme.accentOrange,
                    foregroundColor: Colors.white,
                    elevation: 0,
                    padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16)),
                  ),
                  child: const Text('Apply', style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold)),
                ),
              ],
            ),
          ),

          // ── Transition Grid ─────────────────────────────────────────────────
          Expanded(
            child: GridView.builder(
              padding: const EdgeInsets.all(14),
              itemCount: kTransitionPresets.length,
              gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(
                crossAxisCount: 3,
                crossAxisSpacing: 10,
                mainAxisSpacing: 12,
                childAspectRatio: 0.68,
              ),
              itemBuilder: (context, i) {
                final preset = kTransitionPresets[i];
                final isSelected = _selectedId == preset.id;
                return _buildTransitionCard(preset, isSelected);
              },
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildTransitionCard(TransitionPreset preset, bool isSelected) {
    return InkWell(
      onTap: () => _chooseTransition(preset.id),
      borderRadius: BorderRadius.circular(10),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.center,
        children: [
          // 9:16 Vertical Card Box
          Expanded(
            child: Container(
              decoration: BoxDecoration(
                color: isSelected
                    ? AppTheme.accentOrange.withValues(alpha: 0.12)
                    : AppTheme.cardBgElevated,
                borderRadius: BorderRadius.circular(10),
                border: Border.all(
                  color: isSelected ? AppTheme.accentOrange : AppTheme.borderGlass,
                  width: isSelected ? 2.0 : 1.0,
                ),
              ),
              child: Stack(
                fit: StackFit.expand,
                alignment: Alignment.center,
                children: [
                  // Stylized card backdrop with icon
                  Container(
                    margin: const EdgeInsets.all(4),
                    decoration: BoxDecoration(
                      color: AppTheme.surfaceDim,
                      borderRadius: BorderRadius.circular(6),
                    ),
                    alignment: Alignment.center,
                    child: Icon(
                      preset.icon,
                      size: 26,
                      color: isSelected ? AppTheme.accentOrange : AppTheme.secondaryText,
                    ),
                  ),

                  // "New" Pill Badge on Top Right
                  if (preset.isNew)
                    Positioned(
                      top: 8,
                      right: 8,
                      child: Container(
                        padding: const EdgeInsets.symmetric(horizontal: 5, vertical: 1.5),
                        decoration: BoxDecoration(
                          color: Colors.black.withValues(alpha: 0.75),
                          borderRadius: BorderRadius.circular(4),
                        ),
                        child: const Text(
                          'New',
                          style: TextStyle(
                            color: Colors.white,
                            fontSize: 8.5,
                            fontWeight: FontWeight.bold,
                          ),
                        ),
                      ),
                    ),

                  // Selected Checkmark Pill
                  if (isSelected)
                    Positioned(
                      bottom: 8,
                      right: 8,
                      child: Container(
                        padding: const EdgeInsets.all(2),
                        decoration: BoxDecoration(
                          shape: BoxShape.circle,
                          color: AppTheme.accentOrange,
                        ),
                        child: const Icon(Icons.check, size: 12, color: Colors.white),
                      ),
                    ),
                ],
              ),
            ),
          ),
          const SizedBox(height: 6),
          // Preset Name Label
          Text(
            preset.name,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            textAlign: TextAlign.center,
            style: TextStyle(
              fontSize: 10.5,
              fontWeight: isSelected ? FontWeight.bold : FontWeight.w500,
              color: isSelected ? AppTheme.accentOrange : AppTheme.primaryText,
            ),
          ),
        ],
      ),
    );
  }
}
