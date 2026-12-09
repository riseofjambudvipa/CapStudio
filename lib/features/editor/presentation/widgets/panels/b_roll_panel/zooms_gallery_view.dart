// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import '../../../../../../app/theme.dart';
import '../../../../../../core/database/schemas/word.dart';

/// Preset definition for camera zoom animations.
class ZoomPreset {
  final String id;
  final String name;
  final String category; // 'Zoom In', 'Zoom Out', 'Loop', 'Multi Step Zooms'
  final String description;
  final IconData icon;
  final double scale;

  const ZoomPreset({
    required this.id,
    required this.name,
    required this.category,
    required this.description,
    required this.icon,
    required this.scale,
  });
}

/// Catalog of cinematic zoom presets matching professional video studio tools.
const List<ZoomPreset> kZoomPresets = [
  // Zoom In
  ZoomPreset(
    id: 'zoom_fast',
    name: 'Zoom Fast',
    category: 'Zoom In',
    description: '1.35x rapid linear punch-in',
    icon: Icons.zoom_in,
    scale: 1.35,
  ),
  ZoomPreset(
    id: 'crash_zoom',
    name: 'Crash Zoom',
    category: 'Zoom In',
    description: '2.0x dramatic snap zoom',
    icon: Icons.filter_center_focus,
    scale: 2.0,
  ),
  ZoomPreset(
    id: 'steady_in',
    name: 'Steady In',
    category: 'Zoom In',
    description: '1.15x slow, continuous push-in',
    icon: Icons.crop_free,
    scale: 1.15,
  ),

  // Zoom Out
  ZoomPreset(
    id: 'crash_zoom_out',
    name: 'Crash Zoom Out',
    category: 'Zoom Out',
    description: '2.0x snap zoom out to wide',
    icon: Icons.zoom_out,
    scale: 0.85,
  ),
  ZoomPreset(
    id: 'steady_out',
    name: 'Steady Out',
    category: 'Zoom Out',
    description: '1.15x slow drift zoom out',
    icon: Icons.fullscreen_exit,
    scale: 0.90,
  ),

  // Loop
  ZoomPreset(
    id: 'fast_hold',
    name: 'Fast Hold',
    category: 'Loop',
    description: 'Rhythmic pulsing punch',
    icon: Icons.speed,
    scale: 1.25,
  ),
  ZoomPreset(
    id: 'smooth_hold',
    name: 'Smooth Hold',
    category: 'Loop',
    description: 'Subtle breathing hold (Default)',
    icon: Icons.all_inclusive,
    scale: 1.12,
  ),
  ZoomPreset(
    id: 'camera_shake',
    name: 'Camera Shake',
    category: 'Loop',
    description: 'Handheld organic camera movement',
    icon: Icons.vibration,
    scale: 1.08,
  ),

  // Multi Step Zooms
  ZoomPreset(
    id: 'step_in_out',
    name: 'Step In-Out',
    category: 'Multi Step Zooms',
    description: 'Step in on keyword then return',
    icon: Icons.compare_arrows,
    scale: 1.30,
  ),
  ZoomPreset(
    id: 'dynamic_arc',
    name: 'Dynamic Arc',
    category: 'Multi Step Zooms',
    description: 'Curved zoom arc with pan',
    icon: Icons.architecture,
    scale: 1.22,
  ),
  ZoomPreset(
    id: 'pulse',
    name: 'Pulse',
    category: 'Multi Step Zooms',
    description: 'Subtle emphasis pulse',
    icon: Icons.grain,
    scale: 1.18,
  ),
];

/// Catalog of B-roll cutaway zoom and camera motion presets.
const List<ZoomPreset> kBRollZoomPresets = [
  ZoomPreset(
    id: 'none',
    name: 'None',
    category: 'B-roll zoom',
    description: 'No motion',
    icon: Icons.close,
    scale: 1.0,
  ),
  ZoomPreset(
    id: 'crash_zoom',
    name: 'Crash Zoom',
    category: 'B-roll zoom',
    description: '2.0x dramatic snap zoom',
    icon: Icons.filter_center_focus,
    scale: 2.0,
  ),
  ZoomPreset(
    id: 'crash_zoom_out',
    name: 'Crash Zoom Out',
    category: 'B-roll zoom',
    description: '2.0x snap zoom out',
    icon: Icons.zoom_out,
    scale: 0.85,
  ),
  ZoomPreset(
    id: 'smooth_in',
    name: 'Smooth In',
    category: 'B-roll zoom',
    description: 'Smooth progressive zoom in',
    icon: Icons.zoom_in,
    scale: 1.25,
  ),
  ZoomPreset(
    id: 'smooth_out',
    name: 'Smooth Out',
    category: 'B-roll zoom',
    description: 'Smooth progressive zoom out',
    icon: Icons.zoom_out_map,
    scale: 0.88,
  ),
  ZoomPreset(
    id: 'steady_in',
    name: 'Steady In',
    category: 'B-roll zoom',
    description: 'Slow continuous push-in',
    icon: Icons.crop_free,
    scale: 1.15,
  ),
  ZoomPreset(
    id: 'steady_out',
    name: 'Steady Out',
    category: 'B-roll zoom',
    description: 'Slow continuous drift out',
    icon: Icons.fullscreen_exit,
    scale: 0.90,
  ),
  ZoomPreset(
    id: 'slide_top',
    name: 'Slide Top',
    category: 'B-roll zoom',
    description: 'Pan upwards motion',
    icon: Icons.arrow_upward,
    scale: 1.10,
  ),
  ZoomPreset(
    id: 'slide_bottom',
    name: 'Slide Bottom',
    category: 'B-roll zoom',
    description: 'Pan downwards motion',
    icon: Icons.arrow_downward,
    scale: 1.10,
  ),
  ZoomPreset(
    id: 'slide_left',
    name: 'Slide Left',
    category: 'B-roll zoom',
    description: 'Pan leftwards motion',
    icon: Icons.arrow_back,
    scale: 1.10,
  ),
  ZoomPreset(
    id: 'slide_right',
    name: 'Slide Right',
    category: 'B-roll zoom',
    description: 'Pan rightwards motion',
    icon: Icons.arrow_forward,
    scale: 1.10,
  ),
];

/// Full-panel Zooms Explorer & Preset Picker.
/// Allows selecting and applying cinematic camera zooms to transcript scenes.
class ZoomsGalleryView extends StatefulWidget {
  final ({double startTime, double endTime, String text, List<WordSchema> words})? scene;
  final int? sceneIndex;
  final String currentZoomId;
  final ValueChanged<String> onSelectZoom;
  final VoidCallback onBack;
  final VoidCallback onApply;
  final bool isBRollZoom;

  const ZoomsGalleryView({
    super.key,
    this.scene,
    this.sceneIndex,
    required this.currentZoomId,
    required this.onSelectZoom,
    required this.onBack,
    required this.onApply,
    this.isBRollZoom = false,
  });

  @override
  State<ZoomsGalleryView> createState() => _ZoomsGalleryViewState();
}

class _ZoomsGalleryViewState extends State<ZoomsGalleryView> {
  late String _selectedId;

  @override
  void initState() {
    super.initState();
    _selectedId = widget.currentZoomId.isNotEmpty
        ? widget.currentZoomId
        : (widget.isBRollZoom ? 'smooth_in' : 'smooth_hold');
  }

  void _choosePreset(String id) {
    setState(() => _selectedId = id);
    widget.onSelectZoom(id);
  }

  @override
  Widget build(BuildContext context) {
    final categories = ['Zoom In', 'Zoom Out', 'Loop', 'Multi Step Zooms'];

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
                  widget.isBRollZoom ? 'B-roll zoom' : 'Zooms',
                  style: TextStyle(
                    fontSize: 16,
                    fontWeight: FontWeight.bold,
                    color: AppTheme.primaryText,
                  ),
                ),
                if (widget.sceneIndex != null) ...[
                  const SizedBox(width: 8),
                  Container(
                    padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                    decoration: BoxDecoration(
                      color: AppTheme.surfaceDim,
                      borderRadius: BorderRadius.circular(4),
                    ),
                    child: Text(
                      'Scene ${(widget.sceneIndex! + 1)}',
                      style: TextStyle(fontSize: 11, color: AppTheme.mutedText),
                    ),
                  ),
                ],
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

          // ── Body Scrollable Content ─────────────────────────────────────────
          Expanded(
            child: widget.isBRollZoom
                ? GridView.builder(
                    padding: const EdgeInsets.all(14),
                    itemCount: kBRollZoomPresets.length,
                    gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(
                      crossAxisCount: 3,
                      crossAxisSpacing: 10,
                      mainAxisSpacing: 10,
                      childAspectRatio: 0.78,
                    ),
                    itemBuilder: (context, i) {
                      final preset = kBRollZoomPresets[i];
                      final isSelected = _selectedId == preset.id;
                      return _buildPresetTile(preset, isSelected);
                    },
                  )
                : ListView(
                    padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 14),
                    children: [
                      // 1. None Option
                      _buildNoneCard(),
                      const SizedBox(height: 16),

                      // 2. Preset Categories
                      for (final cat in categories) ...[
                        _buildCategorySection(
                          title: cat,
                          presets: kZoomPresets.where((p) => p.category == cat).toList(),
                        ),
                        const SizedBox(height: 16),
                      ],
                    ],
                  ),
          ),
        ],
      ),
    );
  }

  Widget _buildNoneCard() {
    final isSelected = _selectedId == 'none' || _selectedId.isEmpty;
    return InkWell(
      onTap: () => _choosePreset('none'),
      borderRadius: BorderRadius.circular(10),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 12),
        decoration: BoxDecoration(
          color: isSelected
              ? AppTheme.accentOrange.withValues(alpha: 0.12)
              : AppTheme.cardBgElevated,
          borderRadius: BorderRadius.circular(10),
          border: Border.all(
            color: isSelected ? AppTheme.accentOrange : AppTheme.borderGlass,
            width: isSelected ? 1.5 : 1.0,
          ),
        ),
        child: Row(
          children: [
            Container(
              width: 36,
              height: 36,
              decoration: BoxDecoration(
                shape: BoxShape.circle,
                color: AppTheme.surfaceDim,
                border: Border.all(color: AppTheme.borderGlass),
              ),
              child: Icon(Icons.block, size: 18, color: AppTheme.secondaryText),
            ),
            const SizedBox(width: 12),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    'None',
                    style: TextStyle(
                      fontSize: 13,
                      fontWeight: FontWeight.bold,
                      color: isSelected ? AppTheme.accentOrange : AppTheme.primaryText,
                    ),
                  ),
                  const SizedBox(height: 2),
                  Text(
                    'No zoom or camera movement on this scene',
                    style: TextStyle(fontSize: 11, color: AppTheme.mutedText),
                  ),
                ],
              ),
            ),
            if (isSelected)
              Icon(Icons.check_circle, size: 18, color: AppTheme.accentOrange),
          ],
        ),
      ),
    );
  }

  Widget _buildCategorySection({
    required String title,
    required List<ZoomPreset> presets,
  }) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          title,
          style: TextStyle(
            fontSize: 13,
            fontWeight: FontWeight.bold,
            color: AppTheme.primaryText,
          ),
        ),
        const SizedBox(height: 10),
        GridView.builder(
          shrinkWrap: true,
          physics: const NeverScrollableScrollPhysics(),
          itemCount: presets.length,
          gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(
            crossAxisCount: 3,
            crossAxisSpacing: 10,
            mainAxisSpacing: 10,
            childAspectRatio: 0.95,
          ),
          itemBuilder: (context, i) {
            final preset = presets[i];
            final isSelected = _selectedId == preset.id;
            return _buildPresetTile(preset, isSelected);
          },
        ),
      ],
    );
  }

  Widget _buildPresetTile(ZoomPreset preset, bool isSelected) {
    return InkWell(
      onTap: () => _choosePreset(preset.id),
      borderRadius: BorderRadius.circular(10),
      child: Container(
        decoration: BoxDecoration(
          color: isSelected
              ? AppTheme.accentOrange.withValues(alpha: 0.12)
              : AppTheme.cardBgElevated,
          borderRadius: BorderRadius.circular(10),
          border: Border.all(
            color: isSelected ? AppTheme.accentOrange : AppTheme.borderGlass,
            width: isSelected ? 1.8 : 1.0,
          ),
        ),
        padding: const EdgeInsets.all(8),
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            // Preview visual box
            Expanded(
              child: Container(
                width: double.infinity,
                decoration: BoxDecoration(
                  color: AppTheme.surfaceDim,
                  borderRadius: BorderRadius.circular(6),
                  border: Border.all(
                    color: isSelected
                        ? AppTheme.accentOrange.withValues(alpha: 0.5)
                        : AppTheme.borderGlass,
                  ),
                ),
                child: Stack(
                  alignment: Alignment.center,
                  children: [
                    Icon(
                      preset.icon,
                      size: 24,
                      color: isSelected ? AppTheme.accentOrange : AppTheme.secondaryText,
                    ),
                    if (isSelected)
                      Positioned(
                        top: 4,
                        right: 4,
                        child: Container(
                          padding: const EdgeInsets.all(2),
                          decoration: BoxDecoration(
                            shape: BoxShape.circle,
                            color: AppTheme.accentOrange,
                          ),
                          child: const Icon(Icons.check, size: 10, color: Colors.white),
                        ),
                      ),
                  ],
                ),
              ),
            ),
            const SizedBox(height: 6),
            Text(
              preset.name,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                fontSize: 11,
                fontWeight: isSelected ? FontWeight.bold : FontWeight.w500,
                color: isSelected ? AppTheme.accentOrange : AppTheme.primaryText,
              ),
            ),
          ],
        ),
      ),
    );
  }
}
