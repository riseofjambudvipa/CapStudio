// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Deterministic backend capability probing and codec factory with Zero-GPL software fallback.

use crate::error::ContainerResult;
use crate::hw_codec::{
    HardwareBackendKind, HardwareCodecCapabilities, HardwareVideoDecoder, HardwareVideoEncoder,
    VideoDecoderConfig, VideoEncoderConfig, android_mc, apple_vt, linux_vaapi, software_fallback,
    web_codecs, win_mf,
};

/// Probes capability metadata for all 6 CapStudio codec backends in deterministic order.
#[must_use]
pub fn probe_all_backends() -> Vec<HardwareCodecCapabilities> {
    vec![
        apple_vt::probe_capabilities(),
        android_mc::probe_capabilities(),
        win_mf::probe_capabilities(),
        linux_vaapi::probe_capabilities(),
        web_codecs::probe_capabilities(),
        software_fallback::probe_capabilities(),
    ]
}

/// Deterministically selects the best available hardware codec backend for the current host,
/// falling back cleanly to [`HardwareBackendKind::SoftwareFallback`] when unavailable.
#[must_use]
pub fn select_best_backend() -> HardwareBackendKind {
    if apple_vt::is_available() {
        return HardwareBackendKind::AppleVideoToolbox;
    }
    if android_mc::is_available() {
        return HardwareBackendKind::AndroidMediaCodec;
    }
    if win_mf::is_available() {
        return HardwareBackendKind::WindowsMediaFoundation;
    }
    if linux_vaapi::is_available() {
        return HardwareBackendKind::LinuxVaApi;
    }
    if web_codecs::is_available() {
        return HardwareBackendKind::WebCodecs;
    }
    HardwareBackendKind::SoftwareFallback
}

/// Creates a decoder using [`select_best_backend`], falling back to Zero-GPL software decode
/// if hardware initialization fails at runtime.
pub fn create_video_decoder(
    config: VideoDecoderConfig,
) -> ContainerResult<Box<dyn HardwareVideoDecoder>> {
    config.validate()?;
    let preferred = select_best_backend();
    match create_video_decoder_for_backend(preferred, config.clone()) {
        Ok(decoder) => Ok(decoder),
        Err(_) if preferred != HardwareBackendKind::SoftwareFallback => {
            create_video_decoder_for_backend(HardwareBackendKind::SoftwareFallback, config)
        }
        Err(err) => Err(err),
    }
}

/// Creates an encoder using [`select_best_backend`], falling back to Zero-GPL software encode
/// if hardware initialization fails at runtime.
pub fn create_video_encoder(
    config: VideoEncoderConfig,
) -> ContainerResult<Box<dyn HardwareVideoEncoder>> {
    config.validate()?;
    let preferred = select_best_backend();
    match create_video_encoder_for_backend(preferred, config.clone()) {
        Ok(encoder) => Ok(encoder),
        Err(_) if preferred != HardwareBackendKind::SoftwareFallback => {
            create_video_encoder_for_backend(HardwareBackendKind::SoftwareFallback, config)
        }
        Err(err) => Err(err),
    }
}

/// Creates a decoder explicitly bound to `backend`.
pub fn create_video_decoder_for_backend(
    backend: HardwareBackendKind,
    config: VideoDecoderConfig,
) -> ContainerResult<Box<dyn HardwareVideoDecoder>> {
    config.validate()?;
    match backend {
        HardwareBackendKind::AppleVideoToolbox => {
            Ok(Box::new(apple_vt::AppleVtDecoder::new(config)?))
        }
        HardwareBackendKind::AndroidMediaCodec => {
            Ok(Box::new(android_mc::AndroidMcDecoder::new(config)?))
        }
        HardwareBackendKind::WindowsMediaFoundation => {
            Ok(Box::new(win_mf::WinMfDecoder::new(config)?))
        }
        HardwareBackendKind::LinuxVaApi => {
            Ok(Box::new(linux_vaapi::LinuxVaApiDecoder::new(config)?))
        }
        HardwareBackendKind::WebCodecs => {
            Ok(Box::new(web_codecs::WebCodecsDecoder::new(config)?))
        }
        HardwareBackendKind::SoftwareFallback => {
            Ok(Box::new(software_fallback::SoftwareFallbackDecoder::new(config)?))
        }
    }
}

/// Creates an encoder explicitly bound to `backend`.
pub fn create_video_encoder_for_backend(
    backend: HardwareBackendKind,
    config: VideoEncoderConfig,
) -> ContainerResult<Box<dyn HardwareVideoEncoder>> {
    config.validate()?;
    match backend {
        HardwareBackendKind::AppleVideoToolbox => {
            Ok(Box::new(apple_vt::AppleVtEncoder::new(config)?))
        }
        HardwareBackendKind::AndroidMediaCodec => {
            Ok(Box::new(android_mc::AndroidMcEncoder::new(config)?))
        }
        HardwareBackendKind::WindowsMediaFoundation => {
            Ok(Box::new(win_mf::WinMfEncoder::new(config)?))
        }
        HardwareBackendKind::LinuxVaApi => {
            Ok(Box::new(linux_vaapi::LinuxVaApiEncoder::new(config)?))
        }
        HardwareBackendKind::WebCodecs => {
            Ok(Box::new(web_codecs::WebCodecsEncoder::new(config)?))
        }
        HardwareBackendKind::SoftwareFallback => {
            Ok(Box::new(software_fallback::SoftwareFallbackEncoder::new(config)?))
        }
    }
}
