// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';

import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/settings/settings_controller.dart';
import 'package:capstudio_app/features/settings/settings_screen.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('StudioSettingsController JSON Roundtrip & Fail-Closed Bounds', () {
    test('deterministic toJson/fromJson roundtrip preserves all settings', () {
      final StudioSettingsController source = StudioSettingsController()
        ..setLocaleCode('ar-SA')
        ..setPaletteId(StudioPaletteId.emeraldStudio)
        ..setReduceTransparency(true)
        ..setWhisperModel('hinglish-tiny')
        ..setWhisperThreads(12)
        ..setUseVad(false)
        ..setDefaultExportFolder('CreatorExports')
        ..setAlwaysAskExportPath(true)
        ..setAutoSaveEnabled(false)
        ..setAiProvider('openrouter')
        ..setOllamaBaseUrl('http://localhost:11435')
        ..setByokSecret('sk-or-v1-supersecret-9876543210abcd')
        ..setMcpEnabled(true)
        ..setMcpPort(49100)
        ..rotateMcpToken();

      final Map<String, Object?> encoded = source.toJson();
      final StudioSettingsController restored =
          StudioSettingsController.fromJson(encoded);

      expect(restored.toJson(), equals(encoded));
      expect(restored.localeCode, equals('ar'));
      expect(restored.paletteId, equals(StudioPaletteId.emeraldStudio));
      expect(restored.reduceTransparency, isTrue);
      expect(restored.whisperModel, equals('hinglish-tiny'));
      expect(restored.whisperThreads, equals(12));
      expect(restored.useVad, isFalse);
      expect(restored.defaultExportFolder, equals('CreatorExports'));
      expect(restored.alwaysAskExportPath, isTrue);
      expect(restored.autoSaveEnabled, isFalse);
      expect(restored.aiProvider, equals('openrouter'));
      expect(restored.ollamaBaseUrl, equals('http://127.0.0.1:11435'));
      expect(restored.mcpHost, equals('127.0.0.1'));
      expect(restored.mcpPort, equals(49100));
      expect(restored.mcpEnabled, isTrue);
      expect(restored.mcpTokenGeneration, equals(2));
      expect(restored.byokRedactedPreview, equals('sk-o...abcd'));
      expect(encoded.toString(), isNot(contains('supersecret')));
      expect(restored.toString(), isNot(contains('supersecret')));
    });

    test('enforces fail-closed bounds, loopback-only hosts, and secret redaction', () {
      final StudioSettingsController ctrl = StudioSettingsController.fromJson(
        <String, Object?>{
          'localeCode': 'zz-INVALID',
          'paletteId': 'unknownPalette',
          'whisperModel': 'whisper-xl-99',
          'whisperThreads': 999,
          'defaultExportFolder': '../..',
          'aiProvider': 'evil-cloud',
          'ollamaBaseUrl': 'https://evil.example.com:11434',
          'byokRedactedPreview': 'sk-live-raw-plaintext-secret-xyz9',
          'mcpEnabled': true,
          'mcpHost': '0.0.0.0',
          'mcpPort': 80,
          'mcpTokenGeneration': -5,
        },
      );

      expect(ctrl.localeCode, equals('en'));
      expect(ctrl.paletteId, equals(StudioPaletteId.obsidianPro));
      expect(ctrl.whisperModel, equals('base'));
      expect(ctrl.whisperThreads, equals(16));
      ctrl.setWhisperThreads(-10);
      expect(ctrl.whisperThreads, equals(1));
      expect(ctrl.defaultExportFolder, equals(StudioSettingsController.kDefaultExportFolder));
      expect(ctrl.aiProvider, equals('ollama'));
      expect(ctrl.ollamaBaseUrl, equals('http://127.0.0.1:11434'));
      expect(ctrl.mcpHost, equals('127.0.0.1'));
      expect(ctrl.mcpEnabled, isFalse);
      expect(ctrl.mcpPort, equals(StudioSettingsController.kDefaultMcpPort));
      expect(ctrl.mcpTokenGeneration, equals(1));
      expect(ctrl.byokRedactedPreview, equals('sk-l...xyz9'));
      expect(ctrl.byokRedactedPreview, isNot(contains('plaintext')));

      ctrl.clearKeys();
      expect(ctrl.hasByokKey, isFalse);
      expect(ctrl.byokRedactedPreview, isEmpty);
    });

    test('generates valid loopback-only MCP JSON snippets and rotates tokens', () {
      final StudioSettingsController ctrl = StudioSettingsController();
      final String token1 = ctrl.mcpToken;

      for (final McpClientTarget target in McpClientTarget.values) {
        final String raw = ctrl.mcpClientSnippet(target);
        final Map<String, dynamic> decoded =
            jsonDecode(raw) as Map<String, dynamic>;
        final Map<String, dynamic> servers =
            decoded['mcpServers'] as Map<String, dynamic>;
        final Map<String, dynamic> entry =
            servers['capstudio-local'] as Map<String, dynamic>;
        final String endpoint =
            (entry['url'] ?? entry['serverUrl']) as String;
        final Map<String, dynamic> headers =
            entry['headers'] as Map<String, dynamic>;

        expect(endpoint, startsWith('http://127.0.0.1:'));
        expect(headers['Authorization'], equals('Bearer $token1'));
      }

      ctrl.rotateMcpToken();
      expect(ctrl.mcpToken, isNot(equals(token1)));
      expect(
        ctrl.mcpClientSnippet(McpClientTarget.claudeDesktop),
        contains(ctrl.mcpToken),
      );
    });
  });

  group('Expanded 12-Locale L10n Parity & Arabic RTL', () {
    test('maintains 100% key parity across all 12 locales with settings keys', () {
      expect(CapStudioL10n.supportedLocales.length, equals(12));
      expect(CapStudioL10n.verifyFullKeyParity(), isTrue);
      expect(CapStudioL10n.translations['en']!.length, greaterThanOrEqualTo(50));

      const List<String> requiredNewKeys = <String>[
        'nav_studio',
        'nav_words',
        'nav_export',
        'nav_shortcuts',
        'nav_settings',
        'settings_title',
        'settings_tab_general',
        'settings_tab_transcription',
        'settings_tab_ai',
        'settings_tab_mcp',
        'settings_tab_about',
        'mcp_loopback_note',
        'about_license_badge',
        'about_zero_gpl_note',
      ];
      for (final String locale in CapStudioL10n.supportedLocales) {
        final CapStudioL10n l10n = CapStudioL10n(locale);
        expect(l10n.isRtl, equals(locale == 'ar'));
        expect(
          l10n.textDirection,
          equals(locale == 'ar' ? TextDirection.rtl : TextDirection.ltr),
        );
        for (final String key in requiredNewKeys) {
          expect(l10n.t(key), isNot(equals(key)));
          expect(l10n.t(key).trim(), isNotEmpty);
        }
      }
    });
  });

  group('StudioSettingsScreen 4-Viewport Zero-Overflow & Interaction QA', () {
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
          final List<FlutterErrorDetails> errors = <FlutterErrorDetails>[];
          final FlutterExceptionHandler? originalOnError = FlutterError.onError;
          FlutterError.onError = errors.add;
          addTearDown(() => FlutterError.onError = originalOnError);

          tester.view.physicalSize = viewport;
          tester.view.devicePixelRatio = 1.0;
          addTearDown(tester.view.resetPhysicalSize);
          addTearDown(tester.view.resetDevicePixelRatio);

          final StudioSettingsController ctrl = StudioSettingsController();
          addTearDown(ctrl.dispose);

          for (final SettingsSectionTab tab in SettingsSectionTab.values) {
            await tester.pumpWidget(
              MaterialApp(
                home: StudioSettingsScreen(controller: ctrl, initialTab: tab),
              ),
            );
            await tester.pumpAndSettle();
          }

          expect(errors, isEmpty);
          expect(tester.takeException(), isNull);
        },
      );
    }

    testWidgets('interactive Arabic RTL switch, BYOK clear, MCP rotate, About badges', (
      WidgetTester tester,
    ) async {
      tester.view.physicalSize = const Size(1280, 720);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      final StudioSettingsController ctrl = StudioSettingsController();
      addTearDown(ctrl.dispose);

      await tester.pumpWidget(
        MaterialApp(home: StudioSettingsScreen(controller: ctrl)),
      );
      await tester.pumpAndSettle();

      await tester.tap(find.byKey(const Key('settings_locale_ar')));
      await tester.pumpAndSettle();
      expect(find.byKey(const Key('settings_rtl_badge')), findsOneWidget);
      final Directionality dir = tester.widget<Directionality>(
        find.ancestor(
          of: find.byKey(const Key('settings_screen_title')),
          matching: find.byType(Directionality),
        ).first,
      );
      expect(dir.textDirection, equals(TextDirection.rtl));

      await tester.tap(find.byKey(const Key('settings_tab_aiSecrets')));
      await tester.pumpAndSettle();
      await tester.enterText(
        find.byKey(const Key('settings_byok_input')),
        'sk-or-test-key-1234567890',
      );
      await tester.tap(find.byKey(const Key('settings_save_key_button')));
      await tester.pumpAndSettle();
      expect(ctrl.byokRedactedPreview, equals('sk-o...7890'));
      await tester.tap(find.byKey(const Key('settings_clear_keys_button')));
      await tester.pumpAndSettle();
      expect(ctrl.hasByokKey, isFalse);

      await tester.tap(find.byKey(const Key('settings_tab_localMcp')));
      await tester.pumpAndSettle();
      final String beforeRotate = ctrl.mcpToken;
      await tester.tap(find.byKey(const Key('settings_mcp_rotate_button')));
      await tester.pumpAndSettle();
      expect(ctrl.mcpToken, isNot(equals(beforeRotate)));
      expect(find.byKey(const Key('settings_mcp_snippet')), findsOneWidget);

      await tester.tap(find.byKey(const Key('settings_tab_about')));
      await tester.pumpAndSettle();
      expect(find.text('v0.1.0'), findsOneWidget);
      expect(find.text('Apache-2.0'), findsOneWidget);
    });
  });
}
