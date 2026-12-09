import '../../../../../../core/logger/logger_service.dart';
// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'dart:async';
import 'dart:convert';
import 'package:file_picker/file_picker.dart';
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/material.dart';
import '../../../../../../app/theme.dart';
import '../../../../../../core/database/schemas/word.dart';
import '../../../../../../core/video/b_roll_models.dart';
import '../../../../../../core/video/stock_media_service.dart';

/// In-panel Stock Media Picker View (1:1 with reference live media explorer).
///
/// Features:
/// - Top header with `← Back` and `B-rolls` title
/// - Media sub-tabs: `Video Stock`, `Image Stock`, `AI Generated`, `My Assets`
/// - Filter chips: `🔥 Trendy`, `Free`, `Premium`, and thematic tags
/// - Search bar prefilled with context query from the active scene
/// - 3-column vertical portrait (9:16) video & photo card grid with duration badges
/// - Support for attaching media as either Full-bleed Cutaway or Picture-in-Picture (PiP)
class StockMediaPickerView extends StatefulWidget {
  final ({double startTime, double endTime, String text, List<WordSchema> words}) scene;
  final void Function(BRollStockItem item, {bool isPictureInPicture}) onMediaSelected;
  final VoidCallback onBack;
  final String initialTab;
  final String? initialQuery;

  const StockMediaPickerView({
    super.key,
    required this.scene,
    required this.onMediaSelected,
    required this.onBack,
    this.initialTab = 'video',
    this.initialQuery,
  });

  @override
  State<StockMediaPickerView> createState() => _StockMediaPickerViewState();
}

class _StockMediaPickerViewState extends State<StockMediaPickerView> {
  final TextEditingController _searchCtrl = TextEditingController();
  late String _selectedTab; // 'video' | 'image' | 'ai' | 'assets'
  String _selectedFilter = '🔥 Trendy';
  String _query = '';
  Timer? _debounceTimer;
  List<BRollStockItem> _items = [];
  bool _isLoading = false;
  String _aiSubMode = 'broll'; // 'broll' | 'image'
  bool _isGeneratingAi = false;

  final List<String> _filters = [
    '🔥 Trendy',
    'Cinematic',
    'Creative',
    'Ideas',
    'Focus',
    'Craft',
    'Tech',
    'Business',
    'Growth',
    'Nature',
    'Lifestyle',
  ];

  @override
  void initState() {
    super.initState();
    _selectedTab = widget.initialTab;

    // Prefill context query from initialQuery or first meaningful scene word (> 4 characters)
    if (widget.initialQuery != null && widget.initialQuery!.trim().isNotEmpty) {
      _query = widget.initialQuery!.trim();
      _searchCtrl.text = _query;
    } else {
      final meaningfulWords = widget.scene.words
          .map((w) => (w.text ?? '').toLowerCase().replaceAll(RegExp(r'[^a-zA-Z]'), ''))
          .where((w) => w.length > 4)
          .toList();
      if (meaningfulWords.isNotEmpty) {
        _query = meaningfulWords.first;
        _searchCtrl.text = _query;
      }
    }
    _loadMedia();
  }

  @override
  void dispose() {
    _debounceTimer?.cancel();
    _searchCtrl.dispose();
    super.dispose();
  }

  void _triggerSearch() {
    _debounceTimer?.cancel();
    _debounceTimer = Timer(const Duration(milliseconds: 300), _loadMedia);
  }

  Future<void> _loadMedia() async {
    if (!mounted) return;
    setState(() => _isLoading = true);
    try {
      final mediaType = _selectedTab == 'video'
          ? 'video'
          : (_selectedTab == 'image' ? 'image' : 'all');
      final effectiveQuery = _selectedTab == 'ai' && !_query.toLowerCase().contains('ai')
          ? 'ai $_query'.trim()
          : _query;

      final results = await StockMediaService.instance.searchMedia(
        query: effectiveQuery,
        mediaType: mediaType,
        category: _selectedFilter,
      );
      if (mounted) {
        setState(() {
          _items = results;
          _isLoading = false;
        });
      }
    } catch (_) {
      if (mounted) {
        setState(() => _isLoading = false);
      }
    }
  }

  Future<void> _pickCustomAssetFile() async {
    try {
      final res = await FilePicker.pickFiles(
        type: FileType.custom,
        allowedExtensions: ['mp4', 'mov', 'webm', 'png', 'jpg', 'jpeg', 'webp', 'gif'],
      );
      if (res != null && res.files.isNotEmpty) {
        final f = res.files.first;
        final name = f.name;
        final lower = name.toLowerCase();
        final isImage = lower.endsWith('.png') ||
            lower.endsWith('.jpg') ||
            lower.endsWith('.jpeg') ||
            lower.endsWith('.webp') ||
            lower.endsWith('.gif');
        String? path = kIsWeb ? f.name : f.path;
        if (kIsWeb && isImage) {
          final fileBytes = await f.readAsBytes();
          final mime = lower.endsWith('.png')
              ? 'image/png'
              : (lower.endsWith('.webp')
                  ? 'image/webp'
                  : (lower.endsWith('.gif') ? 'image/gif' : 'image/jpeg'));
          path = 'data:$mime;base64,${base64Encode(fileBytes)}';
        }
        if (path == null) return;
        final item = BRollStockItem(
          id: 'custom_${DateTime.now().millisecondsSinceEpoch}',
          title: name,
          category: 'My Assets',
          type: isImage ? 'image' : 'video',
          thumbnailUrl: path,
          mediaUrl: path,
          defaultDuration: 3.5,
          tags: ['custom', 'upload', 'asset'],
        );
        widget.onMediaSelected(item, isPictureInPicture: false);
      }
    } catch (e) { LoggerService.instance.debug('Non-fatal fallback catch: $e'); }
  }

  @override
  Widget build(BuildContext context) {
    final displayItems = _items;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        // 1. Header: Back button + B-rolls title
        Padding(
          padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
          child: Row(
            children: [
              InkWell(
                onTap: widget.onBack,
                borderRadius: BorderRadius.circular(16),
                child: Container(
                  width: 30,
                  height: 30,
                  alignment: Alignment.center,
                  decoration: BoxDecoration(
                    color: AppTheme.surfaceDim,
                    shape: BoxShape.circle,
                    border: Border.all(color: AppTheme.borderGlass),
                  ),
                  child: Icon(Icons.arrow_back, size: 16, color: AppTheme.primaryText),
                ),
              ),
              const SizedBox(width: 10),
              Text(
                'B-rolls',
                style: TextStyle(
                  fontSize: 14,
                  fontWeight: FontWeight.bold,
                  color: AppTheme.primaryText,
                ),
              ),
            ],
          ),
        ),

        // 2. Media Type Sub-Tabs (Video Stock, Image Stock, AI Generated, My Assets)
        Padding(
          padding: const EdgeInsets.symmetric(horizontal: 14),
          child: SingleChildScrollView(
            scrollDirection: Axis.horizontal,
            child: Row(
              children: [
                _buildSubTab('video', 'Video Stock'),
                const SizedBox(width: 16),
                _buildSubTab('image', 'Image Stock'),
                const SizedBox(width: 16),
                _buildSubTab('ai', 'AI Generated'),
                const SizedBox(width: 16),
                _buildSubTab('assets', 'My Assets'),
              ],
            ),
          ),
        ),
        const Divider(height: 1, thickness: 1),
        const SizedBox(height: 10),

        if (_selectedTab == 'ai') ...[
          _buildAiSubHeader(),
          const SizedBox(height: 10),
        ] else if (_selectedTab != 'assets') ...[
          // 3. Filter Pills (🔥 Trendy, Free, Premium, etc.)
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: 14),
            child: SizedBox(
              height: 28,
              child: ListView.separated(
                scrollDirection: Axis.horizontal,
                itemCount: _filters.length,
                separatorBuilder: (_, __) => const SizedBox(width: 6),
                itemBuilder: (context, i) {
                  final f = _filters[i];
                  final isSel = f == _selectedFilter;
                  return InkWell(
                    onTap: () {
                      setState(() => _selectedFilter = f);
                      _loadMedia();
                    },
                    borderRadius: BorderRadius.circular(14),
                    child: Container(
                      padding: const EdgeInsets.symmetric(horizontal: 12),
                      alignment: Alignment.center,
                      decoration: BoxDecoration(
                        color: isSel
                            ? (AppTheme.isDark ? AppTheme.accentOrange : Colors.black)
                            : AppTheme.surfaceDim,
                        borderRadius: BorderRadius.circular(14),
                        border: Border.all(
                          color: isSel ? AppTheme.transparent : AppTheme.borderGlass,
                        ),
                      ),
                      child: Text(
                        f,
                        style: TextStyle(
                          fontSize: 10.5,
                          fontWeight: isSel ? FontWeight.bold : FontWeight.w500,
                          color: isSel ? Colors.white : AppTheme.secondaryText,
                        ),
                      ),
                    ),
                  );
                },
              ),
            ),
          ),
          const SizedBox(height: 10),

          // 4. Search Live Content Bar
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: 14),
            child: Container(
              height: 38,
              decoration: BoxDecoration(
                color: AppTheme.surfaceDim,
                borderRadius: BorderRadius.circular(8),
                border: Border.all(color: AppTheme.borderGlass),
              ),
              child: TextField(
                controller: _searchCtrl,
                onChanged: (val) {
                  _query = val.trim();
                  _triggerSearch();
                },
                style: TextStyle(fontSize: 12, color: AppTheme.primaryText),
                decoration: InputDecoration(
                  hintText: 'Search live content...',
                  hintStyle: TextStyle(fontSize: 11.5, color: AppTheme.mutedText),
                  prefixIcon: Icon(Icons.search, size: 16, color: AppTheme.mutedText),
                  suffixIcon: _query.isNotEmpty
                      ? IconButton(
                          icon: const Icon(Icons.close, size: 14),
                          onPressed: () {
                            _searchCtrl.clear();
                            _query = '';
                            _loadMedia();
                          },
                        )
                      : null,
                  border: InputBorder.none,
                  contentPadding: const EdgeInsets.symmetric(vertical: 9),
                ),
              ),
            ),
          ),
          const SizedBox(height: 10),
        ],

        // 5. Vertical 9:16 Portrait Cards Grid
        Expanded(
          child: _selectedTab == 'assets'
              ? _buildMyAssetsView()
              : _selectedTab == 'ai'
                  ? _buildAiGeneratedContent(displayItems)
                  : _isLoading
                  ? Center(
                      child: Column(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          CircularProgressIndicator(color: AppTheme.accentOrange),
                          const SizedBox(height: 12),
                          Text(
                            'Searching stock media...',
                            style: TextStyle(fontSize: 11.5, color: AppTheme.mutedText),
                          ),
                        ],
                      ),
                    )
                  : (displayItems.isEmpty
                  ? Center(
                      child: Text(
                        'No stock media found for "$_query"',
                        style: TextStyle(fontSize: 11.5, color: AppTheme.mutedText),
                      ),
                    )
                  : GridView.builder(
                      padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 4),
                      itemCount: displayItems.length,
                      gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(
                        crossAxisCount: 3,
                        childAspectRatio: 0.65, // 9:16 portrait ratio
                        crossAxisSpacing: 8,
                        mainAxisSpacing: 8,
                      ),
                      itemBuilder: (context, i) {
                        final item = displayItems[i];
                        return _PortraitMediaCard(
                          item: item,
                          onSelect: ({bool isPictureInPicture = false}) {
                            widget.onMediaSelected(
                              item,
                              isPictureInPicture: isPictureInPicture,
                            );
                          },
                        );
                      },
                    )),
        ),
      ],
    );
  }

  Widget _buildMyAssetsView() {
    return Padding(
      padding: const EdgeInsets.all(14),
      child: Column(
        children: [
          InkWell(
            onTap: _pickCustomAssetFile,
            borderRadius: BorderRadius.circular(10),
            child: Container(
              height: 110,
              decoration: BoxDecoration(
                color: AppTheme.surfaceDim,
                borderRadius: BorderRadius.circular(10),
                border: Border.all(
                  color: AppTheme.accentOrange.withValues(alpha: 0.6),
                  width: 1.5,
                ),
              ),
              child: Center(
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Icon(Icons.cloud_upload_outlined, size: 28, color: AppTheme.accentOrange),
                    const SizedBox(height: 6),
                    Text(
                      'Upload Media From Device',
                      style: TextStyle(
                        fontSize: 12,
                        fontWeight: FontWeight.bold,
                        color: AppTheme.primaryText,
                      ),
                    ),
                    const SizedBox(height: 2),
                    Text(
                      'Supports MP4, MOV, WEBM, JPG, PNG',
                      style: TextStyle(fontSize: 10, color: AppTheme.mutedText),
                    ),
                  ],
                ),
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildSubTab(String key, String label) {
    final isSel = _selectedTab == key;
    final activeColor = AppTheme.isDark ? AppTheme.accentOrange : AppTheme.primaryText;

    return InkWell(
      onTap: () {
        setState(() => _selectedTab = key);
        _loadMedia();
      },
      child: Container(
        padding: const EdgeInsets.only(bottom: 8),
        decoration: BoxDecoration(
          border: Border(
            bottom: BorderSide(
              color: isSel ? activeColor : Colors.transparent,
              width: 2,
            ),
          ),
        ),
        child: Text(
          label,
          style: TextStyle(
            fontSize: 12,
            fontWeight: isSel ? FontWeight.bold : FontWeight.w500,
            color: isSel ? activeColor : AppTheme.secondaryText,
          ),
        ),
      ),
    );
  }

  Widget _buildAiSubHeader() {
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 14),
      child: Row(
        children: [
          _buildPillBadge(
            label: 'AI B-rolls',
            isSelected: _aiSubMode == 'broll',
            onTap: () => setState(() => _aiSubMode = 'broll'),
          ),
          const SizedBox(width: 8),
          _buildPillBadge(
            label: 'AI Images',
            isSelected: _aiSubMode == 'image',
            onTap: () => setState(() => _aiSubMode = 'image'),
          ),
        ],
      ),
    );
  }

  Widget _buildPillBadge({
    required String label,
    required bool isSelected,
    required VoidCallback onTap,
  }) {
    return InkWell(
      onTap: onTap,
      borderRadius: BorderRadius.circular(14),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 6),
        decoration: BoxDecoration(
          color: isSelected
              ? (AppTheme.isDark ? AppTheme.accentOrange : Colors.black)
              : AppTheme.surfaceDim,
          borderRadius: BorderRadius.circular(14),
          border: Border.all(
            color: isSelected ? AppTheme.transparent : AppTheme.borderGlass,
          ),
        ),
        child: Text(
          label,
          style: TextStyle(
            fontSize: 11,
            fontWeight: isSelected ? FontWeight.bold : FontWeight.w500,
            color: isSelected ? Colors.white : AppTheme.secondaryText,
          ),
        ),
      ),
    );
  }

  Widget _buildAiGeneratedContent(List<BRollStockItem> displayItems) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        // Top AI Generator card matching 1:1 reference
        Padding(
          padding: const EdgeInsets.symmetric(horizontal: 14),
          child: InkWell(
            onTap: () {
              setState(() => _isGeneratingAi = !_isGeneratingAi);
            },
            borderRadius: BorderRadius.circular(10),
            child: Container(
              width: double.infinity,
              padding: const EdgeInsets.symmetric(vertical: 22, horizontal: 16),
              decoration: BoxDecoration(
                color: AppTheme.surfaceDim,
                borderRadius: BorderRadius.circular(10),
                border: Border.all(
                  color: AppTheme.borderGlass,
                  width: 1,
                ),
              ),
              child: Center(
                child: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Icon(
                      Icons.auto_awesome,
                      size: 15,
                      color: AppTheme.accentOrange,
                    ),
                    const SizedBox(width: 8),
                    Text(
                      _isGeneratingAi
                          ? 'Generating your AI ${_aiSubMode == 'broll' ? 'B-roll' : 'Image'}...'
                          : 'Generating your AI ${_aiSubMode == 'broll' ? 'B-roll' : 'Image'} ...',
                      style: TextStyle(
                        fontSize: 12,
                        fontWeight: FontWeight.w600,
                        color: AppTheme.accentOrange,
                      ),
                    ),
                  ],
                ),
              ),
            ),
          ),
        ),
        const SizedBox(height: 16),

        // Section Title: AI B-rolls Generated
        Padding(
          padding: const EdgeInsets.symmetric(horizontal: 14),
          child: Row(
            children: [
              Text(
                'AI ${_aiSubMode == 'broll' ? 'B-rolls' : 'Images'} Generated',
                style: TextStyle(
                  fontSize: 11.5,
                  fontWeight: FontWeight.bold,
                  color: AppTheme.primaryText,
                ),
              ),
              const SizedBox(width: 4),
              Icon(
                Icons.keyboard_arrow_down,
                size: 14,
                color: AppTheme.mutedText,
              ),
            ],
          ),
        ),
        const SizedBox(height: 8),

        // Grid of 9:16 portrait generated media cards
        Expanded(
          child: displayItems.isEmpty
              ? Center(
                  child: Text(
                    'No AI ${_aiSubMode == 'broll' ? 'B-rolls' : 'Images'} generated yet',
                    style: TextStyle(fontSize: 11.5, color: AppTheme.mutedText),
                  ),
                )
              : GridView.builder(
                  padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 4),
                  itemCount: displayItems.length,
                  gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(
                    crossAxisCount: 3,
                    childAspectRatio: 0.65, // 9:16 portrait ratio
                    crossAxisSpacing: 8,
                    mainAxisSpacing: 8,
                  ),
                  itemBuilder: (context, i) {
                    final item = displayItems[i];
                    return _PortraitMediaCard(
                      item: item,
                      onSelect: ({bool isPictureInPicture = false}) {
                        widget.onMediaSelected(
                          item,
                          isPictureInPicture: isPictureInPicture,
                        );
                      },
                    );
                  },
                ),
        ),
      ],
    );
  }
}

class _PortraitMediaCard extends StatefulWidget {
  final BRollStockItem item;
  final void Function({bool isPictureInPicture}) onSelect;

  const _PortraitMediaCard({
    required this.item,
    required this.onSelect,
  });

  @override
  State<_PortraitMediaCard> createState() => _PortraitMediaCardState();
}

class _PortraitMediaCardState extends State<_PortraitMediaCard> {
  bool _hovered = false;

  @override
  Widget build(BuildContext context) {
    final item = widget.item;

    return MouseRegion(
      onEnter: (_) => setState(() => _hovered = true),
      onExit: (_) => setState(() => _hovered = false),
      child: ClipRRect(
        borderRadius: BorderRadius.circular(8),
        child: Container(
          decoration: BoxDecoration(
            color: AppTheme.surfaceDim,
            borderRadius: BorderRadius.circular(8),
            border: Border.all(
              color: _hovered ? AppTheme.accentOrange : AppTheme.borderGlass,
              width: 1.5,
            ),
          ),
          child: Stack(
            fit: StackFit.expand,
            children: [
              // 1. Thumbnail Image (Cover)
              if (item.thumbnailUrl.startsWith('http'))
                Image.network(
                  item.thumbnailUrl,
                  fit: BoxFit.cover,
                  errorBuilder: (_, __, ___) => _buildFallback(item),
                )
              else
                _buildFallback(item),

              // 2. Scrim overlay at bottom
              Positioned(
                bottom: 0,
                left: 0,
                right: 0,
                height: 36,
                child: Container(
                  decoration: BoxDecoration(
                    gradient: LinearGradient(
                      begin: Alignment.topCenter,
                      end: Alignment.bottomCenter,
                      colors: [
                        Colors.transparent,
                        Colors.black.withValues(alpha: 0.75),
                      ],
                    ),
                  ),
                ),
              ),

              // 3. Duration badge (e.g. 00:15)
              Positioned(
                bottom: 4,
                right: 4,
                child: Container(
                  padding: const EdgeInsets.symmetric(horizontal: 4, vertical: 1.5),
                  decoration: BoxDecoration(
                    color: Colors.black.withValues(alpha: 0.8),
                    borderRadius: BorderRadius.circular(3),
                  ),
                  child: Text(
                    _formatDuration(item.defaultDuration),
                    style: const TextStyle(
                      fontSize: 8.5,
                      fontWeight: FontWeight.bold,
                      color: Colors.white,
                    ),
                  ),
                ),
              ),

              // 4. Hover effect overlay (+ Cutaway / + PiP Mode)
              if (_hovered)
                Container(
                  color: Colors.black.withValues(alpha: 0.60),
                  padding: const EdgeInsets.symmetric(horizontal: 4),
                  alignment: Alignment.center,
                  child: Column(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      InkWell(
                        onTap: () => widget.onSelect(isPictureInPicture: false),
                        child: Container(
                          width: double.infinity,
                          padding: const EdgeInsets.symmetric(vertical: 4),
                          alignment: Alignment.center,
                          decoration: BoxDecoration(
                            color: AppTheme.accentOrange,
                            borderRadius: BorderRadius.circular(4),
                          ),
                          child: const Text(
                            '+ Cutaway',
                            style: TextStyle(
                              fontSize: 9.0,
                              fontWeight: FontWeight.bold,
                              color: Colors.white,
                            ),
                          ),
                        ),
                      ),
                      const SizedBox(height: 5),
                      InkWell(
                        onTap: () => widget.onSelect(isPictureInPicture: true),
                        child: Container(
                          width: double.infinity,
                          padding: const EdgeInsets.symmetric(vertical: 4),
                          alignment: Alignment.center,
                          decoration: BoxDecoration(
                            color: AppTheme.accentCyan,
                            borderRadius: BorderRadius.circular(4),
                          ),
                          child: const Text(
                            '+ PiP Mode',
                            style: TextStyle(
                              fontSize: 9.0,
                              fontWeight: FontWeight.bold,
                              color: Colors.black,
                            ),
                          ),
                        ),
                      ),
                    ],
                  ),
                ),
            ],
          ),
        ),
      ),
    );
  }

  String _formatDuration(double duration) {
    final sec = duration.round();
    final m = (sec ~/ 60).toString().padLeft(2, '0');
    final s = (sec % 60).toString().padLeft(2, '0');
    return '$m:$s';
  }

  Widget _buildFallback(BRollStockItem item) {
    return Center(
      child: Icon(
        item.type == 'video' ? Icons.movie_outlined : Icons.image_outlined,
        size: 24,
        color: AppTheme.accentCyan.withValues(alpha: 0.6),
      ),
    );
  }
}
