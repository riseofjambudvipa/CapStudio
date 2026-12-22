// SPDX-License-Identifier: Apache-2.0

//! Platform-native desktop zero-copy surface descriptors for Linux DMA-BUF
//! (`EGL_LINUX_DMA_BUF_EXT`), macOS `IOSurface`/`CVPixelBuffer`, and Windows DXGI shared
//! NT handles.

use capstudio_render::external_texture::NativeTextureHandle;
use serde::{Deserialize, Serialize};

use crate::desktop_zero_copy::{
    CV_PIXEL_FORMAT_32BGRA, CV_PIXEL_FORMAT_32RGBA, DMABUF_STRIDE_ALIGNMENT, DRM_FORMAT_ABGR8888,
    DRM_FORMAT_ARGB8888, DRM_FORMAT_XBGR8888, DRM_FORMAT_XRGB8888, DXGI_FORMAT_B8G8R8A8_UNORM,
    DXGI_FORMAT_B8G8R8A8_UNORM_SRGB, DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_FORMAT_R8G8B8A8_UNORM_SRGB,
    DesktopTextureBackend, IOSURFACE_ROW_ALIGNMENT,
};
use crate::error::{BridgeError, BridgeResult};
use crate::surface_lifecycle::{SurfacePixelFormat, validate_surface_dimensions};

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
