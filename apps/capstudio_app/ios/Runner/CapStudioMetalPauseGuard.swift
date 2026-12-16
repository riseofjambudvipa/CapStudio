// SPDX-License-Identifier: Apache-2.0

import Flutter
import Foundation
import UIKit

/// Guards iOS Metal GPU command buffer submission across `UIApplicationWillResignActive`,
/// `UIApplicationDidEnterBackground`, and `UIApplicationDidBecomeActive` to prevent
/// iOS background Metal execution kills and enforce generation fencing on resume.
final class CapStudioMetalPauseGuard {
    static let channelName = "com.capstudio.app/zero_copy_surface"

    private let lock = NSLock()
    private var backgroundPaused: Bool = false
    private var generation: UInt64 = 1
    private var blockedSubmits: UInt64 = 0
    private var channel: FlutterMethodChannel?
    private var observers: [NSObjectProtocol] = []

    init(binaryMessenger: FlutterBinaryMessenger) {
        let methodChannel = FlutterMethodChannel(
            name: Self.channelName,
            binaryMessenger: binaryMessenger
        )
        self.channel = methodChannel
        methodChannel.setMethodCallHandler { [weak self] call, result in
            self?.handleMethodCall(call: call, result: result)
        }
        installLifecycleObservers()
    }

    deinit {
        for observer in observers {
            NotificationCenter.default.removeObserver(observer)
        }
        observers.removeAll()
    }

    /// Thread-safe gate called before encoding or committing any `MTLCommandBuffer`.
    func canSubmitMetalWork(expectedGeneration: UInt64) -> Bool {
        lock.lock()
        defer { lock.unlock() }
        if backgroundPaused || expectedGeneration != generation {
            blockedSubmits += 1
            return false
        }
        return true
    }

    func currentGeneration() -> UInt64 {
        lock.lock()
        defer { lock.unlock() }
        return generation
    }

    func isBackgroundPaused() -> Bool {
        lock.lock()
        defer { lock.unlock() }
        return backgroundPaused
    }

    private func installLifecycleObservers() {
        let center = NotificationCenter.default
        let resignObserver = center.addObserver(
            forName: UIApplication.willResignActiveNotification,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            self?.handleBackgroundPause()
        }
        let backgroundObserver = center.addObserver(
            forName: UIApplication.didEnterBackgroundNotification,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            self?.handleBackgroundPause()
        }
        let activeObserver = center.addObserver(
            forName: UIApplication.didBecomeActiveNotification,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            self?.handleForegroundResume()
        }
        observers = [resignObserver, backgroundObserver, activeObserver]
    }

    private func handleBackgroundPause() {
        let gen: UInt64
        lock.lock()
        if backgroundPaused {
            lock.unlock()
            return
        }
        backgroundPaused = true
        gen = generation
        lock.unlock()

        channel?.invokeMethod(
            "onIosWillResignActive",
            arguments: ["generation": gen, "backgroundPaused": true]
        )
    }

    private func handleForegroundResume() {
        let bumpedGen: UInt64
        lock.lock()
        if !backgroundPaused {
            lock.unlock()
            return
        }
        backgroundPaused = false
        generation += 1
        bumpedGen = generation
        lock.unlock()

        channel?.invokeMethod(
            "onIosDidBecomeActive",
            arguments: ["generation": bumpedGen, "backgroundPaused": false]
        )
    }

    private func handleMethodCall(call: FlutterMethodCall, result: @escaping FlutterResult) {
        switch call.method {
        case "getIosMetalGuardState":
            lock.lock()
            let payload: [String: Any] = [
                "backgroundPaused": backgroundPaused,
                "generation": generation,
                "blockedSubmits": blockedSubmits,
                "backendTier": "iosurface",
            ]
            lock.unlock()
            result(payload)
        default:
            result(FlutterMethodNotImplemented)
        }
    }
}
