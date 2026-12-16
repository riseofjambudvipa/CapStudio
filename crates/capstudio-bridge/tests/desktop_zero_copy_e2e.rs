// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for M10.2 Desktop Zero-Copy Texture Backends:
//! Linux DMA-BUF (`EGL_LINUX_DMA_BUF_EXT`), macOS `IOSurface`/`CVPixelBuffer`,
//! Windows DXGI shared NT handles, generation-fenced swap ring roundtrip,
//! `SurfaceProducerRegistry` integration, and automatic `HeadlessRgba` fallback.

use capstudio_bridge::desktop_zero_copy::{
    CV_PIXEL_FORMAT_32BGRA, CV_PIXEL_FORMAT_32RGBA, DRM_FORMAT_ABGR8888, DRM_FORMAT_ARGB8888,
    DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_R8G8B8A8_UNORM, DesktopTextureBackend,
    DesktopZeroCopyAdapter, DesktopZeroCopyDescriptor, DmaBufExportDescriptor,
    DxgiSharedSurfaceDescriptor, IoSurfaceDescriptor,
};
use capstudio_bridge::{SurfacePixelFormat, SurfaceProducerRegistry, SurfaceState};
use capstudio_render::external_texture::{
    ExternalTextureTarget, NativeTextureHandle, TextureSlotState,
};

fn dmabuf_triplet(width: u32, height: u32, base_fd: i32) -> [DesktopZeroCopyDescriptor; 3] {
    [0, 1, 2].map(|offset| {
        DesktopZeroCopyDescriptor::LinuxDmaBuf(DmaBufExportDescriptor {
            fd: base_fd + offset,
            fourcc: DRM_FORMAT_ABGR8888,
            modifier: 0x0100_0000_0000_0001,
            stride: width * 4,
            offset: 0,
            width,
            height,
        })
    })
}

fn iosurface_triplet(width: u32, height: u32, base_id: u32) -> [DesktopZeroCopyDescriptor; 3] {
    let min_row = width * 4;
    let aligned_row = (min_row + 15) & !15;
    [0, 1, 2].map(|offset| {
        DesktopZeroCopyDescriptor::MacOsIoSurface(IoSurfaceDescriptor {
            io_surface_id: base_id + offset,
            bytes_per_row: aligned_row,
            pixel_format: CV_PIXEL_FORMAT_32BGRA,
            width,
            height,
        })
    })
}

fn dxgi_triplet(width: u32, height: u32, base_handle: u64) -> [DesktopZeroCopyDescriptor; 3] {
    [0, 1, 2].map(|offset| {
        DesktopZeroCopyDescriptor::WindowsDxgi(DxgiSharedSurfaceDescriptor {
            nt_handle: base_handle + offset,
            luid: 0x0000_0001_0000_1234,
            dxgi_format: DXGI_FORMAT_B8G8R8A8_UNORM,
            width,
            height,
        })
    })
}

#[test]
fn desktop_descriptors_validate_positive_and_negative_invariants_across_all_three_oses() {
    let dmabuf = DmaBufExportDescriptor {
        fd: 21,
        fourcc: DRM_FORMAT_ARGB8888,
        modifier: 0,
        stride: 1280 * 4,
        offset: 64,
        width: 1280,
        height: 720,
    };
    assert_eq!(dmabuf.pixel_format(), Some(SurfacePixelFormat::Bgra8UnormSrgb));
    assert!(matches!(
        dmabuf.to_native_handle().expect("valid dmabuf"),
        NativeTextureHandle::DmaBufFd { fd: 21, modifier: 0, stride: 5120 }
    ));
    assert!(DmaBufExportDescriptor { fd: -5, ..dmabuf }.validate().is_err());
    assert!(DmaBufExportDescriptor { width: 0, ..dmabuf }.validate().is_err());
    assert!(DmaBufExportDescriptor { height: 9000, ..dmabuf }.validate().is_err());
    assert!(DmaBufExportDescriptor { stride: 5116, ..dmabuf }.validate().is_err());
    assert!(DmaBufExportDescriptor { stride: 5122, ..dmabuf }.validate().is_err());
    assert!(DmaBufExportDescriptor { offset: 3, ..dmabuf }.validate().is_err());

    let iosurface = IoSurfaceDescriptor {
        io_surface_id: 9001,
        bytes_per_row: 1280 * 4,
        pixel_format: CV_PIXEL_FORMAT_32RGBA,
        width: 1280,
        height: 720,
    };
    assert_eq!(iosurface.surface_pixel_format(), Some(SurfacePixelFormat::Rgba8UnormSrgb));
    assert!(matches!(
        iosurface.to_native_handle().expect("valid iosurface"),
        NativeTextureHandle::IoSurface { ptr: 9001, plane: 0, stride: 5120 }
    ));
    assert!(IoSurfaceDescriptor { io_surface_id: 0, ..iosurface }.validate().is_err());
    assert!(IoSurfaceDescriptor { width: 0, ..iosurface }.validate().is_err());
    assert!(IoSurfaceDescriptor { bytes_per_row: 5124, ..iosurface }.validate().is_err());
    assert!(IoSurfaceDescriptor { pixel_format: 0, ..iosurface }.validate().is_err());

    let dxgi = DxgiSharedSurfaceDescriptor {
        nt_handle: 0x0000_7FF0_0010,
        luid: 0x0000_0000_0001_0001,
        dxgi_format: DXGI_FORMAT_R8G8B8A8_UNORM,
        width: 1280,
        height: 720,
    };
    assert_eq!(dxgi.surface_pixel_format(), Some(SurfacePixelFormat::Rgba8UnormSrgb));
    assert!(matches!(
        dxgi.to_native_handle().expect("valid dxgi"),
        NativeTextureHandle::DxgiNtHandle { handle: 0x0000_7FF0_0010, keyed_mutex_key: 0, stride: 5120 }
    ));
    assert!(DxgiSharedSurfaceDescriptor { nt_handle: 0, ..dxgi }.validate().is_err());
    assert!(DxgiSharedSurfaceDescriptor { luid: 0, ..dxgi }.validate().is_err());
    assert!(DxgiSharedSurfaceDescriptor { height: 0, ..dxgi }.validate().is_err());
    assert!(DxgiSharedSurfaceDescriptor { dxgi_format: 42, ..dxgi }.validate().is_err());
}

#[test]
fn adapter_rejects_mismatched_slots_in_triple_buffer_ring() {
    let linux = dmabuf_triplet(640, 360, 30);
    let macos = iosurface_triplet(640, 360, 500);
    let mixed_backends = [linux[0], macos[1], linux[2]];
    assert!(DesktopZeroCopyAdapter::from_descriptors(mixed_backends, true).is_err());

    let resized = dmabuf_triplet(1280, 720, 40);
    let mixed_dims = [linux[0], resized[1], linux[2]];
    assert!(DesktopZeroCopyAdapter::from_descriptors(mixed_dims, true).is_err());
}

#[test]
fn generation_fenced_swap_ring_roundtrip_across_linux_macos_and_windows() {
    let cases = [
        (DesktopTextureBackend::LinuxDmaBuf, dmabuf_triplet(320, 180, 100), dmabuf_triplet(640, 360, 200)),
        (DesktopTextureBackend::MacOsIoSurface, iosurface_triplet(320, 180, 300), iosurface_triplet(640, 360, 400)),
        (DesktopTextureBackend::WindowsDxgi, dxgi_triplet(320, 180, 0xA000), dxgi_triplet(640, 360, 0xB000)),
    ];

    let mut registry = SurfaceProducerRegistry::new();
    for (idx, (expected_backend, initial_descs, resumed_descs)) in cases.into_iter().enumerate() {
        let mut adapter = DesktopZeroCopyAdapter::from_descriptors(initial_descs, true)
            .expect("create zero-copy desktop adapter");
        assert_eq!(adapter.backend(), expected_backend);
        assert!(adapter.is_zero_copy());
        assert_eq!(adapter.generation(), 1);
        assert_eq!(adapter.dimensions(), (320, 180));

        let surface = adapter
            .register_in_registry(&mut registry, (idx as i64) + 10)
            .expect("register in SurfaceProducerRegistry");
        assert_eq!(surface.state, SurfaceState::Active);
        assert!(registry.swap_ring(surface.surface_id).expect("ring").is_zero_copy());

        for frame_seq in 1..=9_u64 {
            let slot = adapter.acquire_write_slot().expect("acquire write slot");
            assert_eq!(slot.state, TextureSlotState::Writing);
            let (slot_idx, generation) = (slot.slot_index, slot.generation);
            assert_eq!(adapter.commit_slot(slot_idx, generation).expect("commit"), frame_seq);
            let display = adapter
                .acquire_display_slot()
                .expect("acquire display")
                .expect("display slot present");
            assert_eq!(display.frame_seq, frame_seq);
            assert!(display.handle.is_zero_copy());
        }

        let stale_generation = adapter.invalidate_generation();
        assert_eq!(stale_generation, 1);
        assert!(adapter.acquire_write_slot().is_err());
        assert!(adapter.commit_slot(0, stale_generation).is_err());

        let next_generation = adapter
            .resume_with_descriptors(resumed_descs)
            .expect("resume generation");
        assert_eq!(next_generation, 2);
        assert_eq!(adapter.dimensions(), (640, 360));

        let slot = adapter.acquire_write_slot().expect("write slot gen 2");
        let slot_idx = slot.slot_index;
        assert!(adapter.commit_slot(slot_idx, stale_generation).is_err());
        assert_eq!(adapter.commit_slot(slot_idx, next_generation).expect("commit gen 2"), 10);
    }
}

#[test]
fn automatic_headless_rgba_fallback_preserves_ring_contract_and_pixel_staging() {
    let mut adapter = DesktopZeroCopyAdapter::with_automatic_fallback(
        None,
        16,
        16,
        SurfacePixelFormat::Rgba8UnormSrgb,
        false,
    )
    .expect("automatic headless fallback");

    assert_eq!(adapter.backend(), DesktopTextureBackend::HeadlessFallback);
    assert!(!adapter.is_zero_copy());
    assert!(adapter.fallback_reason().is_some());

    let pixels = vec![0x7F_u8; 16 * 16 * 4];
    let slot = adapter.acquire_write_slot().expect("headless write slot");
    assert!(matches!(slot.handle, NativeTextureHandle::HeadlessRgba { width: 16, height: 16 }));
    let (slot_idx, generation) = (slot.slot_index, slot.generation);
    slot.write_rgba_bytes(&pixels);
    assert_eq!(adapter.commit_slot(slot_idx, generation).expect("commit headless"), 1);

    let displayed = adapter
        .acquire_display_slot()
        .expect("display headless")
        .expect("slot ready");
    assert_eq!(displayed.rgba_staging.as_deref(), Some(pixels.as_slice()));

    let degraded = DesktopZeroCopyAdapter::from_descriptors(dxgi_triplet(32, 32, 0xC000), false)
        .expect("degraded fallback");
    assert_eq!(degraded.backend(), DesktopTextureBackend::HeadlessFallback);
    assert!(!degraded.is_zero_copy());
    assert!(
        degraded
            .fallback_reason()
            .expect("fallback reason")
            .contains("windows_dxgi")
    );
}
