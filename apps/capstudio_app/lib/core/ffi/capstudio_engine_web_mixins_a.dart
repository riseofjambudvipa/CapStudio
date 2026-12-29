// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/foundation.dart';

import 'capstudio_ffi_models_m19.dart';
import 'capstudio_ffi_models_m20.dart';
import 'capstudio_ffi_models_m21.dart';
import 'capstudio_ffi_models_m22.dart';
import 'capstudio_ffi_models_m23.dart';
import 'capstudio_ffi_models_m24.dart';
import 'capstudio_ffi_models_m25.dart';
import 'capstudio_ffi_models_m26.dart';
import 'capstudio_ffi_models_m27.dart';
import 'capstudio_ffi_models_m28.dart';

export 'capstudio_ffi_models_m19.dart';
export 'capstudio_ffi_models_m20.dart';
export 'capstudio_ffi_models_m21.dart';
export 'capstudio_ffi_models_m22.dart';
export 'capstudio_ffi_models_m23.dart';
export 'capstudio_ffi_models_m24.dart';
export 'capstudio_ffi_models_m25.dart';
export 'capstudio_ffi_models_m26.dart';
export 'capstudio_ffi_models_m27.dart';
export 'capstudio_ffi_models_m28.dart';

/// Pure-Dart Web fallback mixin for CapStudioEngineWebMixinsA.
mixin CapStudioEngineWebMixinsA on ChangeNotifier {
  Never _webMixinUnsupported(String op) => throw UnsupportedError(
    'Native CapStudio FFI endpoint "$op" is unavailable on Web.',
  );

  FilmEmulationPreviewResult previewFilmEmulation(Map<String, Object?> request) => _webMixinUnsupported('previewFilmEmulation');
  AssistOverlayResult renderAssistOverlay(Map<String, Object?> request) => _webMixinUnsupported('renderAssistOverlay');
  MultibandDynamicsResult processMultibandDynamics(Map<String, Object?> request) => _webMixinUnsupported('processMultibandDynamics');
  SmartCachePlanResult planSmartRenderCache(Map<String, Object?> request) => _webMixinUnsupported('planSmartRenderCache');
  CameraIdtLutPreviewResult previewCameraIdtLut(Map<String, Object?> request) => _webMixinUnsupported('previewCameraIdtLut');
  CompoundClipEvalResult evalCompoundClip(Map<String, Object?> request) => _webMixinUnsupported('evalCompoundClip');
  SpatialBinauralResult processSpatialBinaural(Map<String, Object?> request) => _webMixinUnsupported('processSpatialBinaural');
  SceneCutDetectResult detectSceneCuts(Map<String, Object?> request) => _webMixinUnsupported('detectSceneCuts');
  Parallax25DResult renderParallax25D(Map<String, Object?> request) => _webMixinUnsupported('renderParallax25D');
  OpticalFlowWarpResult warpOpticalFlow(Map<String, Object?> request) => _webMixinUnsupported('warpOpticalFlow');
  LoudnessComplianceResult checkLoudnessCompliance( Map<String, Object?> request, ) => _webMixinUnsupported('checkLoudnessCompliance');
  AudioReactiveFftResult analyzeAudioReactiveFft( Map<String, Object?> request, ) => _webMixinUnsupported('analyzeAudioReactiveFft');
  TimelineTrimOpResult applyTimelineTrimOp(Map<String, Object?> request) => _webMixinUnsupported('applyTimelineTrimOp');
  ProxyPlanRelinkResult planProxyRelink(Map<String, Object?> request) => _webMixinUnsupported('planProxyRelink');
  AscCdlRgcFfiResult applyAscCdlRgc(Map<String, Object?> request) => _webMixinUnsupported('applyAscCdlRgc');
  PlanarHomographyFfiResult solvePlanarHomography( Map<String, Object?> request, ) => _webMixinUnsupported('solvePlanarHomography');
  AmbisonicsFoaFfiResult processAmbisonicsFoa(Map<String, Object?> request) => _webMixinUnsupported('processAmbisonicsFoa');
  ScriptToTimelineFfiResult buildScriptToTimeline( Map<String, Object?> request, ) => _webMixinUnsupported('buildScriptToTimeline');
  EdlHdr10PlusFfiResult exportEdlHdr10Plus(Map<String, Object?> request) => _webMixinUnsupported('exportEdlHdr10Plus');
  MulticamSyncFfiResult syncMulticamAudio(Map<String, Object?> request) => _webMixinUnsupported('syncMulticamAudio');
  LutCubeCieFfiResult validateLutCubeCie(Map<String, Object?> request) => _webMixinUnsupported('validateLutCubeCie');
  GyroStabilizeFfiResult stabilizeGyroRollingShutter( Map<String, Object?> request, ) => _webMixinUnsupported('stabilizeGyroRollingShutter');
  DynamicEqIsolateFfiResult processDynamicEqIsolate( Map<String, Object?> request, ) => _webMixinUnsupported('processDynamicEqIsolate');
  CaptionComplianceFfiResult checkCaptionCompliance( Map<String, Object?> request, ) => _webMixinUnsupported('checkCaptionCompliance');
  LensDistortionFfiResult applyLensDistortion(Map<String, Object?> request) => _webMixinUnsupported('applyLensDistortion');
  GuidedMatteFfiResult refineGuidedMatte(Map<String, Object?> request) => _webMixinUnsupported('refineGuidedMatte');
  PhaseVocoderFfiResult processPhaseVocoder(Map<String, Object?> request) => _webMixinUnsupported('processPhaseVocoder');
  ReconformDiffFfiResult computeReconformDiff(Map<String, Object?> request) => _webMixinUnsupported('computeReconformDiff');
  BwfIxmlMetaFfiResult inspectBwfIxmlMeta(Map<String, Object?> request) => _webMixinUnsupported('inspectBwfIxmlMeta');
  HueCurvesGradeFfiResult applyHueCurvesGrade(Map<String, Object?> request) => _webMixinUnsupported('applyHueCurvesGrade');
  RotoBezierMaskFfiResult rasterizeRotoBezierMask(Map<String, Object?> request) => _webMixinUnsupported('rasterizeRotoBezierMask');
  FdnReverbFfiResult processFdnReverb(Map<String, Object?> request) => _webMixinUnsupported('processFdnReverb');
  TakeCompingFfiResult evaluateTakeComping(Map<String, Object?> request) => _webMixinUnsupported('evaluateTakeComping');
  AleDailiesFfiResult inspectAleDailies(Map<String, Object?> request) => _webMixinUnsupported('inspectAleDailies');
  ColorWheelsGradeResult applyColorWheelsGrade(Map<String, Object?> request) => _webMixinUnsupported('applyColorWheelsGrade');
  TeleaInpaintResult runTeleaInpaint(Map<String, Object?> request) => _webMixinUnsupported('runTeleaInpaint');
  AudioRestoreResult runAudioRestore(Map<String, Object?> request) => _webMixinUnsupported('runAudioRestore');
  TempoMapEvalResult evaluateTempoMap(Map<String, Object?> request) => _webMixinUnsupported('evaluateTempoMap');
  ImfPackageValidateResult validateImfPackage(Map<String, Object?> request) => _webMixinUnsupported('validateImfPackage');
  AnamorphicGlowBlurResult applyAnamorphicGlowBlur( Map<String, Object?> request, ) => _webMixinUnsupported('applyAnamorphicGlowBlur');
  KalmanBoxTrackResult runKalmanBoxTrack(Map<String, Object?> request) => _webMixinUnsupported('runKalmanBoxTrack');
  TruePeakLimiterResult runTruePeakLimiter(Map<String, Object?> request) => _webMixinUnsupported('runTruePeakLimiter');
  MarkerChapterSyncResult syncMarkerChapters(Map<String, Object?> request) => _webMixinUnsupported('syncMarkerChapters');
  AdmBwfValidateResult validateAdmBwf(Map<String, Object?> request) => _webMixinUnsupported('validateAdmBwf');
  StoryBlueprintResult buildStoryBlueprint(Map<String, Object?> request) => _webMixinUnsupported('buildStoryBlueprint');
  ViralAutoEditResult planViralAutoEdit(Map<String, Object?> request) => _webMixinUnsupported('planViralAutoEdit');
  SeoPackResult generateSeoPack(Map<String, Object?> request) => _webMixinUnsupported('generateSeoPack');
  AudiogramRecipeResult buildAudiogramRecipe(Map<String, Object?> request) => _webMixinUnsupported('buildAudiogramRecipe');
  SourceToVideoResult convertSourceToVideo(Map<String, Object?> request) => _webMixinUnsupported('convertSourceToVideo');
}
