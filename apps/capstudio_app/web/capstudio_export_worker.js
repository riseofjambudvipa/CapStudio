// SPDX-License-Identifier: Apache-2.0

/**
 * CapStudio Dedicated Web Export Worker (Milestone 12.2).
 * Pipeline: OffscreenCanvas -> WebCodecs VideoEncoder/AudioEncoder -> chunked fMP4 -> OPFS
 * `createSyncAccessHandle()`, with automatic single-threaded WASM SIMD fallback when
 * `SharedArrayBuffer`/COOP-COEP or WebCodecs is unavailable.
 */
(function (workerScope) {
  "use strict";

  const MAX_WIDTH = 7680;
  const MAX_HEIGHT = 4320;
  const MAX_FILENAME_LEN = 128;
  // Minimal valid WebAssembly v128 SIMD module for runtime feature probing.
  const WASM_SIMD_PROBE = new Uint8Array([
    0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,
    0x01, 0x05, 0x01, 0x60, 0x00, 0x01, 0x7b,
    0x03, 0x02, 0x01, 0x00,
    0x0a, 0x0a, 0x01, 0x08, 0x00, 0x41, 0x00, 0xfd, 0x0f, 0x0b,
  ]);

  let activeSession = null;

  function isValidOpfsFilename(name) {
    if (typeof name !== "string" || name.length === 0 || name.length > MAX_FILENAME_LEN) {
      return false;
    }
    if (name === "." || name === ".." || name.includes("..")) return false;
    if (name.includes("/") || name.includes("\\") || name.includes("\0")) return false;
    for (let i = 0; i < name.length; i += 1) {
      if (name.charCodeAt(i) < 0x20 || name.charCodeAt(i) === 0x7f) return false;
    }
    return true;
  }

  function isValidDimensions(width, height) {
    return (
      Number.isInteger(width) &&
      Number.isInteger(height) &&
      width >= 2 &&
      height >= 2 &&
      width <= MAX_WIDTH &&
      height <= MAX_HEIGHT &&
      width % 2 === 0 &&
      height % 2 === 0
    );
  }

  function probeWasmSimd() {
    try {
      return typeof WebAssembly !== "undefined" && WebAssembly.validate(WASM_SIMD_PROBE);
    } catch (_) {
      return false;
    }
  }

  function probeWorkerCapabilities() {
    const hasOffscreenCanvas = typeof OffscreenCanvas !== "undefined";
    const hasWebGpu = typeof navigator !== "undefined" && Boolean(navigator.gpu);
    let hasWebGl2 = false;
    if (hasOffscreenCanvas) {
      try {
        const probe = new OffscreenCanvas(2, 2);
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
    const hasVideoEncoder = typeof VideoEncoder !== "undefined";
    const hasAudioEncoder = typeof AudioEncoder !== "undefined";
    const hasOpfsSyncAccessHandle =
      typeof navigator !== "undefined" &&
      Boolean(navigator.storage && typeof navigator.storage.getDirectory === "function") &&
      typeof FileSystemFileHandle !== "undefined" &&
      typeof FileSystemFileHandle.prototype.createSyncAccessHandle === "function";
    const crossOriginIsolated = Boolean(workerScope.crossOriginIsolated);
    const hasSharedArrayBuffer = typeof SharedArrayBuffer !== "undefined";
    const hasWasmSimd = probeWasmSimd();

    const mode = negotiateExecutionMode({
      hasWebGpu,
      hasWebGl2,
      hasVideoEncoder,
      hasOffscreenCanvas,
      hasOpfsSyncAccessHandle,
      crossOriginIsolated,
      hasSharedArrayBuffer,
    });

    return {
      mode,
      hasWebGpu,
      hasWebGl2,
      hasVideoEncoder,
      hasAudioEncoder,
      hasOffscreenCanvas,
      hasOpfsSyncAccessHandle,
      crossOriginIsolated,
      hasSharedArrayBuffer,
      hasWasmSimd,
      requiresSingleThreadFallback: mode === "singleThreadWasmSimdFallback",
    };
  }

  function negotiateExecutionMode(caps) {
    if (!caps.crossOriginIsolated || !caps.hasSharedArrayBuffer) {
      return "singleThreadWasmSimdFallback";
    }
    if (!caps.hasOffscreenCanvas || !caps.hasOpfsSyncAccessHandle || !caps.hasVideoEncoder) {
      return "singleThreadWasmSimdFallback";
    }
    if (caps.hasWebGpu) return "webGpuWorkerOpfs";
    if (caps.hasWebGl2) return "webGl2WorkerOpfs";
    return "singleThreadWasmSimdFallback";
  }

  function wrapFmp4MediaChunk(sequenceNumber, payloadBytes) {
    const mdatSize = 8 + payloadBytes.byteLength;
    const moofSize = 24;
    const out = new Uint8Array(moofSize + mdatSize);
    const view = new DataView(out.buffer);
    // Valid 24-byte moof (8-byte header + 16-byte mfhd FullBox) + mdat box.
    view.setUint32(0, moofSize);
    out.set([0x6d, 0x6f, 0x6f, 0x66], 4); // 'moof'
    view.setUint32(8, 16);
    out.set([0x6d, 0x66, 0x68, 0x64], 12); // 'mfhd'
    view.setUint32(16, 0); // version/flags
    view.setUint32(20, sequenceNumber >>> 0);
    view.setUint32(moofSize, mdatSize);
    out.set([0x6d, 0x64, 0x61, 0x74], moofSize + 4); // 'mdat'
    out.set(payloadBytes, moofSize + 8);
    return out;
  }

  async function openOpfsSyncHandle(filename) {
    const root = await navigator.storage.getDirectory();
    const fileHandle = await root.getFileHandle(filename, { create: true });
    const syncHandle = await fileHandle.createSyncAccessHandle();
    try {
      syncHandle.truncate(0);
      return syncHandle;
    } catch (err) {
      try { syncHandle.close(); } catch (_) {}
      throw err;
    }
  }

  function commitSegmentBytes(session, segmentBytes) {
    if (session.cancelled) {
      workerScope.postMessage({ type: "cancelled", segmentsWritten: session.sequenceNumber });
      return;
    }
    session.sequenceNumber += 1;
    const MAX_FALLBACK_BYTES = 256 * 1024 * 1024;
    if (session.syncHandle) {
      session.syncHandle.write(segmentBytes, { at: session.bytesWritten });
      session.syncHandle.flush();
    } else {
      if (session.bytesWritten + segmentBytes.byteLength > MAX_FALLBACK_BYTES) {
        throw new Error("Fallback in-memory export exceeded 256 MiB safety cap");
      }
      session.fallbackChunks.push(segmentBytes);
    }
    session.bytesWritten += segmentBytes.byteLength;
    workerScope.postMessage({
      type: "segmentCommitted",
      segmentIndex: session.sequenceNumber,
      byteLength: segmentBytes.byteLength,
      totalBytesWritten: session.bytesWritten,
      mode: session.mode,
    });
  }

  let sessionStarting = false;
  let cancelRequestedWhileStarting = false;
  let pendingTeardown = Promise.resolve();

  function enqueueCancel() {
    commandQueue = commandQueue
      .then(() => cancelSession())
      .catch(() => {});
  }

  async function teardownSessionResources(session, removeOpfsEntry) {
    try { if (session.videoEncoder) session.videoEncoder.close(); } catch (_) {}
    try { if (session.audioEncoder) session.audioEncoder.close(); } catch (_) {}
    try { if (session.syncHandle) session.syncHandle.close(); } catch (_) {}
    if (session.canvas) {
      try { session.canvas.width = 0; session.canvas.height = 0; } catch (_) {}
      session.canvas = null;
    }
    session.videoEncoder = null;
    session.audioEncoder = null;
    const hadSyncHandle = Boolean(session.syncHandle);
    session.syncHandle = null;
    if (
      removeOpfsEntry &&
      hadSyncHandle &&
      typeof navigator !== "undefined" &&
      navigator.storage &&
      typeof navigator.storage.getDirectory === "function"
    ) {
      try {
        const root = await navigator.storage.getDirectory();
        if (typeof root.removeEntry === "function") {
          await root.removeEntry(session.outputFilename);
        }
      } catch (_) {}
    }
  }

  function safeCommitEncodedChunk(session, chunk) {
    if (session.cancelled) return;
    try {
      const buf = new Uint8Array(chunk.byteLength);
      chunk.copyTo(buf);
      commitSegmentBytes(session, wrapFmp4MediaChunk(session.sequenceNumber + 1, buf));
    } catch (err) {
      session.cancelled = true;
      workerScope.postMessage({ type: "error", message: err instanceof Error ? err.message : String(err) });
      enqueueCancel();
    }
  }

  async function startSession(msg) {
    await pendingTeardown;
    if (activeSession || sessionStarting) {
      throw new Error("An export session is already active; cancel or finalize it first");
    }
    const { outputFilename, width, height, bitrate = 6_000_000, framerate = 30,
      videoCodec = "avc1.640028", audioCodec = "mp4a.40.2", audioSampleRate = 48_000, audioChannels = 2 } = msg;
    if (!isValidOpfsFilename(outputFilename)) {
      throw new Error("Invalid OPFS output filename");
    }
    if (!isValidDimensions(width, height)) {
      throw new Error("Invalid export video dimensions");
    }
    sessionStarting = true;
    cancelRequestedWhileStarting = false;
    const probe = probeWorkerCapabilities();
    const session = {
      outputFilename, width, height, mode: probe.mode,
      cancelled: false, teardownStarted: false, finalizing: false, sequenceNumber: 0, bytesWritten: 0,
      syncHandle: null, canvas: null, videoEncoder: null, audioEncoder: null,
      fallbackChunks: [],
    };
    if (probe.mode !== "singleThreadWasmSimdFallback" && probe.hasOpfsSyncAccessHandle) {
      try {
        session.syncHandle = await openOpfsSyncHandle(outputFilename);
        if (cancelRequestedWhileStarting || session.cancelled) {
          throw new Error("Export session cancelled during startup");
        }
        session.canvas = new OffscreenCanvas(width, height);
        session.videoEncoder = new VideoEncoder({
          output: (chunk) => safeCommitEncodedChunk(session, chunk),
          error: (err) => {
            session.cancelled = true;
            workerScope.postMessage({ type: "error", message: String(err) });
            enqueueCancel();
          },
        });
        session.videoEncoder.configure({ codec: videoCodec, width, height, bitrate, framerate });
        if (probe.hasAudioEncoder) {
          session.audioEncoder = new AudioEncoder({
            output: (chunk) => safeCommitEncodedChunk(session, chunk),
            error: (err) => {
              session.cancelled = true;
              workerScope.postMessage({ type: "error", message: String(err) });
              enqueueCancel();
            },
          });
          session.audioEncoder.configure({
            codec: audioCodec, sampleRate: audioSampleRate, numberOfChannels: audioChannels, bitrate: 128_000,
          });
        }
      } catch (err) {
        const wasCancelled = cancelRequestedWhileStarting;
        cancelRequestedWhileStarting = false;
        try {
          pendingTeardown = teardownSessionResources(session, true);
          await pendingTeardown;
        } finally {
          sessionStarting = false;
        }
        if (wasCancelled) {
          workerScope.postMessage({ type: "cancelled", segmentsWritten: 0 });
          return;
        }
        throw err;
      }
    }
    sessionStarting = false;
    if (cancelRequestedWhileStarting) {
      cancelRequestedWhileStarting = false;
      pendingTeardown = teardownSessionResources(session, true);
      await pendingTeardown;
      workerScope.postMessage({ type: "cancelled", segmentsWritten: 0 });
      return;
    }
    activeSession = session;
    workerScope.postMessage({ type: "started", mode: session.mode, probe });
  }

  async function finalizeSession() {
    if (!activeSession) throw new Error("No active export session");
    const session = activeSession;
    if (session.finalizing || session.cancelled) return;
    session.finalizing = true;
    let flushSucceeded = false;
    try {
      if (session.videoEncoder) { await session.videoEncoder.flush(); }
      if (session.audioEncoder) { await session.audioEncoder.flush(); }
      if (session.syncHandle && !session.cancelled) { session.syncHandle.flush(); }
      if (!session.cancelled) { flushSucceeded = true; }
    } finally {
      pendingTeardown = teardownSessionResources(session, !flushSucceeded);
      await pendingTeardown;
      if (activeSession === session) activeSession = null;
    }
    if (session.cancelled) return;
    const summary = {
      type: "completed", mode: session.mode, outputFilename: session.outputFilename,
      segmentsWritten: session.sequenceNumber, totalBytesWritten: session.bytesWritten,
    };
    if (session.fallbackChunks.length > 0) {
      const merged = new Uint8Array(session.bytesWritten);
      let off = 0;
      for (const c of session.fallbackChunks) {
        merged.set(c, off);
        off += c.byteLength;
      }
      summary.fallbackBuffer = merged.buffer;
      workerScope.postMessage(summary, [merged.buffer]);
      return;
    }
    workerScope.postMessage(summary);
  }

  async function cancelSession() {
    if (sessionStarting && !activeSession) {
      cancelRequestedWhileStarting = true;
      return;
    }
    if (!activeSession) return;
    const session = activeSession;
    if (session.teardownStarted) return;
    session.cancelled = true;
    session.teardownStarted = true;
    if (activeSession === session) activeSession = null;
    pendingTeardown = teardownSessionResources(session, true);
    await pendingTeardown;
    const written = session.sequenceNumber;
    workerScope.postMessage({ type: "cancelled", segmentsWritten: written });
  }

  let commandQueue = Promise.resolve();

  async function handleMessage(msg) {
    if (msg.type === "probe") {
      workerScope.postMessage({ type: "probeResult", probe: probeWorkerCapabilities() });
    } else if (msg.type === "start") {
      await startSession(msg);
    } else if (msg.type === "frame") {
      try {
        if (activeSession && !activeSession.cancelled && !activeSession.finalizing) {
          if (activeSession.videoEncoder && msg.videoFrame) {
            activeSession.videoEncoder.encode(msg.videoFrame, { keyFrame: Boolean(msg.keyFrame) });
          } else if (msg.fallbackBytes instanceof Uint8Array && msg.fallbackBytes.byteLength > 0) {
            commitSegmentBytes(activeSession, wrapFmp4MediaChunk(activeSession.sequenceNumber + 1, msg.fallbackBytes));
          }
        }
      } finally {
        if (msg.videoFrame && typeof msg.videoFrame.close === "function") {
          try { msg.videoFrame.close(); } catch (_) {}
        }
      }
    } else if (msg.type === "finalize") {
      await finalizeSession();
    } else if (msg.type === "cancel") {
      await cancelSession();
    }
  }

  workerScope.onmessage = (event) => {
    const msg = event.data || {};
    if (msg.type === "cancel") {
      if (sessionStarting && !activeSession) {
        cancelRequestedWhileStarting = true;
      } else if (activeSession) {
        activeSession.cancelled = true;
      }
    }
    commandQueue = commandQueue
      .then(() => handleMessage(msg))
      .catch((err) => {
        workerScope.postMessage({ type: "error", message: err instanceof Error ? err.message : String(err) });
      });
  };
})(typeof self !== "undefined" ? self : globalThis);
