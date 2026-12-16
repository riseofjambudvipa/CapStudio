// SPDX-License-Identifier: Apache-2.0

//! Desktop zero-copy GPU texture descriptors and lifecycle adapter for Linux DMA-BUF
//! (`EGL_LINUX_DMA_BUF_EXT`), macOS `IOSurface`/`CVPixelBuffer`, and Windows DXGI shared
//! NT handles, bridged into [`TripleBufferSwapRing`] with automatic `HeadlessRgba` fallback.

use capstudio_render::external_texture::{
    ExternalTextureTarget, NativeTextureHandle, SWAP_RING_SLOTS, TextureSlot, TripleBufferSwapRing,
};
use serde::{Deserialize, Serialize};

use crate::error::{BridgeError, BridgeResult};
use crate::surface_lifecycle::{
    SurfaceDescriptor, SurfacePixelFormat, SurfaceProducerRegistry, validate_surface_dimensions,
};

/// Linux DRM fourcc codes for 32-bit packed RGBA/BGRA/RGBX/BGRX formats.
pub const DRM_FORMAT_ABGR8888: u32 = 0x3432_4241;
pub const DRM_FORMAT_ARGB8888: u32 = 0x3432_5241;
pub const DRM_FORMAT_XBGR8888: u32 = 0x3432_4258;
pub const DRM_FORMAT_XRGB8888: u32 = 0x3432_5258;

/// macOS CoreVideo `OSType` pixel formats (`'BGRA'` and `'RGBA'`).
pub const CV_PIXEL_FORMAT_32BGRA: u32 = 0x4247_5241;
pub const CV_PIXEL_FORMAT_32RGBA: u32 = 0x5247_4241;

/// Windows DXGI 32-bit RGBA/BGRA format enum values.
pub const DXGI_FORMAT_R8G8B8A8_UNORM: u32 = 28;
pub const DXGI_FORMAT_R8G8B8A8_UNORM_SRGB: u32 = 29;
pub const DXGI_FORMAT_B8G8R8A8_UNORM: u32 = 87;
pub const DXGI_FORMAT_B8G8R8A8_UNORM_SRGB: u32 = 91;

/// Required byte alignments for Linux DMA-BUF stride/offset and macOS IOSurface rows.
pub const DMABUF_STRIDE_ALIGNMENT: u32 = 4;
pub const IOSURFACE_ROW_ALIGNMENT: u32 = 16;

/// Active desktop zero-copy texture backend or software fallback mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DesktopTextureBackend {
    LinuxDmaBuf,
    MacOsIoSurface,
    WindowsDxgi,
    HeadlessFallback,
}

impl DesktopTextureBackend {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::LinuxDmaBuf => "linux_dmabuf",
            Self::MacOsIoSurface => "macos_iosurface",
            Self::WindowsDxgi => "windows_dxgi",
            Self::HeadlessFallback => "headless_rgba_fallback",
        }
    }
}

/// Linux `EGL_LINUX_DMA_BUF_EXT` zero-copy exported surface descriptor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DmaBufExportDescriptor {
    pub fd: i32,
    pub fourcc: u32,
    pub modifier: u64,
    pub stride: u32,
    pub offset: u32,
    pub width: u32,
    pub height: u32,
}

impl DmaBufExportDescriptor {
    /// Validates fd (`>= 0`), dimensions (`1..=8K`), fourcc, stride, and offset alignment.
    pub fn validate(&self) -> BridgeResult<()> {
        if self.fd < 0 {
            return Err(BridgeError::CodecError(format!("invalid Linux DMA-BUF fd {}", self.fd)));
        }
        validate_surface_dimensions(self.width, self.height)?;
        if self.pixel_format().is_none() {
            return Err(BridgeError::CodecError(format!("unsupported DMA-BUF fourcc 0x{:08x}", self.fourcc)));
        }
        let min_stride = self.width.checked_mul(DMABUF_STRIDE_ALIGNMENT)
            .ok_or(BridgeError::InvalidDimensions { width: self.width, height: self.height })?;
        if self.stride < min_stride || !self.stride.is_multiple_of(DMABUF_STRIDE_ALIGNMENT) {
            return Err(BridgeError::CodecError(format!(
                "invalid DMA-BUF stride {} (min {min_stride}, align {DMABUF_STRIDE_ALIGNMENT})", self.stride
            )));
        }
        if !self.offset.is_multiple_of(DMABUF_STRIDE_ALIGNMENT) {
            return Err(BridgeError::CodecError(format!("misaligned DMA-BUF offset {}", self.offset)));
        }
        if u64::from(self.stride).checked_mul(u64::from(self.height)).and_then(|b| b.checked_add(u64::from(self.offset))).is_none() {
            return Err(BridgeError::InvalidDimensions { width: self.width, height: self.height });
        }
        Ok(())
    }

    #[must_use]
    pub const fn pixel_format(&self) -> Option<SurfacePixelFormat> {
        match self.fourcc {
            DRM_FORMAT_ABGR8888 | DRM_FORMAT_XBGR8888 => Some(SurfacePixelFormat::Rgba8UnormSrgb),
            DRM_FORMAT_ARGB8888 | DRM_FORMAT_XRGB8888 => Some(SurfacePixelFormat::Bgra8UnormSrgb),
            _ => None,
        }
    }

    pub fn to_native_handle(&self) -> BridgeResult<NativeTextureHandle> {
        self.validate()?;
        Ok(NativeTextureHandle::DmaBufFd { fd: self.fd, modifier: self.modifier, stride: self.stride })
    }
}

/// macOS `CVPixelBuffer` / `IOSurfaceID` zero-copy surface descriptor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct IoSurfaceDescriptor {
    pub io_surface_id: u32,
    pub bytes_per_row: u32,
    pub pixel_format: u32,
    pub width: u32,
    pub height: u32,
}

impl IoSurfaceDescriptor {
    /// Validates non-zero `IOSurfaceID`, dimensions, CoreVideo format, and 16-byte row alignment.
    pub fn validate(&self) -> BridgeResult<()> {
        if self.io_surface_id == 0 {
            return Err(BridgeError::CodecError("invalid macOS IOSurfaceID 0".to_string()));
        }
        validate_surface_dimensions(self.width, self.height)?;
        if self.surface_pixel_format().is_none() {
            return Err(BridgeError::CodecError(format!("unsupported CoreVideo pixel_format 0x{:08x}", self.pixel_format)));
        }
        let min_row = self.width.checked_mul(4)
            .ok_or(BridgeError::InvalidDimensions { width: self.width, height: self.height })?;
        if self.bytes_per_row < min_row || !self.bytes_per_row.is_multiple_of(IOSURFACE_ROW_ALIGNMENT) {
            return Err(BridgeError::CodecError(format!(
                "invalid IOSurface bytes_per_row {} (min {min_row}, align {IOSURFACE_ROW_ALIGNMENT})", self.bytes_per_row
            )));
        }
        Ok(())
    }

    #[must_use]
    pub const fn surface_pixel_format(&self) -> Option<SurfacePixelFormat> {
        match self.pixel_format {
            CV_PIXEL_FORMAT_32BGRA => Some(SurfacePixelFormat::Bgra8UnormSrgb),
            CV_PIXEL_FORMAT_32RGBA => Some(SurfacePixelFormat::Rgba8UnormSrgb),
            _ => None,
        }
    }

    pub fn to_native_handle(&self) -> BridgeResult<NativeTextureHandle> {
        self.validate()?;
        Ok(NativeTextureHandle::IoSurface { ptr: u64::from(self.io_surface_id), plane: 0, stride: self.bytes_per_row })
    }
}

/// Windows DXGI shared NT handle surface descriptor (`FlutterDesktopGpuSurfaceDescriptor`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DxgiSharedSurfaceDescriptor {
    pub nt_handle: u64,
    pub luid: u64,
    pub dxgi_format: u32,
    pub width: u32,
    pub height: u32,
}

impl DxgiSharedSurfaceDescriptor {
    /// Validates non-zero NT handle, non-zero adapter LUID, DXGI format, and dimensions.
    pub fn validate(&self) -> BridgeResult<()> {
        if self.nt_handle == 0 {
            return Err(BridgeError::CodecError("invalid Windows DXGI nt_handle 0".to_string()));
        }
        if self.luid == 0 {
            return Err(BridgeError::CodecError("invalid Windows DXGI adapter luid 0".to_string()));
        }
        validate_surface_dimensions(self.width, self.height)?;
        if self.surface_pixel_format().is_none() {
            return Err(BridgeError::CodecError(format!("unsupported Windows DXGI format {}", self.dxgi_format)));
        }
        Ok(())
    }

    #[must_use]
    pub const fn surface_pixel_format(&self) -> Option<SurfacePixelFormat> {
        match self.dxgi_format {
            DXGI_FORMAT_B8G8R8A8_UNORM | DXGI_FORMAT_B8G8R8A8_UNORM_SRGB => Some(SurfacePixelFormat::Bgra8UnormSrgb),
            DXGI_FORMAT_R8G8B8A8_UNORM | DXGI_FORMAT_R8G8B8A8_UNORM_SRGB => Some(SurfacePixelFormat::Rgba8UnormSrgb),
            _ => None,
        }
    }

    pub fn to_native_handle(&self) -> BridgeResult<NativeTextureHandle> {
        self.validate()?;
        let stride = self.width.checked_mul(4)
            .ok_or(BridgeError::InvalidDimensions { width: self.width, height: self.height })?;
        Ok(NativeTextureHandle::DxgiNtHandle { handle: self.nt_handle, keyed_mutex_key: 0, stride })
    }
}

/// Unified desktop zero-copy surface descriptor across Linux, macOS, and Windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DesktopZeroCopyDescriptor {
    LinuxDmaBuf(DmaBufExportDescriptor),
    MacOsIoSurface(IoSurfaceDescriptor),
    WindowsDxgi(DxgiSharedSurfaceDescriptor),
}

impl DesktopZeroCopyDescriptor {
    pub fn validate(&self) -> BridgeResult<()> {
        match self {
            Self::LinuxDmaBuf(d) => d.validate(),
            Self::MacOsIoSurface(d) => d.validate(),
            Self::WindowsDxgi(d) => d.validate(),
        }
    }

    #[must_use]
    pub const fn backend(&self) -> DesktopTextureBackend {
        match self {
            Self::LinuxDmaBuf(_) => DesktopTextureBackend::LinuxDmaBuf,
            Self::MacOsIoSurface(_) => DesktopTextureBackend::MacOsIoSurface,
            Self::WindowsDxgi(_) => DesktopTextureBackend::WindowsDxgi,
        }
    }

    #[must_use]
    pub const fn dimensions(&self) -> (u32, u32) {
        match self {
            Self::LinuxDmaBuf(d) => (d.width, d.height),
            Self::MacOsIoSurface(d) => (d.width, d.height),
            Self::WindowsDxgi(d) => (d.width, d.height),
        }
    }

    #[must_use]
    pub const fn pixel_format(&self) -> Option<SurfacePixelFormat> {
        match self {
            Self::LinuxDmaBuf(d) => d.pixel_format(),
            Self::MacOsIoSurface(d) => d.surface_pixel_format(),
            Self::WindowsDxgi(d) => d.surface_pixel_format(),
        }
    }

    pub fn to_native_handle(&self) -> BridgeResult<NativeTextureHandle> {
        match self {
            Self::LinuxDmaBuf(d) => d.to_native_handle(),
            Self::MacOsIoSurface(d) => d.to_native_handle(),
            Self::WindowsDxgi(d) => d.to_native_handle(),
        }
    }
}

type ValidatedRingParts = (
    DesktopTextureBackend,
    u32,
    u32,
    SurfacePixelFormat,
    [NativeTextureHandle; SWAP_RING_SLOTS],
);

fn validate_ring_descriptors(
    descriptors: &[DesktopZeroCopyDescriptor; SWAP_RING_SLOTS],
) -> BridgeResult<ValidatedRingParts> {
    let first_backend = descriptors[0].backend();
    let (width, height) = descriptors[0].dimensions();
    let first_format = descriptors[0].pixel_format().ok_or_else(|| {
        BridgeError::CodecError(format!("unsupported pixel format on {}", first_backend.as_str()))
    })?;
    let mut handles = [NativeTextureHandle::HeadlessRgba { width, height }; SWAP_RING_SLOTS];
    for (idx, desc) in descriptors.iter().enumerate() {
        if desc.backend() != first_backend {
            return Err(BridgeError::CodecError(format!(
                "slot {idx} backend {} != slot 0 backend {}", desc.backend().as_str(), first_backend.as_str()
            )));
        }
        if desc.dimensions() != (width, height) {
            let (w, h) = desc.dimensions();
            return Err(BridgeError::InvalidDimensions { width: w, height: h });
        }
        if desc.pixel_format() != Some(first_format) {
            return Err(BridgeError::CodecError(format!("slot {idx} pixel format != slot 0")));
        }
        handles[idx] = desc.to_native_handle()?;
    }
    Ok((first_backend, width, height, first_format, handles))
}

/// Bridges Linux DMA-BUF, macOS IOSurface, and Windows DXGI descriptors into a
/// generation-fenced [`TripleBufferSwapRing`] with automatic `HeadlessRgba` fallback.
#[derive(Debug, Clone)]
pub struct DesktopZeroCopyAdapter {
    backend: DesktopTextureBackend,
    pixel_format: SurfacePixelFormat,
    hardware_sharing_available: bool,
    fallback_reason: Option<String>,
    ring: TripleBufferSwapRing,
}

impl DesktopZeroCopyAdapter {
    /// Creates an adapter from 3 desktop descriptors, falling back to `HeadlessRgba` when
    /// `hardware_sharing_available` is `false`.
    pub fn from_descriptors(
        descriptors: [DesktopZeroCopyDescriptor; SWAP_RING_SLOTS],
        hardware_sharing_available: bool,
    ) -> BridgeResult<Self> {
        let (native_backend, width, height, pixel_format, native_handles) =
            validate_ring_descriptors(&descriptors)?;
        let (backend, handles, fallback_reason) = if hardware_sharing_available {
            (native_backend, native_handles, None)
        } else {
            (
                DesktopTextureBackend::HeadlessFallback,
                [NativeTextureHandle::HeadlessRgba { width, height }; SWAP_RING_SLOTS],
                Some(format!("hardware sharing unavailable for {}; fell back to HeadlessRgba", native_backend.as_str())),
            )
        };
        let ring = TripleBufferSwapRing::new(width, height, pixel_format.to_render_format(), handles)
            .map_err(|err| BridgeError::CodecError(err.to_string()))?;
        Ok(Self { backend, pixel_format, hardware_sharing_available, fallback_reason, ring })
    }

    /// Creates an adapter with automatic `HeadlessRgba` fallback when hardware sharing is
    /// unavailable or no native descriptors are supplied.
    pub fn with_automatic_fallback(
        descriptors: Option<[DesktopZeroCopyDescriptor; SWAP_RING_SLOTS]>,
        width: u32,
        height: u32,
        pixel_format: SurfacePixelFormat,
        hardware_sharing_available: bool,
    ) -> BridgeResult<Self> {
        if hardware_sharing_available
            && let Some(descs) = descriptors
        {
            return Self::from_descriptors(descs, true);
        }
        validate_surface_dimensions(width, height)?;
        let handles = [NativeTextureHandle::HeadlessRgba { width, height }; SWAP_RING_SLOTS];
        let ring = TripleBufferSwapRing::new(width, height, pixel_format.to_render_format(), handles)
            .map_err(|err| BridgeError::CodecError(err.to_string()))?;
        let reason = if !hardware_sharing_available {
            "hardware texture sharing unavailable; using HeadlessRgba fallback"
        } else {
            "no native descriptors provided; using HeadlessRgba fallback"
        };
        Ok(Self {
            backend: DesktopTextureBackend::HeadlessFallback,
            pixel_format,
            hardware_sharing_available,
            fallback_reason: Some(reason.to_string()),
            ring,
        })
    }

    /// Registers this adapter's 3-slot native handles into a [`SurfaceProducerRegistry`].
    pub fn register_in_registry(
        &self,
        registry: &mut SurfaceProducerRegistry,
        flutter_texture_id: i64,
    ) -> BridgeResult<SurfaceDescriptor> {
        let (width, height) = self.ring.dimensions();
        let slots = self.ring.slots();
        let handles = [slots[0].handle, slots[1].handle, slots[2].handle];
        registry.register_external_surface(flutter_texture_id, width, height, self.pixel_format, handles)
    }

    pub fn invalidate_generation(&mut self) -> u64 { self.ring.invalidate_generation() }

    pub fn resume_with_descriptors(
        &mut self,
        descriptors: [DesktopZeroCopyDescriptor; SWAP_RING_SLOTS],
    ) -> BridgeResult<u64> {
        let (native_backend, width, height, pixel_format, native_handles) =
            validate_ring_descriptors(&descriptors)?;
        let handles = if self.hardware_sharing_available {
            self.backend = native_backend;
            self.fallback_reason = None;
            native_handles
        } else {
            self.backend = DesktopTextureBackend::HeadlessFallback;
            [NativeTextureHandle::HeadlessRgba { width, height }; SWAP_RING_SLOTS]
        };
        self.pixel_format = pixel_format;
        self.ring.resume_generation(width, height, handles).map_err(|err| BridgeError::CodecError(err.to_string()))
    }

    pub fn acquire_write_slot(&mut self) -> BridgeResult<&mut TextureSlot> {
        self.ring.acquire_write_slot().map_err(|err| BridgeError::CodecError(err.to_string()))
    }
    pub fn commit_slot(&mut self, slot_index: usize, generation: u64) -> BridgeResult<u64> {
        self.ring.commit_slot(slot_index, generation).map_err(|err| BridgeError::CodecError(err.to_string()))
    }
    pub fn acquire_display_slot(&mut self) -> BridgeResult<Option<&TextureSlot>> {
        self.ring.acquire_display_slot().map_err(|err| BridgeError::CodecError(err.to_string()))
    }
    #[must_use]
    pub const fn backend(&self) -> DesktopTextureBackend { self.backend }
    #[must_use]
    pub fn is_zero_copy(&self) -> bool { self.ring.is_zero_copy() }
    #[must_use]
    pub fn fallback_reason(&self) -> Option<&str> { self.fallback_reason.as_deref() }
    #[must_use]
    pub const fn generation(&self) -> u64 { self.ring.generation() }
    #[must_use]
    pub fn dimensions(&self) -> (u32, u32) { self.ring.dimensions() }
    #[must_use]
    pub const fn pixel_format(&self) -> SurfacePixelFormat { self.pixel_format }
    #[must_use]
    pub const fn ring(&self) -> &TripleBufferSwapRing { &self.ring }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_dmabuf(fd: i32) -> DmaBufExportDescriptor {
        DmaBufExportDescriptor { fd, fourcc: DRM_FORMAT_ABGR8888, modifier: 0, stride: 7680, offset: 0, width: 1920, height: 1080 }
    }
    fn sample_iosurface(id: u32) -> IoSurfaceDescriptor {
        IoSurfaceDescriptor { io_surface_id: id, bytes_per_row: 7680, pixel_format: CV_PIXEL_FORMAT_32BGRA, width: 1920, height: 1080 }
    }
    fn sample_dxgi(handle: u64) -> DxgiSharedSurfaceDescriptor {
        DxgiSharedSurfaceDescriptor { nt_handle: handle, luid: 0x0001_0000_0000_ABCD, dxgi_format: DXGI_FORMAT_B8G8R8A8_UNORM, width: 1920, height: 1080 }
    }

    #[test]
    fn dmabuf_descriptor_validates_positive_and_rejects_negative_invariants() {
        let valid = sample_dmabuf(12);
        assert!(matches!(valid.to_native_handle().expect("valid dmabuf"), NativeTextureHandle::DmaBufFd { fd: 12, modifier: 0, stride: 7680 }));
        assert!(DmaBufExportDescriptor { fd: -1, ..valid }.validate().is_err());
        assert!(DmaBufExportDescriptor { width: 0, ..valid }.validate().is_err());
        assert!(DmaBufExportDescriptor { height: 0, ..valid }.validate().is_err());
        assert!(DmaBufExportDescriptor { stride: 7676, ..valid }.validate().is_err());
        assert!(DmaBufExportDescriptor { stride: 7682, ..valid }.validate().is_err());
        assert!(DmaBufExportDescriptor { offset: 2, ..valid }.validate().is_err());
        assert!(DmaBufExportDescriptor { fourcc: 0, ..valid }.validate().is_err());
    }

    #[test]
    fn iosurface_and_dxgi_descriptors_enforce_validation_invariants() {
        let ios = sample_iosurface(401);
        assert!(matches!(ios.to_native_handle().expect("valid iosurface"), NativeTextureHandle::IoSurface { ptr: 401, plane: 0, stride: 7680 }));
        assert!(IoSurfaceDescriptor { io_surface_id: 0, ..ios }.validate().is_err());
        assert!(IoSurfaceDescriptor { bytes_per_row: 7684, ..ios }.validate().is_err());
        assert!(IoSurfaceDescriptor { pixel_format: 0x1234, ..ios }.validate().is_err());
        let dxgi = sample_dxgi(0xBEEF);
        assert!(matches!(dxgi.to_native_handle().expect("valid dxgi"), NativeTextureHandle::DxgiNtHandle { handle: 0xBEEF, keyed_mutex_key: 0, stride: 7680 }));
        assert!(DxgiSharedSurfaceDescriptor { nt_handle: 0, ..dxgi }.validate().is_err());
        assert!(DxgiSharedSurfaceDescriptor { luid: 0, ..dxgi }.validate().is_err());
        assert!(DxgiSharedSurfaceDescriptor { dxgi_format: 999, ..dxgi }.validate().is_err());
    }

    #[test]
    fn adapter_bridges_zero_copy_ring_and_falls_back_to_headless_when_unavailable() {
        let descs = [
            DesktopZeroCopyDescriptor::LinuxDmaBuf(sample_dmabuf(10)),
            DesktopZeroCopyDescriptor::LinuxDmaBuf(sample_dmabuf(11)),
            DesktopZeroCopyDescriptor::LinuxDmaBuf(sample_dmabuf(12)),
        ];
        let mut native_adapter = DesktopZeroCopyAdapter::from_descriptors(descs, true).expect("native adapter");
        assert!(native_adapter.is_zero_copy());
        assert_eq!(native_adapter.backend(), DesktopTextureBackend::LinuxDmaBuf);
        let slot = native_adapter.acquire_write_slot().expect("write slot");
        let (idx, generation) = (slot.slot_index, slot.generation);
        assert_eq!(native_adapter.commit_slot(idx, generation).expect("commit"), 1);
        assert!(native_adapter.acquire_display_slot().expect("display").is_some());
        let fallback = DesktopZeroCopyAdapter::from_descriptors(descs, false).expect("headless fallback");
        assert!(!fallback.is_zero_copy());
        assert_eq!(fallback.backend(), DesktopTextureBackend::HeadlessFallback);
        assert!(fallback.fallback_reason().is_some());
    }
}
