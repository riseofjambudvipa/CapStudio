// SPDX-License-Identifier: Apache-2.0

#ifndef CAPSTUDIO_DMABUF_TEXTURE_H_
#define CAPSTUDIO_DMABUF_TEXTURE_H_

#include <EGL/egl.h>
#include <EGL/eglext.h>
#include <flutter_linux/flutter_linux.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define CAPSTUDIO_DMABUF_MAX_WIDTH 7680u
#define CAPSTUDIO_DMABUF_MAX_HEIGHT 4320u
#define CAPSTUDIO_DMABUF_STRIDE_ALIGN 4u

/// Zero-copy Linux DMA-BUF surface descriptor mirroring `DmaBufExportDescriptor`.
typedef struct CapStudioDmaBufDescriptor {
  int32_t fd;
  uint32_t fourcc;
  uint64_t modifier;
  uint32_t stride;
  uint32_t offset;
  uint32_t width;
  uint32_t height;
  uint64_t generation;
} CapStudioDmaBufDescriptor;

/// Validates DMA-BUF fd, bounds, stride alignment, and plane offset alignment.
static inline bool capstudio_dmabuf_descriptor_is_valid(
    const CapStudioDmaBufDescriptor* desc) {
  if (desc == NULL || desc->fd < 0 || desc->fourcc == 0u) {
    return false;
  }
  if (desc->width == 0u || desc->height == 0u ||
      desc->width > CAPSTUDIO_DMABUF_MAX_WIDTH ||
      desc->height > CAPSTUDIO_DMABUF_MAX_HEIGHT) {
    return false;
  }
  const uint64_t min_stride = (uint64_t)desc->width * 4u;
  if ((uint64_t)desc->stride < min_stride ||
      (desc->stride % CAPSTUDIO_DMABUF_STRIDE_ALIGN) != 0u) {
    return false;
  }
  if ((desc->offset % CAPSTUDIO_DMABUF_STRIDE_ALIGN) != 0u) {
    return false;
  }
  return true;
}

/// Populates an `EGL_LINUX_DMA_BUF_EXT` attribute list (requires >= 17 entries).
/// Returns the number of EGLAttrib elements written, or 0 on invalid input.
static inline size_t capstudio_dmabuf_build_egl_attribs(
    const CapStudioDmaBufDescriptor* desc,
    EGLAttrib* out_attribs,
    size_t capacity) {
  if (!capstudio_dmabuf_descriptor_is_valid(desc) || out_attribs == NULL ||
      capacity < 17u) {
    return 0u;
  }
  size_t i = 0u;
  out_attribs[i++] = EGL_WIDTH;
  out_attribs[i++] = (EGLAttrib)desc->width;
  out_attribs[i++] = EGL_HEIGHT;
  out_attribs[i++] = (EGLAttrib)desc->height;
  out_attribs[i++] = EGL_LINUX_DRM_FOURCC_EXT;
  out_attribs[i++] = (EGLAttrib)desc->fourcc;
  out_attribs[i++] = EGL_DMA_BUF_PLANE0_FD_EXT;
  out_attribs[i++] = (EGLAttrib)desc->fd;
  out_attribs[i++] = EGL_DMA_BUF_PLANE0_OFFSET_EXT;
  out_attribs[i++] = (EGLAttrib)desc->offset;
  out_attribs[i++] = EGL_DMA_BUF_PLANE0_PITCH_EXT;
  out_attribs[i++] = (EGLAttrib)desc->stride;
#ifdef EGL_DMA_BUF_PLANE0_MODIFIER_LO_EXT
  out_attribs[i++] = EGL_DMA_BUF_PLANE0_MODIFIER_LO_EXT;
  out_attribs[i++] = (EGLAttrib)(desc->modifier & 0xFFFFFFFFu);
  out_attribs[i++] = EGL_DMA_BUF_PLANE0_MODIFIER_HI_EXT;
  out_attribs[i++] = (EGLAttrib)(desc->modifier >> 32u);
#endif
  out_attribs[i++] = EGL_NONE;
  return i;
}

G_DECLARE_FINAL_TYPE(CapStudioDmaBufTexture,
                     capstudio_dmabuf_texture,
                     CAPSTUDIO,
                     DMABUF_TEXTURE,
                     FlTextureGL)

/// Creates a generation-fenced `FlTextureGL` adapter backed by `EGL_LINUX_DMA_BUF_EXT`.
CapStudioDmaBufTexture* capstudio_dmabuf_texture_new(
    FlTextureRegistrar* registrar);

/// Binds a validated DMA-BUF descriptor for the active swap-ring generation.
bool capstudio_dmabuf_texture_update(CapStudioDmaBufTexture* self,
                                     const CapStudioDmaBufDescriptor* desc);

/// Invalidates the current generation and releases the imported EGLImageKHR.
void capstudio_dmabuf_texture_invalidate(CapStudioDmaBufTexture* self,
                                         uint64_t generation);

#ifdef __cplusplus
}  // extern "C"
#endif

#endif  // CAPSTUDIO_DMABUF_TEXTURE_H_
