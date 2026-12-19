// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import 'c2pa_interchange_ffi_bridge.dart';
import 'c2pa_interchange_model.dart';

/// State controller for C2PA 2.5 Content Credentials and Pro NLE Interchange export.
class C2paInterchangeController extends ChangeNotifier {
  C2paInterchangeController({C2paInterchangeConfig? initialConfig, this.engineService})
      : _config = initialConfig ?? const C2paInterchangeConfig();

  C2paInterchangeConfig _config;
  final CapStudioEngineService? engineService;
  C2paInterchangeArtifact? _lastPreview;
  C2paInterchangeFfiSnapshot? _lastFfiSnapshot;

  C2paInterchangeConfig get config => _config;
  C2paInterchangeArtifact? get lastPreview => _lastPreview;
  C2paInterchangeFfiSnapshot? get lastFfiSnapshot => _lastFfiSnapshot;
  bool get isNativeFfiLive => engineService?.isNativeLoaded == true;
  C2paValidationResult get validation => C2paInterchangeGenerator.validate(_config);

  void setC2paEnabled(bool value) {
    if (_config.c2paEnabled == value) return;
    _config = _config.copyWith(c2paEnabled: value);
    _refreshPreviewIfActive();
    notifyListeners();
  }

  void setContainsSyntheticMedia(bool value) {
    if (_config.containsSyntheticMedia == value) return;
    _config = _config.copyWith(containsSyntheticMedia: value);
    _refreshPreviewIfActive();
    notifyListeners();
  }

  void setCreatorName(String value) {
    if (_config.creatorName == value) return;
    _config = _config.copyWith(creatorName: value);
    _refreshPreviewIfActive();
    notifyListeners();
  }

  void setProjectTitle(String value) {
    if (_config.projectTitle == value) return;
    _config = _config.copyWith(projectTitle: value);
    _refreshPreviewIfActive();
    notifyListeners();
  }

  void setInterchangeFormat(NleInterchangeFormat format) {
    if (_config.interchangeFormat == format) return;
    final String stem = _config.outputFilename.replaceAll(RegExp(r'\.(otio|fcpxml)$'), '');
    final String safeStem = stem.isEmpty ? 'capstudio_timeline' : stem;
    _config = _config.copyWith(
      interchangeFormat: format,
      outputFilename: '$safeStem${format.extension}',
    );
    _refreshPreviewIfActive();
    notifyListeners();
  }

  void setTimebase(SmpteTimebase timebase) {
    if (_config.timebase == timebase) return;
    _config = _config.copyWith(timebase: timebase);
    _refreshPreviewIfActive();
    notifyListeners();
  }

  /// Syncs external Export Studio project metadata without clobbering user C2PA choices.
  void syncProjectContext({
    required String projectTitle,
    required double durationSeconds,
    required int width,
    required int height,
  }) {
    if (_config.projectTitle == projectTitle &&
        _config.durationSeconds == durationSeconds &&
        _config.width == width &&
        _config.height == height) {
      return;
    }
    _config = _config.copyWith(
      projectTitle: projectTitle,
      durationSeconds: durationSeconds,
      width: width,
      height: height,
    );
    _refreshPreviewIfActive();
    notifyListeners();
  }

  /// Generates and caches a validated OTIO/FCPXML + C2PA 2.5 preview artifact
  /// backed by live Rust C-ABI FFI when available.
  C2paInterchangeArtifact previewAndValidate({String? timebaseIdOverride}) {
    final C2paInterchangeArtifact artifact =
        C2paInterchangeGenerator.generateArtifact(_config, timebaseIdOverride: timebaseIdOverride);
    _lastPreview = artifact;
    _lastFfiSnapshot = artifact.isValid
        ? probeC2paAndInterchangeFfi(engineService: engineService, config: _config)
        : null;
    notifyListeners();
    return artifact;
  }

  void _refreshPreviewIfActive() {
    if (_lastPreview != null) {
      _lastPreview = C2paInterchangeGenerator.generateArtifact(_config);
      _lastFfiSnapshot = _lastPreview!.isValid
          ? probeC2paAndInterchangeFfi(engineService: engineService, config: _config)
          : null;
    }
  }
}
