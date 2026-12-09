import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../../../../app/theme.dart';
import '../controllers/editor_controller.dart';
import '../controllers/editor_state.dart';

class EditorMobileBottomDock extends ConsumerWidget {
  final bool mobileSidebarOpen;
  final ValueChanged<bool> onMobileSidebarOpenChanged;

  const EditorMobileBottomDock({
    super.key,
    required this.mobileSidebarOpen,
    required this.onMobileSidebarOpenChanged,
  });

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final activeTab = ref.watch(editorProvider.select((s) => s.activeTab));
    final bottomPadding = MediaQuery.of(context).padding.bottom;
    return SizedBox(
      height: 60 + bottomPadding,
      child: Container(
        decoration: AppTheme.glassDecoration(
          color: AppTheme.cardBg.withValues(alpha: 0.65),
          borderRadius: 0,
          borderOpacity: 0.0,
        ).copyWith(
          border: Border(
            top: BorderSide(
              color: AppTheme.borderGlass,
            ),
          ),
        ),
        child: ClipRect(
          child: SafeArea(
            top: false,
            child: Padding(
              padding: const EdgeInsets.symmetric(vertical: 2),
              child: Row(
                mainAxisAlignment: MainAxisAlignment.spaceAround,
                children: [
                  _buildMobileTab(context, ref, EditorTab.style, Icons.format_paint_outlined, 'Style', activeTab),
                  _buildMobileTab(context, ref, EditorTab.caption, Icons.closed_caption_outlined, 'Captions', activeTab),
                  _buildMobileTab(context, ref, EditorTab.clipping, Icons.auto_awesome_rounded, 'Magic', activeTab),
                  _buildMobileTab(context, ref, EditorTab.broll, Icons.movie_creation_outlined, 'B-rolls', activeTab),
                  _buildMobileTab(context, ref, EditorTab.trim, Icons.content_cut_rounded, 'Trim', activeTab),
                  _buildMobileTab(context, ref, EditorTab.effects, Icons.more_vert_rounded, 'More', activeTab),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }

  Widget _buildMobileTab(BuildContext context, WidgetRef ref, EditorTab tabId, IconData icon, String label, EditorTab activeTab) {
    final isActive = activeTab == tabId && mobileSidebarOpen;
    final screenWidth = MediaQuery.of(context).size.width;
    final padVal = screenWidth < 360 ? 6.0 : 8.0;

    return Expanded(
      child: InkWell(
        onTap: () {
          if (activeTab == tabId && mobileSidebarOpen) {
            onMobileSidebarOpenChanged(false);
          } else {
            ref.read(editorProvider.notifier).setActiveTab(tabId);
            onMobileSidebarOpenChanged(true);
          }
        },
        borderRadius: BorderRadius.circular(12),
        child: Container(
          padding: EdgeInsets.symmetric(horizontal: padVal, vertical: 2),
          decoration: AppTheme.glassDecoration(
            color: isActive ? AppTheme.accentOrange.withValues(alpha: 0.1) : AppTheme.transparent,
            borderRadius: 12,
            borderOpacity: isActive ? 0.2 : 0.0,
          ),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              Icon(
                icon,
                size: 20,
                color: isActive ? AppTheme.accentOrange : AppTheme.mutedText,
              ),
              const SizedBox(height: 2),
              FittedBox(
                fit: BoxFit.scaleDown,
                child: Text(
                  label,
                  maxLines: 1,
                  style: TextStyle(
                    fontSize: 10,
                    fontWeight: FontWeight.w900,
                    letterSpacing: 0.5,
                    color: isActive ? AppTheme.accentOrange : AppTheme.mutedText,
                  ),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
