// SPDX-License-Identifier: Apache-2.0

#ifndef CAPSTUDIO_DXGI_TEXTURE_H_
#define CAPSTUDIO_DXGI_TEXTURE_H_

#include <cstddef>
#include <cstdint>
#include <mutex>

#include <flutter/texture_registrar.h>

namespace capstudio {

inline constexpr uint32_t kCapStudioDxgiMaxWidth = 7680u;
inline constexpr uint32_t kCapStudioDxgiMaxHeight = 4320u;
inline constexpr uint32_t kCapStudioDxgiFormatRgba8Unorm = 28u;
inline constexpr uint32_t kCapStudioDxgiFormatRgba8UnormSrgb = 29u;
inline constexpr uint32_t kCapStudioDxgiFormatBgra8Unorm = 87u;
inline constexpr uint32_t kCapStudioDxgiFormatBgra8UnormSrgb = 91u;

/// Zero-copy Windows DXGI shared surface descriptor mirroring `DxgiSharedSurfaceDescriptor`.
struct CapStudioDxgiSharedDescriptor {
  uint64_t nt_handle = 0;
  uint64_t luid = 0;
  uint32_t dxgi_format = 0;
  uint32_t width = 0;
  uint32_t height = 0;
  uint64_t generation = 0;
};

/// Validates non-zero NT handle, adapter LUID, supported DXGI format, and 8K bounds.
inline bool IsValidDxgiSharedDescriptor(
    const CapStudioDxgiSharedDescriptor& desc) noexcept {
  if (desc.nt_handle == 0u || desc.luid == 0u) {
    return false;
  }
  if (desc.width == 0u || desc.height == 0u ||
      desc.width > kCapStudioDxgiMaxWidth ||
      desc.height > kCapStudioDxgiMaxHeight) {
    return false;
  }
  return desc.dxgi_format == kCapStudioDxgiFormatBgra8Unorm ||
         desc.dxgi_format == kCapStudioDxgiFormatBgra8UnormSrgb ||
         desc.dxgi_format == kCapStudioDxgiFormatRgba8Unorm ||
         desc.dxgi_format == kCapStudioDxgiFormatRgba8UnormSrgb;
}

/// Maps a validated DXGI format to `FlutterDesktopPixelFormat`.
inline FlutterDesktopPixelFormat ToFlutterPixelFormat(
    uint32_t dxgi_format) noexcept {
  if (dxgi_format == kCapStudioDxgiFormatRgba8Unorm ||
      dxgi_format == kCapStudioDxgiFormatRgba8UnormSrgb) {
    return kFlutterDesktopPixelFormatRGBA8888;
  }
  return kFlutterDesktopPixelFormatBGRA8888;
}

/// Generation-fenced adapter bridging DXGI shared NT handles to Flutter's GPU surface callback.
class CapStudioDxgiTextureAdapter final {
 public:
  CapStudioDxgiTextureAdapter() = default;

  bool UpdateDescriptor(const CapStudioDxgiSharedDescriptor& desc) {
    if (!IsValidDxgiSharedDescriptor(desc)) {
      return false;
    }
    std::lock_guard<std::mutex> lock(mutex_);
    if (desc.generation < active_generation_) {
      return false;
    }
    active_generation_ = desc.generation;
    current_ = desc;
    has_surface_ = true;
    descriptor_ = {};
    descriptor_.struct_size = sizeof(FlutterDesktopGpuSurfaceDescriptor);
    descriptor_.handle = reinterpret_cast<void*>(static_cast<uintptr_t>(desc.nt_handle));
    descriptor_.width = desc.width;
    descriptor_.height = desc.height;
    descriptor_.visible_width = desc.width;
    descriptor_.visible_height = desc.height;
    descriptor_.format = ToFlutterPixelFormat(desc.dxgi_format);
    descriptor_.release_callback = nullptr;
    descriptor_.release_context = nullptr;
    return true;
  }

  void Invalidate(uint64_t generation) {
    std::lock_guard<std::mutex> lock(mutex_);
    if (generation >= active_generation_) {
      active_generation_ = generation;
      has_surface_ = false;
      descriptor_ = {};
    }
  }

  const FlutterDesktopGpuSurfaceDescriptor* ObtainGpuSurface(
      size_t /*width*/,
      size_t /*height*/) const {
    std::lock_guard<std::mutex> lock(mutex_);
    return has_surface_ ? &descriptor_ : nullptr;
  }

 private:
  mutable std::mutex mutex_;
  uint64_t active_generation_ = 0;
  bool has_surface_ = false;
  CapStudioDxgiSharedDescriptor current_{};
  FlutterDesktopGpuSurfaceDescriptor descriptor_{};
};

}  // namespace capstudio

#endif  // CAPSTUDIO_DXGI_TEXTURE_H_
