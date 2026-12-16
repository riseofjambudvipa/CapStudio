// SPDX-License-Identifier: Apache-2.0

package com.capstudio.app

import android.view.Surface
import io.flutter.plugin.common.BinaryMessenger
import io.flutter.plugin.common.MethodCall
import io.flutter.plugin.common.MethodChannel
import io.flutter.view.TextureRegistry
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicLong

/**
 * Bridges Flutter's Android [TextureRegistry.SurfaceProducer] lifecycle callbacks
 * (`onSurfaceAvailable` / `onSurfaceCleanup`) to Dart and Rust with strict generation fencing.
 */
class CapStudioSurfaceProducerBridge(
    private val textureRegistry: TextureRegistry,
    messenger: BinaryMessenger,
) : MethodChannel.MethodCallHandler {

    companion object {
        const val CHANNEL_NAME = "com.capstudio.app/zero_copy_surface"
        private const val MAX_WIDTH = 7680
        private const val MAX_HEIGHT = 4320
    }

    private val channel = MethodChannel(messenger, CHANNEL_NAME)
    private var producer: TextureRegistry.SurfaceProducer? = null
    private val generation = AtomicLong(0L)
    private val active = AtomicBoolean(false)
    @Volatile private var currentWidth: Int = 0
    @Volatile private var currentHeight: Int = 0

    init {
        channel.setMethodCallHandler(this)
    }

    override fun onMethodCall(call: MethodCall, result: MethodChannel.Result) {
        when (call.method) {
            "registerSurface" -> {
                val width = call.argument<Int>("width") ?: 0
                val height = call.argument<Int>("height") ?: 0
                if (!isValidDimensions(width, height)) {
                    result.error("INVALID_DIMENSIONS", "Dimensions out of bounds: ${width}x${height}", null)
                    return
                }
                result.success(registerSurface(width, height))
            }
            "resizeSurface" -> {
                val width = call.argument<Int>("width") ?: 0
                val height = call.argument<Int>("height") ?: 0
                if (!isValidDimensions(width, height)) {
                    result.error("INVALID_DIMENSIONS", "Dimensions out of bounds: ${width}x${height}", null)
                    return
                }
                val p = producer
                if (p == null || !active.get()) {
                    result.error("SURFACE_INACTIVE", "SurfaceProducer is paused or released", null)
                    return
                }
                p.setSize(width, height)
                currentWidth = width
                currentHeight = height
                result.success(snapshotMap())
            }
            "getState" -> result.success(snapshotMap())
            "releaseSurface" -> {
                release()
                result.success(true)
            }
            else -> result.notImplemented()
        }
    }

    fun registerSurface(width: Int, height: Int): Map<String, Any> {
        release()
        val created = textureRegistry.createSurfaceProducer()
        created.setSize(width, height)
        currentWidth = width
        currentHeight = height
        val nextGen = generation.incrementAndGet()
        active.set(true)
        created.setCallback(object : TextureRegistry.SurfaceProducer.Callback {
            override fun onSurfaceAvailable() {
                val bumped = generation.incrementAndGet()
                active.set(true)
                channel.invokeMethod(
                    "onAndroidSurfaceAvailable",
                    mapOf(
                        "textureId" to created.id(),
                        "width" to currentWidth,
                        "height" to currentHeight,
                        "generation" to bumped,
                    ),
                )
            }

            override fun onSurfaceCleanup() {
                active.set(false)
                channel.invokeMethod(
                    "onAndroidSurfaceCleanup",
                    mapOf(
                        "textureId" to created.id(),
                        "generation" to generation.get(),
                    ),
                )
            }
        })
        producer = created
        return mapOf(
            "textureId" to created.id(),
            "width" to width,
            "height" to height,
            "generation" to nextGen,
            "active" to true,
            "backendTier" to "surfaceProducer",
        )
    }

    /** Returns the active native [Surface] only while generation-fenced and active. */
    fun activeSurfaceOrNull(expectedGeneration: Long): Surface? {
        val p = producer ?: return null
        if (!active.get() || generation.get() != expectedGeneration) {
            return null
        }
        return p.surface
    }

    fun release() {
        active.set(false)
        producer?.setCallback(null)
        producer?.release()
        producer = null
    }

    private fun isValidDimensions(width: Int, height: Int): Boolean =
        width in 1..MAX_WIDTH && height in 1..MAX_HEIGHT

    private fun snapshotMap(): Map<String, Any> = mapOf(
        "textureId" to (producer?.id() ?: -1L),
        "width" to currentWidth,
        "height" to currentHeight,
        "generation" to generation.get(),
        "active" to active.get(),
        "backendTier" to "surfaceProducer",
    )
}
