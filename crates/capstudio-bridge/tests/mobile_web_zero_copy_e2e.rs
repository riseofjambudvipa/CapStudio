// SPDX-License-Identifier: Apache-2.0

//! End-to-end positive and negative tests for M10.3 mobile & web zero-copy backends:
//! - Android `SurfaceProducer` (`AHardwareBuffer` validation + generation fencing)
//! - iOS Metal background-pause guard (`UIApplicationWillResignActive` / `DidBecomeActive`)
//! - Web `WebGPU -> WebGL2 -> HeadlessRgba` negotiation and `HtmlElementView` ID sanitization

use capstudio_bridge::error::BridgeError;
use capstudio_bridge::mobile_web_zero_copy::{
    AndroidSurfaceProducerState, IosAppLifecycleState, IosMetalPauseGuard, WebCanvasBackend,
    WebCanvasCapabilities, WebCanvasSurfaceNegotiator, validate_ahardware_buffer_handles,
    validate_html_canvas_id,
};
use capstudio_bridge::surface_lifecycle::{SurfacePixelFormat, SurfaceState};
use capstudio_render::external_texture::{
    ExternalTextureTarget, NativeTextureHandle, SWAP_RING_SLOTS,
};

fn android_handles(base_ptr: u64, width: u32) -> [NativeTextureHandle; SWAP_RING_SLOTS] {
    let stride = width * 4;
    [
        NativeTextureHandle::AHardwareBuffer { ptr: base_ptr, stride },
        NativeTextureHandle::AHardwareBuffer { ptr: base_ptr + 0x1000, stride },
        NativeTextureHandle::AHardwareBuffer { ptr: base_ptr + 0x2000, stride },
    ]
}

fn ios_handles(base_ptr: u64, width: u32) -> [NativeTextureHandle; SWAP_RING_SLOTS] {
    let stride = width * 4;
    [
        NativeTextureHandle::IoSurface { ptr: base_ptr, plane: 0, stride },
        NativeTextureHandle::IoSurface { ptr: base_ptr + 0x2000, plane: 0, stride },
        NativeTextureHandle::IoSurface { ptr: base_ptr + 0x4000, plane: 0, stride },
    ]
}

#[test]
fn android_surface_producer_lifecycle_generation_fencing_and_zero_copy() {
    let mut producer = AndroidSurfaceProducerState::new(
        101,
        1080,
        1920,
        SurfacePixelFormat::Rgba8UnormSrgb,
        android_handles(0xA000_0000, 1080),
    )
    .expect("valid AHardwareBuffer surface registration");

    assert!(producer.is_zero_copy());
    assert_eq!(producer.generation(), 1);
    assert_eq!(producer.state(), SurfaceState::Active);

    // Positive: frame submit on active generation 1 succeeds.
    let seq1 = producer.submit_frame(1).expect("submit on generation 1");
    assert_eq!(seq1, 1);

    // Negative: stale generation rejected even while active.
    let stale_err = producer.submit_frame(99);
    assert!(matches!(stale_err, Err(BridgeError::CodecError(_))));
    assert_eq!(producer.blocked_submits(), 1);

    // Android backgrounding: onSurfaceCleanup blocks all writes.
    let paused = producer.on_surface_cleanup().expect("cleanup succeeds");
    assert_eq!(paused.state, SurfaceState::PausedNeedsRecreate);
    assert!(matches!(
        producer.submit_frame(1),
        Err(BridgeError::InvalidSurfaceState {
            operation: "android_submit_frame",
            state: "PausedNeedsRecreate",
            ..
        })
    ));
    assert_eq!(producer.blocked_submits(), 2);

    // Foreground resume: onSurfaceAvailable bumps generation to 2 with fresh handles.
    let resumed = producer
        .on_surface_available(1920, 1080, android_handles(0xB000_0000, 1920))
        .expect("resume succeeds");
    assert_eq!(resumed.state, SurfaceState::Active);
    assert_eq!(resumed.generation, 2);
    assert_eq!((resumed.width, resumed.height), (1920, 1080));

    // Old generation 1 is rejected; new generation 2 succeeds.
    assert!(producer.submit_frame(1).is_err());
    let seq2 = producer.submit_frame(2).expect("submit on generation 2");
    assert_eq!(seq2, 2);

    // Destroyed surface fails closed permanently.
    let destroyed = producer.destroy().expect("destroy succeeds");
    assert_eq!(destroyed.state, SurfaceState::Destroyed);
    assert!(matches!(
        producer.on_surface_available(1080, 1920, android_handles(0xC000_0000, 1080)),
        Err(BridgeError::InvalidSurfaceState { state: "Destroyed", .. })
    ));
}

#[test]
fn android_surface_producer_rejects_invalid_ahardware_buffer_handles() {
    // Null pointer rejected.
    let mut bad_null = android_handles(0xA000_0000, 1080);
    bad_null[1] = NativeTextureHandle::AHardwareBuffer { ptr: 0, stride: 1080 * 4 };
    assert!(matches!(
        validate_ahardware_buffer_handles(1080, SurfacePixelFormat::Rgba8UnormSrgb, &bad_null),
        Err(BridgeError::PlatformComplianceFailed { platform: "android", .. })
    ));

    // Undersized stride rejected.
    let mut bad_stride = android_handles(0xA000_0000, 1080);
    bad_stride[0] = NativeTextureHandle::AHardwareBuffer { ptr: 0xA000_0000, stride: 100 };
    assert!(matches!(
        validate_ahardware_buffer_handles(1080, SurfacePixelFormat::Rgba8UnormSrgb, &bad_stride),
        Err(BridgeError::PlatformComplianceFailed { platform: "android", .. })
    ));

    // Duplicate AHardwareBuffer pointer across ring slots rejected.
    let dup = [NativeTextureHandle::AHardwareBuffer { ptr: 0xDEAD_BEEF, stride: 1080 * 4 }; 3];
    assert!(matches!(
        validate_ahardware_buffer_handles(1080, SurfacePixelFormat::Rgba8UnormSrgb, &dup),
        Err(BridgeError::PlatformComplianceFailed { platform: "android", .. })
    ));

    // Wrong native handle variant rejected.
    let wrong_variant = [NativeTextureHandle::HeadlessRgba { width: 1080, height: 1920 }; 3];
    assert!(matches!(
        AndroidSurfaceProducerState::new(
            1,
            1080,
            1920,
            SurfacePixelFormat::Rgba8UnormSrgb,
            wrong_variant,
        ),
        Err(BridgeError::PlatformComplianceFailed { platform: "android", .. })
    ));
}

#[test]
fn ios_metal_pause_guard_blocks_background_submits_and_bumps_generation() {
    let mut guard = IosMetalPauseGuard::new(
        202,
        1170,
        2532,
        SurfacePixelFormat::Bgra8UnormSrgb,
        ios_handles(0x1000_0000, 1170),
    )
    .expect("valid IOSurface guard");

    assert_eq!(guard.lifecycle_state(), IosAppLifecycleState::ForegroundActive);
    assert!(guard.can_submit_gpu());
    assert_eq!(guard.generation(), 1);

    // Active foreground submit succeeds.
    assert_eq!(guard.guard_gpu_submit(1).expect("foreground submit"), 1);

    // UIApplicationWillResignActive blocks all GPU submits.
    let paused = guard.on_will_resign_active().expect("resign active");
    assert_eq!(paused.state, SurfaceState::PausedNeedsRecreate);
    assert_eq!(guard.lifecycle_state(), IosAppLifecycleState::BackgroundPaused);
    assert!(!guard.can_submit_gpu());
    assert_eq!(guard.pause_transitions(), 1);

    // Idempotent second resign (e.g. DidEnterBackground after WillResignActive) stays safe.
    let paused_again = guard.on_will_resign_active().expect("idempotent pause");
    assert_eq!(paused_again.state, SurfaceState::PausedNeedsRecreate);
    assert_eq!(guard.pause_transitions(), 1);

    // Attempting GPU submit while backgrounded MUST fail closed.
    assert!(matches!(
        guard.guard_gpu_submit(1),
        Err(BridgeError::InvalidSurfaceState {
            operation: "ios_metal_gpu_submit",
            state: "PausedNeedsRecreate",
            ..
        })
    ));
    assert_eq!(guard.blocked_submits(), 1);

    // UIApplicationDidBecomeActive bumps generation to 2 and restores GPU submits.
    let resumed = guard
        .on_did_become_active(1170, 2532, ios_handles(0x2000_0000, 1170))
        .expect("did become active");
    assert_eq!(resumed.generation, 2);
    assert_eq!(guard.lifecycle_state(), IosAppLifecycleState::ForegroundActive);
    assert!(guard.can_submit_gpu());

    // Generation 1 submit rejected; generation 2 succeeds.
    assert!(guard.guard_gpu_submit(1).is_err());
    assert_eq!(guard.guard_gpu_submit(2).expect("resumed submit"), 2);

    // Terminated guard cannot resign, resume, or submit.
    let _ = guard.terminate().expect("terminate");
    assert_eq!(guard.lifecycle_state(), IosAppLifecycleState::Terminated);
    assert!(!guard.can_submit_gpu());
    assert!(guard.guard_gpu_submit(2).is_err());
    assert!(guard.on_did_become_active(1170, 2532, ios_handles(0x3000_0000, 1170)).is_err());
}

#[test]
fn web_canvas_negotiator_fallback_chain_and_xss_id_rejection() {
    // 1. WebGPU preferred when available.
    let webgpu = WebCanvasSurfaceNegotiator::negotiate(
        "capstudio_preview-01",
        1920,
        1080,
        WebCanvasCapabilities {
            has_webgpu: true,
            has_webgl2: true,
            cross_origin_isolated: true,
            supports_offscreen_canvas: true,
        },
    )
    .expect("webgpu negotiation");
    assert_eq!(webgpu.backend, WebCanvasBackend::WebGpu);
    assert!(webgpu.is_zero_copy);
    let ring = webgpu
        .create_swap_ring(SurfacePixelFormat::Rgba8UnormSrgb)
        .expect("swap ring for webgpu");
    assert!(ring.is_zero_copy());

    // 2. WebGL2 fallback when WebGPU is absent.
    let webgl2 = WebCanvasSurfaceNegotiator::negotiate(
        "capstudio_preview-01",
        1280,
        720,
        WebCanvasCapabilities {
            has_webgpu: false,
            has_webgl2: true,
            cross_origin_isolated: true,
            supports_offscreen_canvas: false,
        },
    )
    .expect("webgl2 negotiation");
    assert_eq!(webgl2.backend, WebCanvasBackend::WebGl2);
    assert!(webgl2.is_zero_copy);
    assert_eq!(webgl2.numeric_canvas_id, webgpu.numeric_canvas_id);

    // 3. HeadlessRgba fallback when neither WebGPU nor WebGL2 is available.
    let headless = WebCanvasSurfaceNegotiator::negotiate(
        "capstudio_fallback",
        640,
        360,
        WebCanvasCapabilities {
            has_webgpu: false,
            has_webgl2: false,
            cross_origin_isolated: false,
            supports_offscreen_canvas: false,
        },
    )
    .expect("headless fallback negotiation");
    assert_eq!(headless.backend, WebCanvasBackend::HeadlessRgba);
    assert!(!headless.is_zero_copy);
    assert_eq!(
        headless.handle,
        NativeTextureHandle::HeadlessRgba { width: 640, height: 360 }
    );

    // Negative: XSS payloads, control chars, empty IDs, leading digits, and oversized IDs rejected.
    let oversized = "a".repeat(65);
    for invalid_id in [
        "",
        " ",
        "1canvas",
        "<script>alert(1)</script>",
        "canvas\" onclick=\"evil()",
        "canvas;drop",
        "canvas\nnewline",
        "canvas\0null",
        oversized.as_str(),
    ] {
        assert!(
            matches!(
                validate_html_canvas_id(invalid_id),
                Err(BridgeError::PlatformComplianceFailed { platform: "web", .. })
            ),
            "expected invalid canvas ID to be rejected: {invalid_id:?}"
        );
    }

    // Negative: invalid dimensions rejected.
    assert!(matches!(
        WebCanvasSurfaceNegotiator::negotiate(
            "capstudio_valid",
            0,
            1080,
            WebCanvasCapabilities {
                has_webgpu: true,
                has_webgl2: true,
                cross_origin_isolated: true,
                supports_offscreen_canvas: true,
            },
        ),
        Err(BridgeError::InvalidDimensions { width: 0, height: 1080 })
    ));
}
