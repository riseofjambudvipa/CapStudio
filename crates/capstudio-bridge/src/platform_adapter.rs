// SPDX-License-Identifier: Apache-2.0

//! 6-platform OS adapter traits, hardware capabilities, and store compliance guards.

use serde::{Deserialize, Serialize};

use crate::error::{BridgeError, BridgeResult};

/// Supported CapStudio deployment platforms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TargetPlatform {
    Windows,
    MacOs,
    Linux,
    Android,
    Ios,
    Web,
}

impl TargetPlatform {
    /// Returns a stable lowercase identifier for diagnostics and telemetry-free logs.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Windows => "windows",
            Self::MacOs => "macos",
            Self::Linux => "linux",
            Self::Android => "android",
            Self::Ios => "ios",
            Self::Web => "web",
        }
    }
}

/// Preferred GPU graphics API per platform.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GraphicsBackend {
    Vulkan,
    Metal,
    Dx12,
    WebGpu,
}

/// Memory budget tier used to cap Flutter `ImageCache` and Rust GPU/ONNX pools.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MemoryTier {
    /// Entry-level mobile/laptop devices (<= 4 GiB RAM): strict 50 MiB ImageCache cap.
    Budget,
    /// Mid-range devices (4–12 GiB RAM).
    Standard,
    /// Workstation devices (> 12 GiB RAM).
    Workstation,
}

/// Platform capability snapshot reported across the FFI bridge during handshake.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformCapabilities {
    pub platform: TargetPlatform,
    pub preferred_backend: GraphicsBackend,
    pub total_ram_mib: u64,
    pub memory_tier: MemoryTier,
    pub flutter_image_cache_cap_mib: u32,
    pub supports_zero_copy_surface: bool,
    pub android_page_size_bytes: Option<u32>,
    pub web_cross_origin_isolated: Option<bool>,
    pub apple_privacy_manifest_verified: Option<bool>,
}

impl PlatformCapabilities {
    /// Classifies RAM capacity into a deterministic memory tier.
    #[must_use]
    pub const fn tier_for_ram_mib(total_ram_mib: u64) -> MemoryTier {
        if total_ram_mib <= 4096 {
            MemoryTier::Budget
        } else if total_ram_mib <= 12288 {
            MemoryTier::Standard
        } else {
            MemoryTier::Workstation
        }
    }

    /// Validates mandatory platform store & runtime invariants (Android 16 KB pages,
    /// Web COOP/COEP cross-origin isolation for OPFS/SharedArrayBuffer, Apple PrivacyInfo).
    pub fn validate_compliance(&self) -> BridgeResult<()> {
        match self.platform {
            TargetPlatform::Android => {
                let page_size = self.android_page_size_bytes.unwrap_or(0);
                if page_size < 16_384 || !page_size.is_power_of_two() {
                    return Err(BridgeError::PlatformComplianceFailed {
                        platform: self.platform.as_str(),
                        reason: format!(
                            "Android 16 KB page alignment required (got {page_size} bytes)"
                        ),
                    });
                }
            }
            TargetPlatform::Web => {
                if self.web_cross_origin_isolated != Some(true) {
                    return Err(BridgeError::PlatformComplianceFailed {
                        platform: self.platform.as_str(),
                        reason: "COOP/COEP cross-origin isolation required for OPFS & WebGPU"
                            .to_owned(),
                    });
                }
            }
            TargetPlatform::Ios | TargetPlatform::MacOs => {
                if self.apple_privacy_manifest_verified != Some(true) {
                    return Err(BridgeError::PlatformComplianceFailed {
                        platform: self.platform.as_str(),
                        reason: "Apple PrivacyInfo.xcprivacy zero-tracking verification required"
                            .to_owned(),
                    });
                }
            }
            TargetPlatform::Windows | TargetPlatform::Linux => {}
        }

        if self.memory_tier == MemoryTier::Budget && self.flutter_image_cache_cap_mib > 50 {
            return Err(BridgeError::PlatformComplianceFailed {
                platform: self.platform.as_str(),
                reason: format!(
                    "Budget RAM tier must cap Flutter ImageCache at <= 50 MiB (got {} MiB)",
                    self.flutter_image_cache_cap_mib
                ),
            });
        }

        Ok(())
    }
}

/// Trait implemented by OS-specific adapters to expose hardware and runtime capabilities
/// without leaking hardcoded OS file paths into core crates.
pub trait OsPlatformAdapter: Send + Sync {
    /// Returns the immutable capability snapshot for the host platform.
    fn capabilities(&self) -> PlatformCapabilities;

    /// Validates that the host environment satisfies CapStudio runtime compliance gates.
    fn verify_runtime_gates(&self) -> BridgeResult<()> {
        self.capabilities().validate_compliance()
    }
}

/// Deterministic in-memory adapter used in headless CLI, tests, and cross-platform CI.
#[derive(Debug, Clone)]
pub struct StaticPlatformAdapter {
    capabilities: PlatformCapabilities,
}

impl StaticPlatformAdapter {
    /// Creates a static adapter with explicit capabilities.
    #[must_use]
    pub const fn new(capabilities: PlatformCapabilities) -> Self {
        Self { capabilities }
    }

    /// Creates a compliant default capability profile for the given target platform and RAM size.
    #[must_use]
    pub const fn compliant_default(platform: TargetPlatform, total_ram_mib: u64) -> Self {
        let memory_tier = PlatformCapabilities::tier_for_ram_mib(total_ram_mib);
        let flutter_image_cache_cap_mib = match memory_tier {
            MemoryTier::Budget => 50,
            MemoryTier::Standard => 100,
            MemoryTier::Workstation => 200,
        };
        let preferred_backend = match platform {
            TargetPlatform::Windows => GraphicsBackend::Dx12,
            TargetPlatform::MacOs | TargetPlatform::Ios => GraphicsBackend::Metal,
            TargetPlatform::Linux | TargetPlatform::Android => GraphicsBackend::Vulkan,
            TargetPlatform::Web => GraphicsBackend::WebGpu,
        };
        let android_page_size_bytes = match platform {
            TargetPlatform::Android => Some(16_384),
            _ => None,
        };
        let web_cross_origin_isolated = match platform {
            TargetPlatform::Web => Some(true),
            _ => None,
        };
        let apple_privacy_manifest_verified = match platform {
            TargetPlatform::Ios | TargetPlatform::MacOs => Some(true),
            _ => None,
        };
        let supports_zero_copy_surface = !matches!(platform, TargetPlatform::Web);

        Self {
            capabilities: PlatformCapabilities {
                platform,
                preferred_backend,
                total_ram_mib,
                memory_tier,
                flutter_image_cache_cap_mib,
                supports_zero_copy_surface,
                android_page_size_bytes,
                web_cross_origin_isolated,
                apple_privacy_manifest_verified,
            },
        }
    }
}

impl OsPlatformAdapter for StaticPlatformAdapter {
    fn capabilities(&self) -> PlatformCapabilities {
        self.capabilities.clone()
    }
}
