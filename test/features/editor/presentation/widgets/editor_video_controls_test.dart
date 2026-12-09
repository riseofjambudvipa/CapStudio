import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:capstudio/features/editor/presentation/widgets/editor_video_controls.dart';
import 'package:capstudio/features/editor/presentation/widgets/safe_zone_overlay.dart';
import '../../../../helpers/project_fixture.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  final testProject = makeProject(
    projectId: 'p_controls_test',
    duration: 60.0,
  );

  Widget buildTestableControls({
    double currentTime = 15.0,
    bool isPlaying = false,
    double volume = 1.0,
    bool isMuted = false,
    double playbackRate = 1.0,
    bool isFullscreen = false,
    SafeZonePlatform safeZoneGuide = SafeZonePlatform.none,
    bool isProxyActive = false,
    bool isGeneratingProxy = false,
    double proxyProgress = 0.0,
    VoidCallback? onToggleProxy,
    VoidCallback? onTogglePlayback,
    ValueChanged<double>? onSeek,
    ValueChanged<double>? onSeekEnd,
    VoidCallback? onToggleMute,
    ValueChanged<double>? onSetVolume,
    ValueChanged<double>? onPlaybackRateChanged,
    VoidCallback? onToggleFullscreen,
    ValueChanged<SafeZonePlatform>? onSafeZoneChanged,
    ValueChanged<double>? onAspectRatioChanged,
    BoxFit videoFit = BoxFit.cover,
    ValueChanged<BoxFit>? onVideoFitChanged,
    VoidCallback? onReplaceVideo,
  }) {
    return MaterialApp(
      home: Scaffold(
        body: Center(
          child: SizedBox(
            width: 800,
            child: EditorVideoControls(
              project: testProject,
              currentTime: currentTime,
              isPlaying: isPlaying,
              volume: volume,
              isMuted: isMuted,
              playbackRate: playbackRate,
              isFullscreen: isFullscreen,
              safeZoneGuide: safeZoneGuide,
              isProxyActive: isProxyActive,
              isGeneratingProxy: isGeneratingProxy,
              proxyProgress: proxyProgress,
              onAspectRatioChanged: onAspectRatioChanged,
              videoFit: videoFit,
              onVideoFitChanged: onVideoFitChanged,
              onReplaceVideo: onReplaceVideo,
              onToggleProxy: onToggleProxy ?? () {},
              onTogglePlayback: onTogglePlayback ?? () {},
              onSeek: onSeek ?? (_) {},
              onSeekEnd: onSeekEnd ?? (_) {},
              onToggleMute: onToggleMute ?? () {},
              onSetVolume: onSetVolume ?? (_) {},
              onPlaybackRateChanged: onPlaybackRateChanged ?? (_) {},
              onToggleFullscreen: onToggleFullscreen ?? () {},
              onSafeZoneChanged: onSafeZoneChanged,
            ),
          ),
        ),
      ),
    );
  }

  group('EditorVideoControls Playback & Time Display Tests', () {
    testWidgets('displays play icon when paused and pause icon when playing', (tester) async {
      await tester.pumpWidget(buildTestableControls(isPlaying: false));
      expect(find.byIcon(Icons.play_arrow_rounded), findsOneWidget);
      expect(find.byIcon(Icons.pause_rounded), findsNothing);

      await tester.pumpWidget(buildTestableControls(isPlaying: true));
      expect(find.byIcon(Icons.pause_rounded), findsOneWidget);
      expect(find.byIcon(Icons.play_arrow_rounded), findsNothing);
    });

    testWidgets('tapping play button triggers onTogglePlayback', (tester) async {
      bool toggled = false;
      await tester.pumpWidget(
        buildTestableControls(
          isPlaying: false,
          onTogglePlayback: () => toggled = true,
        ),
      );

      await tester.tap(find.byIcon(Icons.play_arrow_rounded));
      await tester.pump();
      expect(toggled, isTrue);
    });

    testWidgets('displays formatted current time and duration', (tester) async {
      await tester.pumpWidget(buildTestableControls(currentTime: 15.0));
      expect(find.text('00:15 / 01:00'), findsOneWidget);
    });
  });

  group('EditorVideoControls 4K Proxy Pipeline Tests', () {
    testWidgets('displays original media item in Video Settings popup when proxy is inactive', (tester) async {
      bool proxyToggled = false;
      await tester.pumpWidget(
        buildTestableControls(
          isProxyActive: false,
          isGeneratingProxy: false,
          onToggleProxy: () => proxyToggled = true,
        ),
      );

      final settingsBtn = find.byTooltip('Video Settings');
      expect(settingsBtn, findsOneWidget);
      await tester.tap(settingsBtn);
      await tester.pumpAndSettle();

      expect(find.text('Original Media'), findsOneWidget);
      expect(find.byIcon(Icons.flash_off_rounded), findsOneWidget);

      await tester.tap(find.text('Original Media'));
      await tester.pumpAndSettle();
      expect(proxyToggled, isTrue);
    });

    testWidgets('displays proxy active item in Video Settings popup when proxy is active', (tester) async {
      bool proxyToggled = false;
      await tester.pumpWidget(
        buildTestableControls(
          isProxyActive: true,
          isGeneratingProxy: false,
          onToggleProxy: () => proxyToggled = true,
        ),
      );

      final settingsBtn = find.byTooltip('Video Settings');
      expect(settingsBtn, findsOneWidget);
      await tester.tap(settingsBtn);
      await tester.pumpAndSettle();

      expect(find.text('720p Proxy Media'), findsOneWidget);
      expect(find.byIcon(Icons.flash_on_rounded), findsOneWidget);

      await tester.tap(find.text('720p Proxy Media'));
      await tester.pumpAndSettle();
      expect(proxyToggled, isTrue);
    });

    testWidgets('displays circular progress indicator during proxy generation inside Video Settings', (tester) async {
      await tester.pumpWidget(
        buildTestableControls(
          isProxyActive: false,
          isGeneratingProxy: true,
          proxyProgress: 0.45,
          onToggleProxy: () {},
        ),
      );

      final settingsBtn = find.byTooltip('Video Settings');
      expect(settingsBtn, findsOneWidget);
      await tester.tap(settingsBtn);
      await tester.pumpAndSettle();

      expect(find.byType(CircularProgressIndicator), findsOneWidget);
      expect(find.text('Generating proxy...'), findsOneWidget);
    });
  });

  group('EditorVideoControls Display Options & Safe Zone Tests', () {
    testWidgets('opens Display Options dialog with captions and safe zone guide choices', (tester) async {
      SafeZonePlatform? selectedPlatform;
      await tester.pumpWidget(
        buildTestableControls(
          safeZoneGuide: SafeZonePlatform.none,
          onSafeZoneChanged: (p) => selectedPlatform = p,
        ),
      );

      final displayBtn = find.byTooltip('Display Options (Interface, Captions)');
      expect(displayBtn, findsOneWidget);
      await tester.tap(displayBtn);
      await tester.pumpAndSettle();

      expect(find.text('Display Options'), findsOneWidget);
      expect(find.text('Subtitles / Captions'), findsOneWidget);
      expect(find.text('Safe Zone Guides'), findsOneWidget);
      expect(find.text('TikTok Safe Zone (9:16)'), findsOneWidget);

      await tester.tap(find.text('TikTok Safe Zone (9:16)'));
      await tester.pumpAndSettle();
      expect(selectedPlatform, equals(SafeZonePlatform.tikTok));
    });
  });

  group('EditorVideoControls Volume & Playback Rate Tests', () {
    testWidgets('displays volume_up icon when unmuted and volume_off when muted', (tester) async {
      await tester.pumpWidget(buildTestableControls(isMuted: false, volume: 0.8));
      expect(find.byIcon(Icons.volume_up), findsOneWidget);

      await tester.pumpWidget(buildTestableControls(isMuted: true));
      expect(find.byIcon(Icons.volume_off), findsOneWidget);
    });

    testWidgets('playback speed selector opens popup with rate choices', (tester) async {
      double? selectedRate;
      await tester.pumpWidget(
        buildTestableControls(
          playbackRate: 1.0,
          onPlaybackRateChanged: (rate) => selectedRate = rate,
        ),
      );

      final speedButton = find.byTooltip('Playback Speed');
      expect(speedButton, findsOneWidget);

      await tester.tap(speedButton);
      await tester.pumpAndSettle();

      expect(find.text('0.5x'), findsOneWidget);
      expect(find.text('2.0x'), findsOneWidget);

      await tester.tap(find.text('1.5x'));
      await tester.pumpAndSettle();
      expect(selectedRate, equals(1.5));
    });
  });

  group('EditorVideoControls Segmented Crop/Fit & Replace Video Tests', () {
    testWidgets('renders Crop and Fit buttons and triggers fit changed callback', (tester) async {
      BoxFit? appliedFit;
      bool replaceCalled = false;

      await tester.pumpWidget(
        buildTestableControls(
          videoFit: BoxFit.cover,
          onVideoFitChanged: (fit) => appliedFit = fit,
          onReplaceVideo: () => replaceCalled = true,
        ),
      );

      expect(find.text('Crop'), findsOneWidget);
      expect(find.text('Fit'), findsOneWidget);
      expect(find.text('Replace Video'), findsOneWidget);

      // Tap Fit
      await tester.tap(find.text('Fit'));
      await tester.pumpAndSettle();
      expect(appliedFit, equals(BoxFit.contain));

      // Tap Crop
      await tester.tap(find.text('Crop'));
      await tester.pumpAndSettle();
      expect(appliedFit, equals(BoxFit.cover));

      // Tap Replace Video
      await tester.tap(find.text('Replace Video'));
      await tester.pumpAndSettle();
      expect(replaceCalled, isTrue);
    });

    testWidgets('keeps controls present without overflow when narrow splitter width is 340px', (tester) async {
      final project = makeProject(projectId: 'p_narrow_controls', duration: 60.0);
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: Center(
              child: SizedBox(
                width: 340,
                child: EditorVideoControls(
                  project: project,
                  currentTime: 15.0,
                  isPlaying: false,
                  volume: 1.0,
                  isMuted: false,
                  playbackRate: 1.0,
                  isFullscreen: false,
                  safeZoneGuide: SafeZonePlatform.none,
                  isProxyActive: false,
                  isGeneratingProxy: false,
                  proxyProgress: 0.0,
                  onAspectRatioChanged: (_) {},
                  videoFit: BoxFit.cover,
                  onVideoFitChanged: (_) {},
                  onReplaceVideo: () {},
                  onToggleProxy: () {},
                  onTogglePlayback: () {},
                  onSeek: (_) {},
                  onSeekEnd: (_) {},
                  onToggleMute: () {},
                  onSetVolume: (_) {},
                  onPlaybackRateChanged: (_) {},
                  onToggleFullscreen: () {},
                ),
              ),
            ),
          ),
        ),
      );
      await tester.pump();

      expect(tester.takeException(), isNull);
      expect(find.byIcon(Icons.play_arrow_rounded), findsOneWidget);
      expect(find.text('Crop'), findsOneWidget);
      expect(find.text('Fit'), findsOneWidget);
      expect(find.text('Replace Video'), findsOneWidget);
      expect(find.text('00:15 / 01:00'), findsOneWidget);
      expect(find.text('1.0x'), findsOneWidget);
    });
  });
}
