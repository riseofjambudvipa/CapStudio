// SPDX-License-Identifier: Apache-2.0

/**
 * CapStudio Web Zero-Copy Canvas Bridge (WebGPU -> WebGL2 -> HeadlessRgba).
 * Validates `HtmlElementView` canvas IDs strictly against XSS and control characters
 * before creating or probing browser canvas contexts.
 */
(function (globalScope) {
  "use strict";

  const CANVAS_ID_PATTERN = /^[A-Za-z][A-Za-z0-9_-]{0,63}$/;
  const MAX_WIDTH = 7680;
  const MAX_HEIGHT = 4320;
  const registry = new Map();

  function isValidCanvasId(canvasId) {
    return typeof canvasId === "string" && CANVAS_ID_PATTERN.test(canvasId);
  }

  function isValidDimensions(width, height) {
    return (
      Number.isInteger(width) &&
      Number.isInteger(height) &&
      width >= 1 &&
      width <= MAX_WIDTH &&
      height >= 1 &&
      height <= MAX_HEIGHT
    );
  }

  function probeCapabilities() {
    const hasWebGpu =
      typeof navigator !== "undefined" && Boolean(navigator.gpu);
    let hasWebGl2 = false;
    if (typeof document !== "undefined") {
      try {
        const probe = document.createElement("canvas");
        const gl = probe.getContext("webgl2");
        hasWebGl2 = Boolean(gl);
        if (gl && typeof gl.getExtension === "function") {
          const loseCtx = gl.getExtension("WEBGL_lose_context");
          if (loseCtx && typeof loseCtx.loseContext === "function") {
            loseCtx.loseContext();
          }
        }
        probe.width = 0;
        probe.height = 0;
      } catch (_) {
        hasWebGl2 = false;
      }
    }
    return {
      hasWebGpu,
      hasWebGl2,
      crossOriginIsolated: Boolean(globalScope.crossOriginIsolated),
      supportsOffscreenCanvas: typeof OffscreenCanvas !== "undefined",
    };
  }

  function negotiateSurface(canvasId, width, height) {
    if (!isValidCanvasId(canvasId)) {
      throw new Error("Invalid HtmlElementView canvas ID");
    }
    if (!isValidDimensions(width, height)) {
      throw new Error("Invalid canvas surface dimensions");
    }
    if (registry.has(canvasId)) {
      releaseSurface(canvasId);
    }

    const caps = probeCapabilities();
    let backend = "headlessRgba";
    let backendTier = "headlessRgba";
    if (caps.hasWebGpu) {
      backend = "webgpu";
      backendTier = "webCanvas";
    } else if (caps.hasWebGl2) {
      backend = "webgl2";
      backendTier = "webCanvas";
    }

    let canvas = null;
    if (typeof document !== "undefined") {
      canvas = document.getElementById(canvasId);
      if (canvas) {
        const isCanvasEl =
          (typeof HTMLCanvasElement !== "undefined" && canvas instanceof HTMLCanvasElement) ||
          String(canvas.tagName || "").toUpperCase() === "CANVAS";
        if (!isCanvasEl) {
          throw new Error("Target DOM element for canvasId is not an HTMLCanvasElement");
        }
      } else {
        canvas = document.createElement("canvas");
        canvas.id = canvasId;
      }
      canvas.width = width;
      canvas.height = height;
    }

    const entry = {
      canvasId,
      width,
      height,
      backend,
      backendTier,
      isZeroCopy: backendTier === "webCanvas",
      crossOriginIsolated: caps.crossOriginIsolated,
      canvas,
    };
    registry.set(canvasId, entry);
    return {
      canvasId: entry.canvasId,
      width: entry.width,
      height: entry.height,
      backend: entry.backend,
      backendTier: entry.backendTier,
      isZeroCopy: entry.isZeroCopy,
      crossOriginIsolated: entry.crossOriginIsolated,
    };
  }

  function releaseSurface(canvasId) {
    if (!isValidCanvasId(canvasId)) {
      return false;
    }
    const entry = registry.get(canvasId);
    if (!entry) {
      return false;
    }
    if (entry.canvas) {
      if (entry.backend === "webgl2" && typeof entry.canvas.getContext === "function") {
        try {
          const gl = entry.canvas.getContext("webgl2");
          const loseExt = gl && typeof gl.getExtension === "function" ? gl.getExtension("WEBGL_lose_context") : null;
          if (loseExt && typeof loseExt.loseContext === "function") loseExt.loseContext();
        } catch (_) {}
      }
      entry.canvas.width = 0;
      entry.canvas.height = 0;
    }
    registry.delete(canvasId);
    return true;
  }

  globalScope.capstudioCanvasBridge = Object.freeze({
    isValidCanvasId,
    isValidDimensions,
    probeCapabilities,
    negotiateSurface,
    releaseSurface,
  });
})(typeof window !== "undefined" ? window : globalThis);
