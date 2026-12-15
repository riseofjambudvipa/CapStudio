// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/features/studio_manager/studio_manager_controller.dart';
import 'package:capstudio_app/features/studio_manager/studio_manager_screen.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('Onboarding & Asset Recovery Checklist', () {
    test('recovers missing assets and reaches 100% completion health score', () {
      final StudioManagerController ctrl = StudioManagerController();
      expect(ctrl.isOnboardingComplete, isFalse);
      expect(ctrl.missingAssetCount, equals(1));
      expect(ctrl.onboardingHealthScore, equals(25));

      final int recovered = ctrl.recoverMissingAssets();
      expect(recovered, equals(1));
      expect(ctrl.missingAssetCount, equals(0));
      expect(ctrl.onboardingHealthScore, equals(50));

      ctrl.completeOnboardingStep('cldr_emoji_index');
      ctrl.completeOnboardingStep('whisper_model_ready');
      expect(ctrl.onboardingHealthScore, equals(100));
      expect(ctrl.isOnboardingComplete, isTrue);

      // Negative transition: marking a step for recovery drops readiness.
      ctrl.markStepNeedsRecovery('sfx_asset_recovery');
      expect(ctrl.isOnboardingComplete, isFalse);
      expect(ctrl.missingAssetCount, equals(1));
      expect(ctrl.onboardingHealthScore, equals(75));
    });
  });

  group('Downloadable Packs Catalog, SHA-256 & Budget Guard', () {
    test('exposes 5 emoji-pack-v1.0 packs, 4 Whisper models, and SFX pack', () {
      final StudioManagerController ctrl = StudioManagerController();
      final List<DownloadablePack> emojiPacks = ctrl.packs
          .where((DownloadablePack p) => p.category == PackCategory.emoji)
          .toList();
      final List<DownloadablePack> whisperPacks = ctrl.packs
          .where((DownloadablePack p) => p.category == PackCategory.whisper)
          .toList();
      final List<DownloadablePack> sfxPacks = ctrl.packs
          .where((DownloadablePack p) => p.category == PackCategory.sfx)
          .toList();

      expect(emojiPacks.length, equals(5));
      for (final DownloadablePack pack in emojiPacks) {
        expect(pack.sourceUrl, startsWith(kEmojiPackReleaseBaseUrl));
      }
      expect(whisperPacks.length, equals(4));
      expect(
        whisperPacks.map((DownloadablePack p) => p.id).toList(),
        equals(<String>[
          'whisper_tiny',
          'whisper_base',
          'whisper_small',
          'whisper_medium',
        ]),
      );
      expect(sfxPacks.length, equals(1));
    });

    test('installs on valid SHA-256 and rejects tampered or malformed hash', () {
      final StudioManagerController ctrl = StudioManagerController();

      // Negative: tampered SHA-256 digest must fail closed.
      final bool tamperedOk = ctrl.verifyAndInstallPack(
        'emoji_noto_static',
        actualSha256:
            'ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff',
      );
      expect(tamperedOk, isFalse);
      final DownloadablePack tamperedPack = ctrl.packs.firstWhere(
        (DownloadablePack p) => p.id == 'emoji_noto_static',
      );
      expect(tamperedPack.status, equals(PackInstallStatus.tampered));
      expect(tamperedPack.lastError, contains('SHA-256 mismatch'));
      expect(ctrl.usedDiskMb, equals(0));

      // Negative: malformed non-hex digest must also fail closed.
      final bool malformedOk = ctrl.verifyAndInstallPack(
        'whisper_tiny',
        actualSha256: 'not-a-sha256-digest',
      );
      expect(malformedOk, isFalse);
      expect(
        ctrl.packs
            .firstWhere((DownloadablePack p) => p.id == 'whisper_tiny')
            .status,
        equals(PackInstallStatus.tampered),
      );

      // Positive: matching SHA-256 installs and updates disk usage, then removes.
      final bool validOk = ctrl.verifyAndInstallPack('emoji_noto_static');
      expect(validOk, isTrue);
      expect(ctrl.usedDiskMb, equals(68));
      expect(
        ctrl.packs
            .firstWhere((DownloadablePack p) => p.id == 'emoji_noto_static')
            .status,
        equals(PackInstallStatus.installed),
      );

      expect(ctrl.removePack('emoji_noto_static'), isTrue);
      expect(ctrl.usedDiskMb, equals(0));
    });

    test('enforces RAM and disk budget guards before installing', () {
      final StudioManagerController ctrl = StudioManagerController(
        availableRamMb: 512,
        availableDiskMb: 100,
      );

      // Whisper Medium requires 2600 MB RAM -> blocked by RAM guard.
      expect(ctrl.verifyAndInstallPack('whisper_medium'), isFalse);
      final DownloadablePack ramBlocked = ctrl.packs.firstWhere(
        (DownloadablePack p) => p.id == 'whisper_medium',
      );
      expect(ramBlocked.status, equals(PackInstallStatus.budgetExceeded));
      expect(ramBlocked.lastError, contains('RAM'));

      // Noto Animated requires 145 MB disk (> 100 MB) -> blocked by disk guard.
      expect(ctrl.verifyAndInstallPack('emoji_noto_animated'), isFalse);
      final DownloadablePack diskBlocked = ctrl.packs.firstWhere(
        (DownloadablePack p) => p.id == 'emoji_noto_animated',
      );
      expect(diskBlocked.status, equals(PackInstallStatus.budgetExceeded));
      expect(diskBlocked.lastError, contains('disk'));
    });
  });

  group('.vskill Plugin Manager Permission & Signature Gates', () {
    test('blocks enablement until all requested capabilities are approved', () {
      final StudioManagerController ctrl = StudioManagerController();

      // Negative: verified Ed25519 plugin without approved capabilities is blocked.
      expect(ctrl.setPluginEnabled('cloud_broll_fetcher', true), isFalse);
      VSkillPlugin broll = ctrl.plugins.firstWhere(
        (VSkillPlugin p) => p.id == 'cloud_broll_fetcher',
      );
      expect(broll.enabled, isFalse);
      expect(broll.lastGateMessage, contains('network'));
      expect(broll.lastGateMessage, contains('timeline_write'));

      // Approve only one capability -> still blocked.
      ctrl.togglePluginCapability(
        'cloud_broll_fetcher',
        PluginCapability.network,
      );
      expect(ctrl.setPluginEnabled('cloud_broll_fetcher', true), isFalse);

      // Approve remaining capability -> enable succeeds.
      ctrl.togglePluginCapability(
        'cloud_broll_fetcher',
        PluginCapability.timelineWrite,
      );
      expect(ctrl.setPluginEnabled('cloud_broll_fetcher', true), isTrue);
      broll = ctrl.plugins.firstWhere(
        (VSkillPlugin p) => p.id == 'cloud_broll_fetcher',
      );
      expect(broll.enabled, isTrue);

      // Revoking a required capability auto-disables the plugin.
      ctrl.togglePluginCapability(
        'cloud_broll_fetcher',
        PluginCapability.network,
      );
      broll = ctrl.plugins.firstWhere(
        (VSkillPlugin p) => p.id == 'cloud_broll_fetcher',
      );
      expect(broll.enabled, isFalse);
      expect(broll.lastGateMessage, contains('revoked network'));
    });

    test('blocks invalid Ed25519 signature even when capabilities approved', () {
      final StudioManagerController ctrl = StudioManagerController();
      ctrl.approveAllCapabilities('unsigned_lut_bridge');

      expect(ctrl.setPluginEnabled('unsigned_lut_bridge', true), isFalse);
      final VSkillPlugin plugin = ctrl.plugins.firstWhere(
        (VSkillPlugin p) => p.id == 'unsigned_lut_bridge',
      );
      expect(plugin.enabled, isFalse);
      expect(plugin.lastGateMessage, contains('Ed25519 required'));
    });
  });

  group('Timestamped Project Collaboration Comments', () {
    test('sorts ascending by timelineMs, rejects invalid input, filters open', () {
      final StudioManagerController ctrl = StudioManagerController();

      // Seed comments are out-of-order (18500, 4200, 31000) -> sorted ascending.
      expect(
        ctrl.visibleComments.map((CollaborationComment c) => c.timelineMs),
        equals(<int>[4200, 18500, 31000]),
      );

      // Negative: negative timestamp or blank body rejected.
      expect(
        ctrl.addComment(timelineMs: -1, author: 'Aarav', body: 'Bad time'),
        isNull,
      );
      expect(
        ctrl.addComment(timelineMs: 5000, author: 'Aarav', body: '   '),
        isNull,
      );

      // Positive: add comment at 9500ms -> inserted in sorted position.
      final CollaborationComment? added = ctrl.addComment(
        timelineMs: 9500,
        author: 'Riya',
        body: 'Boost vocal presence here.',
      );
      expect(added, isNotNull);
      expect(added!.formattedTimestamp, equals('00:09.500'));
      expect(
        ctrl.visibleComments.map((CollaborationComment c) => c.timelineMs),
        equals(<int>[4200, 9500, 18500, 31000]),
      );

      // Filter by unresolved only excludes comment_2 (4200ms, resolved).
      ctrl.setShowUnresolvedOnly(true);
      expect(
        ctrl.visibleComments.map((CollaborationComment c) => c.timelineMs),
        equals(<int>[9500, 18500, 31000]),
      );

      // Reopening comment_2 restores it to the unresolved filter.
      expect(ctrl.toggleCommentResolved('comment_2'), isTrue);
      expect(
        ctrl.visibleComments.map((CollaborationComment c) => c.timelineMs),
        equals(<int>[4200, 9500, 18500, 31000]),
      );
    });
  });

  group('StudioManagerScreen Responsive Zero-Overflow Matrix', () {
    const List<Size> viewports = <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1280, 720),
      Size(1920, 1080),
      Size(3840, 2160),
    ];

    for (final Size viewport in viewports) {
      testWidgets(
        'zero RenderFlex overflow across all 4 tabs at '
        '${viewport.width.toInt()}x${viewport.height.toInt()}',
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

          for (final StudioManagerTab tab in StudioManagerTab.values) {
            await tester.pumpWidget(
              MaterialApp(
                home: StudioManagerScreen(
                  key: ValueKey<StudioManagerTab>(tab),
                  initialTab: tab,
                ),
              ),
            );
            await tester.pumpAndSettle();
          }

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

    testWidgets('interactive UI flow across tabs updates state cleanly', (
      WidgetTester tester,
    ) async {
      tester.view.physicalSize = const Size(1280, 720);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      await tester.pumpWidget(const MaterialApp(home: StudioManagerScreen()));
      await tester.pumpAndSettle();

      // Recover missing asset on Onboarding tab.
      expect(find.byKey(const Key('onboarding_recover_btn')), findsOneWidget);
      await tester.tap(find.byKey(const Key('onboarding_recover_btn')));
      await tester.pumpAndSettle();
      expect(find.text('Health: 50%'), findsOneWidget);

      // Switch to Packs tab and install SFX pack.
      await tester.tap(find.byKey(const Key('studio_tab_packs')));
      await tester.pumpAndSettle();
      await tester.ensureVisible(
        find.byKey(const Key('pack_action_sfx_creator_pack')),
      );
      await tester.tap(find.byKey(const Key('pack_action_sfx_creator_pack')));
      await tester.pumpAndSettle();
      expect(find.text('SHA-256 Verified'), findsOneWidget);

      // Switch to Plugins tab and verify permission gate blocks then allows.
      await tester.ensureVisible(find.byKey(const Key('studio_tab_plugins')));
      await tester.tap(find.byKey(const Key('studio_tab_plugins')));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const Key('plugin_toggle_beat_sync_pro')));
      await tester.pumpAndSettle();
      expect(
        find.byKey(const Key('plugin_gate_msg_beat_sync_pro')),
        findsOneWidget,
      );

      // Switch to Comments tab and add a timestamped comment.
      await tester.tap(find.byKey(const Key('studio_tab_comments')));
      await tester.pumpAndSettle();
      await tester.enterText(
        find.byKey(const Key('comment_body_field')),
        'Trim 200ms tail silence.',
      );
      await tester.tap(find.byKey(const Key('comment_add_btn')));
      await tester.pumpAndSettle();
      expect(find.text('Trim 200ms tail silence.'), findsOneWidget);
    });
  });
}
