// SPDX-License-Identifier: Apache-2.0
import 'package:capstudio_app/core/theme/studio_glass.dart';
import 'package:capstudio_app/core/theme/studio_glass_theme.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/editor/editor_studio_controller.dart';
import 'package:capstudio_app/features/studio/pro_studio_timeline.dart';
import 'package:capstudio_app/features/studio/studio_shortcuts.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('PaperLight WCAG-AA adaptiveAccentInk', () {
    testWidgets('darkens accentCyan to >= 4.5:1 on paperLight and preserves it on dark', (WidgetTester tester) async {
      late Color lightInk;
      late Color darkInk;
      final StudioGlassTheme lightTheme = StudioGlassTheme.fromPalette(StudioPalettes.paperLight);
      final StudioGlassTheme darkTheme = StudioGlassTheme.fromPalette(StudioPalettes.all.firstWhere((StudioPalette p) => p.brightness == Brightness.dark));

      // Negative control: raw accentCyan fails WCAG-AA on white paperLight surface.
      expect(contrastRatio(StudioTokens.accentCyan, lightTheme.cardSurface), lessThan(4.5));

      await tester.pumpWidget(
        MaterialApp(
          theme: ThemeData(extensions: <ThemeExtension<dynamic>>[lightTheme]),
          home: Builder(builder: (BuildContext ctx) {
            lightInk = adaptiveAccentInk(ctx);
            return const SizedBox.shrink();
          }),
        ),
      );
      expect(contrastRatio(lightInk, lightTheme.cardSurface), greaterThanOrEqualTo(4.5));

      await tester.pumpWidget(
        MaterialApp(
          key: const ValueKey<String>('dark_app'),
          theme: ThemeData(extensions: <ThemeExtension<dynamic>>[darkTheme]),
          home: Builder(builder: (BuildContext ctx) {
            darkInk = adaptiveAccentInk(ctx);
            return const SizedBox.shrink();
          }),
        ),
      );
      expect(darkInk, StudioTokens.accentCyan);
    });
  });

  group('Platform-aware StudioShortcutHintBar modifier labels', () {
    testWidgets('shows Ctrl+ on Linux/Windows and ⌘ on macOS', (WidgetTester tester) async {
      await tester.pumpWidget(
        MaterialApp(
          theme: ThemeData(platform: TargetPlatform.linux),
          home: const Scaffold(body: StudioShortcutHintBar()),
        ),
      );
      expect(find.text('Ctrl+S'), findsOneWidget);
      expect(find.text('Ctrl+E'), findsOneWidget);
      expect(find.text('⌘S'), findsNothing);

      await tester.pumpWidget(
        MaterialApp(
          key: const ValueKey<String>('macos_app'),
          theme: ThemeData(platform: TargetPlatform.macOS),
          home: const Scaffold(body: StudioShortcutHintBar()),
        ),
      );
      expect(find.text('⌘S'), findsOneWidget);
      expect(find.text('⌘E'), findsOneWidget);
      expect(find.text('Ctrl+S'), findsNothing);
    });
  });

  group('ProStudioTimelineDock semantics and tooltips', () {
    testWidgets('exposes accessible semantics and tooltips on ruler, clips, and waveform', (WidgetTester tester) async {
      final EditorStudioController controller = EditorStudioController();
      addTearDown(controller.dispose);
      int? lastScrubMs;

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: SizedBox(
              width: 900,
              height: 220,
              child: ProStudioTimelineDock(
                controller: controller,
                onScrub: (int ms) => lastScrubMs = ms,
              ),
            ),
          ),
        ),
      );

      expect(find.byKey(const ValueKey<String>('timeline_scrub_ruler')), findsOneWidget);
      expect(find.byKey(const ValueKey<String>('timeline_audio_waveform')), findsOneWidget);
      expect(find.byTooltip('Scrub timeline'), findsOneWidget);
      expect(find.byTooltip('Scrub audio waveform'), findsOneWidget);
      expect(find.bySemanticsLabel('Timeline timecode ruler'), findsOneWidget);
      expect(find.bySemanticsLabel('Audio waveform scrubber'), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey<String>('timeline_scrub_ruler')));
      await tester.pump();
      expect(lastScrubMs, isNotNull);
    });
  });
}
