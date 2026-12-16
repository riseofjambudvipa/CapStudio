// SPDX-License-Identifier: Apache-2.0

import CoreVideo
import FlutterMacOS
import Foundation
import IOSurface

/// Validation errors raised when binding a macOS `IOSurface` descriptor.
public enum CapStudioIOSurfaceError: Error, Equatable {
  case invalidSurfaceId
  case invalidDimensions(width: UInt32, height: UInt32)
  case unsupportedPixelFormat(OSType)
  case misalignedBytesPerRow(UInt32)
  case surfaceLookupFailed(IOSurfaceID)
  case pixelBufferCreationFailed(CVReturn)
}

/// Zero-copy macOS surface descriptor mirroring Rust `IoSurfaceDescriptor`.
public struct CapStudioIOSurfaceDescriptor: Equatable {
  public static let maxWidth: UInt32 = 7680
  public static let maxHeight: UInt32 = 4320
  public static let rowAlignment: UInt32 = 16

  public let ioSurfaceId: IOSurfaceID
  public let bytesPerRow: UInt32
  public let pixelFormat: OSType
  public let width: UInt32
  public let height: UInt32
  public let generation: UInt64

  public init(
    ioSurfaceId: IOSurfaceID,
    bytesPerRow: UInt32,
    pixelFormat: OSType,
    width: UInt32,
    height: UInt32,
    generation: UInt64
  ) {
    self.ioSurfaceId = ioSurfaceId
    self.bytesPerRow = bytesPerRow
    self.pixelFormat = pixelFormat
    self.width = width
    self.height = height
    self.generation = generation
  }

  public func validate() throws {
    guard ioSurfaceId != 0 else { throw CapStudioIOSurfaceError.invalidSurfaceId }
    guard width > 0, height > 0, width <= Self.maxWidth, height <= Self.maxHeight else {
      throw CapStudioIOSurfaceError.invalidDimensions(width: width, height: height)
    }
    guard pixelFormat == kCVPixelFormatType_32BGRA || pixelFormat == kCVPixelFormatType_32RGBA else {
      throw CapStudioIOSurfaceError.unsupportedPixelFormat(pixelFormat)
    }
    let minRow = width &* 4
    guard bytesPerRow >= minRow, bytesPerRow % Self.rowAlignment == 0 else {
      throw CapStudioIOSurfaceError.misalignedBytesPerRow(bytesPerRow)
    }
  }
}

/// Thread-safe `FlutterTexture` adapter presenting zero-copy `IOSurface`-backed `CVPixelBuffer`s.
public final class CapStudioIOSurfaceTexture: NSObject, FlutterTexture {
  private let lock = NSLock()
  private var currentBuffer: CVPixelBuffer?
  private var activeGeneration: UInt64 = 0

  public func copyPixelBuffer() -> Unmanaged<CVPixelBuffer>? {
    lock.lock()
    defer { lock.unlock() }
    guard let buffer = currentBuffer else { return nil }
    return Unmanaged.passRetained(buffer)
  }

  /// Imports an `IOSurfaceID` into a zero-copy `CVPixelBuffer` for Flutter's texture registry.
  public func update(descriptor: CapStudioIOSurfaceDescriptor) throws {
    try descriptor.validate()
    guard let surface = IOSurfaceLookup(descriptor.ioSurfaceId) else {
      throw CapStudioIOSurfaceError.surfaceLookupFailed(descriptor.ioSurfaceId)
    }
    let attrs: [CFString: Any] = [
      kCVPixelBufferMetalCompatibilityKey: true,
      kCVPixelBufferIOSurfacePropertiesKey: [:]
    ]
    var unmanagedBuffer: Unmanaged<CVPixelBuffer>?
    let status = CVPixelBufferCreateWithIOSurface(
      kCFAllocatorDefault,
      surface,
      attrs as CFDictionary,
      &unmanagedBuffer
    )
    guard status == kCVReturnSuccess, let retained = unmanagedBuffer?.takeRetainedValue() else {
      throw CapStudioIOSurfaceError.pixelBufferCreationFailed(status)
    }
    lock.lock()
    if descriptor.generation >= activeGeneration {
      activeGeneration = descriptor.generation
      currentBuffer = retained
    }
    lock.unlock()
  }

  /// Clears the bound `CVPixelBuffer` when the swap-ring generation is invalidated.
  public func invalidate(generation: UInt64) {
    lock.lock()
    if generation >= activeGeneration {
      activeGeneration = generation
      currentBuffer = nil
    }
    lock.unlock()
  }
}
