// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/foundation.dart';

import 'capstudio_ffi_models_m29.dart';
import 'capstudio_ffi_models_m30.dart';
import 'capstudio_ffi_models_m31.dart';

export 'capstudio_ffi_models_m29.dart';
export 'capstudio_ffi_models_m30.dart';
export 'capstudio_ffi_models_m31.dart';

/// Pure-Dart Web fallback mixin for CapStudioEngineWebMixinsB.
mixin CapStudioEngineWebMixinsB on ChangeNotifier {
  Never _webMixinUnsupported(String op) => throw UnsupportedError(
    'Native CapStudio FFI endpoint "$op" is unavailable on Web.',
  );

  MultiRollPlanResult planMultiRoll(Map<String, Object?> request) => _webMixinUnsupported('planMultiRoll');
  TemporalMagicEraseResult runTemporalMagicErase(Map<String, Object?> request) => _webMixinUnsupported('runTemporalMagicErase');
  ViralFxPackResult previewViralFxPack(Map<String, Object?> request) => _webMixinUnsupported('previewViralFxPack');
  ProTransitionEvalResult evaluateProTransition({ String preset = 'zoom_through', double progress = 0.5, }) => _webMixinUnsupported('evaluateProTransition');
  SpeedRampEvalResult evaluateSpeedRamp({ String preset = 'hero_time', int durationMs = 4000, double fps = 30.0, }) => _webMixinUnsupported('evaluateSpeedRamp');
  VRollSafeZoneResult validateVRollSafeZone({ double x = 0.08, double y = 0.72, double width = 0.84, double height = 0.16, String platform = 'reels_shorts_tiktok', }) => _webMixinUnsupported('validateVRollSafeZone');
  VoiceFxResult applyVoiceFx({ String preset = 'podcast_warm', int sampleRateHz = 48000, }) => _webMixinUnsupported('applyVoiceFx');
  SRollFoleyResult renderSRollFoley({ int durationMs = 1000, double lpfCutoffHz = 12000.0, }) => _webMixinUnsupported('renderSRollFoley');
  BgDepthFxEvalResult evaluateBgDepthFx({ double bokehRadiusPx = 8.0, double lightWrapStrength = 0.25, double decontamStrength = 0.35, }) => _webMixinUnsupported('evaluateBgDepthFx');
  FaceRetouchApplyResult applyFaceRetouch({ double smoothStrength = 0.45, double texturePreserveAlpha = 0.75, bool protectEyesAndLips = true, }) => _webMixinUnsupported('applyFaceRetouch');
  OneEuroReframeTrackResult trackOneEuroReframe({ int frameWidth = 1920, int frameHeight = 1080, int frameCount = 24, double fps = 30.0, }) => _webMixinUnsupported('trackOneEuroReframe');
  VisionRegistryProbeResult probeVisionModelRegistry({ String deviceTier = 'mobile', }) => _webMixinUnsupported('probeVisionModelRegistry');
  MagicEraseBrushEvalResult evaluateMagicEraseBrushMask({ required List<Map<String, Object?>> strokes, bool useTemporalNeighbor = true, }) => _webMixinUnsupported('evaluateMagicEraseBrushMask');
  Map<String, Object?> evalSplitWipeKawase({ double wipePosX = 0.5, double wipeAngleDeg = 0.0, int kawasePasses = 2, String overlayMode = 'none', bool exportMode = false, }) => _webMixinUnsupported('evalSplitWipeKawase');
  Map<String, Object?> applyGazeMlsWarp({ double shiftXPx = 3.0, double shiftYPx = -1.0, double strength = 0.75, double headYawDeg = 0.0, double openness = 0.8, }) => _webMixinUnsupported('applyGazeMlsWarp');
  Map<String, Object?> runDialoguePolish({ double targetLufs = -16.0, double clickSuppress = 0.75, double breathAttenuationDb = 9.0, bool fillRoomTone = true, }) => _webMixinUnsupported('runDialoguePolish');
  Map<String, Object?> selectViralHighlights([ Map<String, Object?>? customRequest, ]) => _webMixinUnsupported('selectViralHighlights');
  Map<String, Object?> evalSpringMotion({ String kind = 'safe_lower_third', double stiffness = 100.0, double damping = 12.0, double timeSec = 0.25, double shutterAngleDeg = 180.0, }) => _webMixinUnsupported('evalSpringMotion');
  Map<String, Object?> encodeTtmlChapters({ String language = 'en', String captionText = 'CapStudio Broadcast', }) => _webMixinUnsupported('encodeTtmlChapters');
  Map<String, Object?> planBatchRepurpose({ int sourceWidth = 1920, int sourceHeight = 1080, int maxClips = 2, }) => _webMixinUnsupported('planBatchRepurpose');
  Map<String, Object?> applyDeflickerPip({ int width = 16, int height = 16, bool enabled = true, }) => _webMixinUnsupported('applyDeflickerPip');
  Map<String, Object?> evalPseGamutQc({double fps = 24.0}) => _webMixinUnsupported('evalPseGamutQc');
  Map<String, Object?> evalAces2DvTrim({double peakNits = 1000.0}) => _webMixinUnsupported('evalAces2DvTrim');
  Map<String, Object?> evalBroadcastR128Guard({double targetLufs = -23.0}) => _webMixinUnsupported('evalBroadcastR128Guard');
  Map<String, Object?> auditProxyConform({String sourceFps = '24'}) => _webMixinUnsupported('auditProxyConform');
  Map<String, Object?> planCode2VideoArchetype({ String archetype = 'explainer', String topic = 'CapStudio Engine', }) => _webMixinUnsupported('planCode2VideoArchetype');
  Map<String, Object?> planGameplayStoryBlueprint({ String topic = 'Night Shift Run', }) => _webMixinUnsupported('planGameplayStoryBlueprint');
  Map<String, Object?> bridgeWordSyncShort({double durationSec = 15.0}) => _webMixinUnsupported('bridgeWordSyncShort');
  Map<String, Object?> analyzeWritingIntelligence({ String script = 'Short punchy hook. Real stakes keep viewers watching.', }) => _webMixinUnsupported('analyzeWritingIntelligence');
  Map<String, Object?> planToonHorrorStudio({ String title = 'Midnight Subway', }) => _webMixinUnsupported('planToonHorrorStudio');
  Map<String, Object?> planToonHorrorArchetype({ String archetype = 'creepypasta', }) => _webMixinUnsupported('planToonHorrorArchetype');
  Map<String, Object?> bridgeStudioShot({String shotId = 'shot_01'}) => _webMixinUnsupported('bridgeStudioShot');
  Map<String, Object?> compileVideoMdIr({String title = 'Studio Demo Cut'}) => _webMixinUnsupported('compileVideoMdIr');
  Map<String, Object?> verifyChatEditTwoPass({String mode = 'ripple'}) => _webMixinUnsupported('verifyChatEditTwoPass');
  Map<String, Object?> auditCanvasFilmQa({int totalFrames = 120}) => _webMixinUnsupported('auditCanvasFilmQa');
  Map<String, Object?> syncReviewLoop({String branch = 'cut_v3'}) => _webMixinUnsupported('syncReviewLoop');
  Map<String, Object?> evalDotLottieReactiveGraph({ double bass = 0.8, double onset = 0.5, }) => _webMixinUnsupported('evalDotLottieReactiveGraph');
  Map<String, Object?> retargetMusicAmbience({ double targetDurationSecs = 5.05, }) => _webMixinUnsupported('retargetMusicAmbience');
  Map<String, Object?> auditAdmEarBt2446Qc({bool invertPhase = false}) => _webMixinUnsupported('auditAdmEarBt2446Qc');
  Map<String, Object?> evalRollingShutterHalation({ double readoutMs = 15.0, double halationStrength = 0.35, }) => _webMixinUnsupported('evalRollingShutterHalation');
  Map<String, Object?> evalPodcastMulticamLipsync({ int cameraCount = 3, double minShotSecs = 2.0, }) => _webMixinUnsupported('evalPodcastMulticamLipsync');
  Map<String, Object?> masterSpectralVoice({ double targetLufs = -14.0, double deEssDb = 4.5, }) => _webMixinUnsupported('masterSpectralVoice');
  Map<String, Object?> validateC2paWitAbrDelivery({ String profile = 'abr_2026', }) => _webMixinUnsupported('validateC2paWitAbrDelivery');
  Map<String, Object?> evalTemporalDenoiseLut({ int width = 1920, int height = 1080, double blendAlpha = 0.25, }) => _webMixinUnsupported('evalTemporalDenoiseLut');
  Map<String, Object?> evalDuganDubbingDsp({ int channels = 4, double targetDurationMs = 1000.0, }) => _webMixinUnsupported('evalDuganDubbingDsp');
  Map<String, Object?> evalRetentionPacingRepair({ int durationMs = 20000, bool autoTrimDeadZones = true, }) => _webMixinUnsupported('evalRetentionPacingRepair');
  Map<String, Object?> evalPerceptualRateControl({ double targetSsimulacra2 = 85.0, double maxBitrateKbps = 8000.0, }) => _webMixinUnsupported('evalPerceptualRateControl');
  Map<String, Object?> evalCineFocus({ double focusDepth = 0.35, double apertureFstop = 2.0, double maxCocPx = 14.0, bool bypass = false, }) => _webMixinUnsupported('evalCineFocus');
  Map<String, Object?> evalCineFocusRack({ String modelId = 'video-depth-anything-small-int8', String license = 'Apache-2.0', int width = 1920, int height = 1080, int fps = 30, int frameCount = 12, double startFocusDepth = 0.25, double endFocusDepth = 0.78, double apertureFstop = 2.0, double startAzimuthDeg = 35.0, double endAzimuthDeg = 115.0, double relightIntensity = 0.55, bool bypass = false, bool sceneCutReset = false, }) => _webMixinUnsupported('evalCineFocusRack');
  Map<String, Object?> evalIntelliSearch({ String query = 'sunset beach', int topK = 5, String mode = 'hybrid', bool includeDryRunPatch = true, }) => _webMixinUnsupported('evalIntelliSearch');
  Map<String, Object?> evalPromptToMask({ double pointXNorm = 0.5, double pointYNorm = 0.5, int frames = 3, }) => _webMixinUnsupported('evalPromptToMask');
  Map<String, Object?> evalSemanticBrollPlan({ String modelId = 'google/siglip2-base-patch16-224', String license = 'Apache-2.0', int estimatedRamMib = 92, int minCutawayMs = 1200, int maxCutawayMs = 4500, int minGapMs = 500, int snapToleranceMs = 180, int maxCutaways = 16, bool allowRepeatMedia = false, bool bypass = false, }) => _webMixinUnsupported('evalSemanticBrollPlan');
  Map<String, Object?> evalPromptMaskTrack({ String modelId = 'sam2.1-hiera-tiny-int8', String license = 'Apache-2.0', int width = 1280, int height = 720, int frameCount = 16, double pointXNorm = 0.5, double pointYNorm = 0.5, bool positivePrompt = true, double occlusionReinvokeRatio = 0.15, int guidedRadius = 4, bool sceneCutReset = false, bool bypass = false, }) => _webMixinUnsupported('evalPromptMaskTrack');
  Map<String, Object?> evalNeuralStemSixRemix({ String modelId = 'htdemucs-6s-int8', String license = 'MIT', int sampleRateHz = 48000, int estimatedRamMib = 112, double vocalsGain = 1.0, double drumsGain = 1.0, double bassGain = 1.0, double guitarGain = 1.0, double pianoGain = 1.0, double otherGain = 1.0, String? soloStem, double vocalDuckDb = 0.0, bool bypass = false, }) => _webMixinUnsupported('evalNeuralStemSixRemix');
  Map<String, Object?> evalNeuralStemSeparate({ String model = 'htdemucs_ft_int8', double vocalsGain = 1.0, double drumsGain = 1.0, double bassGain = 1.0, double otherGain = 1.0, bool soloVocals = false, }) => _webMixinUnsupported('evalNeuralStemSeparate');
  Map<String, Object?> evalRealtimeSpeechStream({ String model = 'voxtral_mini_4b_realtime', int chunkMs = 80, String languageCode = 'en', int chunks = 4, }) => _webMixinUnsupported('evalRealtimeSpeechStream');
  Map<String, Object?> evalRealtimeSpeechCaptions({ String modelId = 'voxtral-mini-4b-realtime-int8', String license = 'Apache-2.0', int chunkMs = 80, int chunkCount = 6, int maxCharsPerLine = 42, String languageCode = 'en', String format = 'srt', bool bypass = false, }) => _webMixinUnsupported('evalRealtimeSpeechCaptions');
  Map<String, Object?> evalGaussianSplat3d({ int width = 32, int height = 32, int splatCount = 4, double timeSec = 0.0, double opacityScale = 1.0, double keyLightIntensity = 0.85, double rimLightIntensity = 0.25, String modelId = 'gsplat-webgpu-v1', String license = 'Apache-2.0', }) => _webMixinUnsupported('evalGaussianSplat3d');
  Map<String, Object?> evalMuseTalkLipSync({ int width = 32, int height = 32, double blendStrength = 0.85, double audioAmplitude = 0.45, double fps = 25.0, String modelId = 'musetalk-1.5-int8', String license = 'Apache-2.0', }) => _webMixinUnsupported('evalMuseTalkLipSync');
  Map<String, Object?> evalDubbingLipSyncLocalize({ int width = 32, int height = 32, double sourceDurationMs = 220.0, double targetDurationMs = 200.0, String shotType = 'close_up', double blendStrength = 0.85, double audioAmplitude = 0.45, bool bypass = false, String modelId = 'musetalk-1.5-int8', String license = 'Apache-2.0', }) => _webMixinUnsupported('evalDubbingLipSyncLocalize');
  Map<String, Object?> evalGaussianSplatSort({ int splatCount = 8, double timeSec = 0.0, double cameraZ = 0.0, double nearPlane = 0.1, double farPlane = 500.0, String modelId = 'gsplat-webgpu-v1', String license = 'Apache-2.0', }) => _webMixinUnsupported('evalGaussianSplatSort');
  Map<String, Object?> evalGaussianSplatFlythrough({ int width = 1920, int height = 1080, double fps = 60.0, int frameCount = 12, int splatCount = 64, double nearPlane = 0.1, double farPlane = 500.0, double keyLightIntensity = 0.85, double rimLightIntensity = 0.25, double cameraZStart = 0.0, double cameraZEnd = 4.0, bool bypass = false, String modelId = 'gsplat-webgpu-v1', String license = 'Apache-2.0', }) => _webMixinUnsupported('evalGaussianSplatFlythrough');
  Map<String, Object?> evalNextGenOnnxPlan({ int ramCeilingMib = 128, bool bypass = false, List<Map<String, Object?>>? stages, }) => _webMixinUnsupported('evalNextGenOnnxPlan');
  Map<String, Object?> evalPromptMaskComposite({ String modelId = 'sam2.1-hiera-tiny-int8', String license = 'Apache-2.0', int estimatedRamMib = 96, int width = 16, int height = 16, double bgDesaturate = 0.35, double bgGain = 0.85, double subjectGain = 1.05, double captionOpacity = 0.90, int featherRadius = 1, bool bypass = false, }) => _webMixinUnsupported('evalPromptMaskComposite');
  Map<String, Object?> evalRender3dSplatRelight({ String modelId = 'gsplat-webgpu-v1', String license = 'Apache-2.0', int estimatedVramMib = 96, int splatCount = 64, int frameCount = 12, double fps = 60.0, double arcHeight = 2.5, double keyLightIntensity = 0.90, double keyAzimuthDeg = 45.0, double keyKelvin = 5600.0, double fillLightIntensity = 0.35, double rimLightIntensity = 0.40, double? cutawayPlaneX, bool bypass = false, }) => _webMixinUnsupported('evalRender3dSplatRelight');
  Map<String, Object?> evalRealtimeDiarizedIndex({ String modelId = 'voxtral-mini-4b-realtime-int8', String license = 'Apache-2.0', int estimatedRamMib = 118, int chunkMs = 80, int chunkCount = 8, int maxSpeakers = 2, String languageTag = 'en', double speechActivityRatio = 0.75, bool bypass = false, }) => _webMixinUnsupported('evalRealtimeDiarizedIndex');
  Map<String, Object?> evalDubbingTimelinePlan({ String modelId = 'musetalk-1.5-int8', String license = 'Apache-2.0', int estimatedRamMib = 118, List<String> targetLocales = const <String>['hi-IN', 'es-ES'], int segmentCount = 4, double avgSourceMs = 2000.0, double avgTargetMs = 2100.0, String shotType = 'close_up', double blendStrength = 0.85, double fps = 30.0, bool bypass = false, }) => _webMixinUnsupported('evalDubbingTimelinePlan');
}
