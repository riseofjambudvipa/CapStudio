// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/content_tools/content_tools_catalog.dart';
import 'package:capstudio_app/features/content_tools/content_tools_screen.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('12-Language UI Localization & RTL Detection', () {
    const List<String> expectedLocales = <String>[
      'en',
      'hi',
      'ar',
      'de',
      'es',
      'fr',
      'ja',
      'ko',
      'pt',
      'ru',
      'tr',
      'zh',
    ];

    test('supports all 12 required locales with 100% key parity', () {
      expect(CapStudioL10n.supportedLocales, equals(expectedLocales));
      expect(CapStudioL10n.translations.length, equals(12));
      expect(CapStudioL10n.verifyFullKeyParity(), isTrue);

      final Set<String> enKeys = CapStudioL10n.translations['en']!.keys.toSet();
      expect(enKeys.length, greaterThanOrEqualTo(15));

      for (final String locale in expectedLocales) {
        final Map<String, String> table = CapStudioL10n.translations[locale]!;
        expect(table.keys.toSet(), equals(enKeys));
        for (final String key in enKeys) {
          expect(table[key]?.trim(), isNotEmpty);
        }
      }
    });

    test('detects RTL exclusively for Arabic (ar) and falls back to en', () {
      for (final String locale in expectedLocales) {
        final CapStudioL10n l10n = CapStudioL10n(locale);
        final bool expectRtl = locale == 'ar';
        expect(l10n.isRtl, equals(expectRtl));
        expect(
          l10n.textDirection,
          equals(expectRtl ? TextDirection.rtl : TextDirection.ltr),
        );
      }

      expect(CapStudioL10n.isLocaleRtl('ar-SA'), isTrue);
      expect(CapStudioL10n('ar_EG').localeCode, equals('ar'));
      expect(CapStudioL10n('xx-UNKNOWN').localeCode, equals('en'));
      expect(
        CapStudioL10n('xx-UNKNOWN').t('tools_title'),
        equals(CapStudioL10n('en').t('tools_title')),
      );
      expect(CapStudioL10n('en').t('unregistered_key'), equals('unregistered_key'));
    });
  });

  group('6 WCAG-AA Curated Studio Theme Palettes', () {
    test('relativeLuminance and contrastRatio match W3C reference bounds', () {
      expect(relativeLuminance(const Color(0xFF000000)), closeTo(0.0, 1e-6));
      expect(relativeLuminance(const Color(0xFFFFFFFF)), closeTo(1.0, 1e-6));
      expect(
        contrastRatio(const Color(0xFFFFFFFF), const Color(0xFF000000)),
        closeTo(21.0, 1e-3),
      );
      expect(
        contrastRatio(const Color(0xFF777777), const Color(0xFF777777)),
        closeTo(1.0, 1e-6),
      );
    });

    test('all 6 palettes exist and pass WCAG AA (>= 4.5) across all pairs', () {
      expect(StudioPalettes.all.length, equals(6));
      expect(
        StudioPalettes.all.map((StudioPalette p) => p.name).toList(),
        equals(<String>[
          'Obsidian Pro',
          'Midnight Indigo',
          'Emerald Studio',
          'Sunset Creator',
          'Paper Light',
          'High-Contrast Accessible',
        ]),
      );

      for (final StudioPalette palette in StudioPalettes.all) {
        expect(
          contrastRatio(palette.onBackground, palette.background),
          greaterThanOrEqualTo(4.5),
          reason: '${palette.name} onBackground/background contrast',
        );
        expect(
          contrastRatio(palette.onSurface, palette.surface),
          greaterThanOrEqualTo(4.5),
          reason: '${palette.name} onSurface/surface contrast',
        );
        expect(
          contrastRatio(palette.secondaryText, palette.background),
          greaterThanOrEqualTo(4.5),
          reason: '${palette.name} secondaryText/background contrast',
        );
        expect(
          contrastRatio(palette.secondaryText, palette.surface),
          greaterThanOrEqualTo(4.5),
          reason: '${palette.name} secondaryText/surface contrast',
        );
        expect(
          contrastRatio(palette.accent, palette.background),
          greaterThanOrEqualTo(4.5),
          reason: '${palette.name} accent/background contrast',
        );
        expect(
          contrastRatio(palette.accent, palette.surface),
          greaterThanOrEqualTo(4.5),
          reason: '${palette.name} accent/surface contrast',
        );
        expect(
          contrastRatio(palette.onAccent, palette.accent),
          greaterThanOrEqualTo(4.5),
          reason: '${palette.name} onAccent/accent contrast',
        );
        expect(palette.passesWcagAa, isTrue);
        expect(palette.toThemeData().brightness, equals(palette.brightness));
      }
    });
  });

  group('24 Viral Creator Content Tools Catalog & Dry-Run Executor', () {
    const List<String> expectedTitles = <String>[
      'Faceless Video Creator',
      'AI Thumbnail Studio',
      'Script-to-Storyboard',
      'Brand Kit Extractor',
      'Viral Shorts Clipper',
      'Silence Remover',
      'Auto-Reframe 9:16',
      'B-Roll Matcher',
      'Hook Title Generator',
      'Chapter Generator',
      'Magic Emoji Injector',
      'Caption SFX Sync',
      'Retention Heatmap',
      'C2PA Signer',
      'Portable Bundle Exporter',
      'Multi-Platform Cross-Poster',
      'Horror & Faceless Story Studio',
      'URL & PDF-to-Video',
      '1-Click Viral Auto-Edit',
      'Eye-Contact & Retake Cutter',
      'SEO Title, Hashtags & Chapters',
      '118-Lang Subtitle Translator',
      'Podcast Audiogram Studio',
      'Teleprompter & Voice Studio',
      'Multi-Roll Director (A/B/C/V/S)',
      'Temporal Magic Erase',
      'Viral FX WGSL Pack (10 FX)',
      'V-Roll Motion & Safe-Zone HUD',
      'J/L-Cut & S-Roll Foley Designer',
      'Speed-Ramp & Pro Transitions',
      'Pro Transitions Gallery v2',
      'Speed-Ramp Curve Editor',
      '9:16 V-Roll Safe-Zone Designer',
      'Voice FX & S-Roll Auto-Foley',
      'Background & Depth Bokeh FX',
      'Guided-Filter Face Retouch',
      'OneEuro 9:16 Smart Auto-Reframe',
      'Interactive Magic Erase Brush',
      'A/B Split-Wipe & Exposure Assist',
      'Offline Eye-Contact Gaze Fix',
      '1-Click Podcast Dialogue Polish',
      'Viral Highlight Rough-Cut AI',
      'Spring Physics Motion Graphics',
      'TTML/IMSC 1.1 & MP4 Chapters',
      'Multi-Aspect Batch Repurpose',
      'Temporal Deflicker & PiP Shadow',
      'PSE Flash & Broadcast Gamut QC',
      'ACES 2.0 & Dolby Vision Trim',
      'EBU R128 / ATSC A/85 Loudness Guard',
      'Proxy Conform Frame-Exact Audit',
      'Code2Video Archetype Studio',
      'Gameplay Story Blueprint',
      'Word-Sync Shorts Bridge',
      'Faceless Channel Visual Kit',
      'Writing Intelligence & Hook Auditor',
      'Toon Horror Studio DSL Planner',
      'Toon Horror Archetype Engine',
      'Studio Shot QA & Resumable Cache',
      'VIDEO.md Declarative IR Compiler',
      'MCP Chat-to-Edit Two-Pass Verifier',
      'Canvas Short-Film QA & Loop Seam',
      'Agent Skill Preflight & License Guard',
      'CRDT Frame Review & MCP Patch Loop',
      'dotLottie v2 Rig & Audio-Reactive WGSL',
      'Beat-Sync Music Retarget & Ambience',
      'ADM EAR Downmix & BT.2446 ΔE_ITP QC',
      'Rolling-Shutter Rectifier & Film Halation',
      'Podcast Auto-Cam & Lip-Sync Viseme',
      'STFT COLA Spectral Voice Mastering',
      'C2PA 2.5, WIT Plugin ABI & 2026 ABR QC',
      'Temporal Denoise & 3D Tetrahedral LUT',
      'Dugan Automixer & Dubbing Isochrony',
      'Retention Drop-Off & Auto Pacing Repair',
      'SSIMULACRA2 / XPSNR & 2-Pass Rate Control',
      'CineFocus Rack Focus & Depth Bokeh',
      'IntelliSearch Semantic Clip & B-Roll Finder',
      'Prompt-to-Mask Interactive Rotoscoping',
          'CineFocus Keyframe Rack-Focus & Relight',
          'Prompt-to-Mask Temporal Track & Alpha Cache',
      'IntelliSearch Auto-B-Roll Cutaway Planner',
      'Next-Gen ONNX LRU Pipeline Planner',
      'Behind-Subject Captions & Selective Grade',
      'Neural 4-Stem Audio Separator (HTDemucs)',
      'Realtime Sub-200ms Speech Stream (Voxtral)',
      'Realtime Speech Live Captions (<200ms)',
      '6-Stem Neural Remix & Vocal Duck',
          'Realtime Diarized Speech-to-FTS5 Index',
      '3D/4D Gaussian Splatting & Relighting (gsplat)',
      'Zero-Shot Local Lip-Sync (MuseTalk)',
      'Multilingual Dubbing & Lip-Sync Localizer',
      '3DGS WebGPU Bitonic Depth Sort',
      '3DGS Camera Fly-Through (100+ FPS)',
          '3DGS Virtual Studio Relight & Fly-To',
          'Batch Multilingual Dubbing & Lip-Sync Plan',
    ];

    test('contains all 30 tools with unique IDs and clean filtering', () {
      expect(ContentToolsCatalog.allTools.length, equals(94));
      expect(
        ContentToolsCatalog.allTools
            .map((ContentToolDefinition t) => t.id)
            .toSet()
            .length,
        equals(94),
      );
      expect(
        ContentToolsCatalog.allTools
            .map((ContentToolDefinition t) => t.title)
            .toList(),
        equals(expectedTitles),
      );

      for (final ContentToolCategory category in ContentToolCategory.values) {
        final List<ContentToolDefinition> matched = ContentToolsCatalog.filter(
          category: category,
        );
        expect(matched.length, greaterThanOrEqualTo(7));
        expect(matched.every((ContentToolDefinition t) => t.category == category), isTrue);
      }

      final List<ContentToolDefinition> c2pa = ContentToolsCatalog.filter(
        query: 'C2PA',
      );
      expect(c2pa.length, equals(2));
      expect(c2pa.first.title, equals('C2PA Signer'));

      final List<ContentToolDefinition> offlineTools =
          ContentToolsCatalog.filter(offlineOnly: true);
      expect(offlineTools, isNotEmpty);
      expect(
        offlineTools.every((ContentToolDefinition t) => t.offlineCapable),
        isTrue,
      );
    });

    test('executes deterministic dry-run plans for all 30 tools', () {
      for (final ContentToolDefinition tool in ContentToolsCatalog.allTools) {
        final ToolDryRunResult runA = ContentToolsCatalog.executeDryRun(
          tool,
          input: 'creator_project_sample',
        );
        final ToolDryRunResult runB = ContentToolsCatalog.executeDryRun(
          tool,
          input: 'creator_project_sample',
        );
        expect(runA.toolId, equals(tool.id));
        expect(runA.steps.length, greaterThanOrEqualTo(3));
        expect(runA.outputSummary, contains(tool.title));
        expect(runA.checksum, equals(runB.checksum));
        expect(runA.outputSummary, equals(runB.outputSummary));
      }
    });
  });

  group('ContentToolsScreen Responsive Zero-Overflow & Interaction QA', () {
    const List<Size> viewports = <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1280, 720),
      Size(3840, 2160),
    ];

    for (final Size viewport in viewports) {
      testWidgets(
        'zero RenderFlex overflow at ${viewport.width.toInt()}x${viewport.height.toInt()}',
        (WidgetTester tester) async {
          final List<FlutterErrorDetails> capturedErrors =
              <FlutterErrorDetails>[];
          final FlutterExceptionHandler? originalOnError = FlutterError.onError;
          FlutterError.onError = (FlutterErrorDetails details) {
            capturedErrors.add(details);
          };
          addTearDown(() {
            FlutterError.onError = originalOnError;
          });

          tester.view.physicalSize = viewport;
          tester.view.devicePixelRatio = 1.0;
          addTearDown(tester.view.resetPhysicalSize);
          addTearDown(tester.view.resetDevicePixelRatio);

          await tester.pumpWidget(
            const MaterialApp(home: ContentToolsScreen()),
          );
          await tester.pumpAndSettle();

          final List<FlutterErrorDetails> overflowErrors = capturedErrors
              .where(
                (FlutterErrorDetails d) =>
                    d.exceptionAsString().contains('RenderFlex overflowed'),
              )
              .toList();

          expect(overflowErrors, isEmpty);
          expect(capturedErrors, isEmpty);
          expect(tester.takeException(), isNull);
        },
      );
    }

    testWidgets(
      'supports search, category filter, Arabic RTL preview, and dry-run execution',
      (WidgetTester tester) async {
        tester.view.physicalSize = const Size(1280, 720);
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);

        await tester.pumpWidget(
          const MaterialApp(home: ContentToolsScreen()),
        );
        await tester.pumpAndSettle();

        // Filter by search query.
        await tester.enterText(
          find.byKey(const Key('content_tools_search_field')),
          'Silence Remover',
        );
        await tester.pumpAndSettle();
        expect(find.byKey(const Key('content_tool_card_silence_remover')), findsOneWidget);
        expect(
          find.byKey(const Key('content_tool_card_c2pa_signer')),
          findsNothing,
        );

        // Select Silence Remover and execute deterministic dry-run.
        await tester.tap(
          find.byKey(const Key('content_tool_card_silence_remover')),
        );
        await tester.pumpAndSettle();
        await tester.tap(find.byKey(const Key('runner_execute_button')));
        await tester.pumpAndSettle();
        expect(find.byKey(const Key('runner_result_summary')), findsOneWidget);
        expect(find.textContaining('Silence Remover'), findsWidgets);

        // Switch locale to Arabic (ar) and verify RTL Directionality + badge.
        await tester.tap(
          find.byKey(const Key('content_tools_locale_dropdown')),
        );
        await tester.pumpAndSettle();
        await tester.tap(find.text('AR · العربية').last);
        await tester.pumpAndSettle();

        expect(find.byKey(const Key('content_tools_rtl_badge')), findsOneWidget);
        final Directionality dir = tester.widget<Directionality>(
          find.ancestor(
            of: find.byKey(const Key('content_tools_title')),
            matching: find.byType(Directionality),
          ).first,
        );
        expect(dir.textDirection, equals(TextDirection.rtl));
      },
    );
  });
}
