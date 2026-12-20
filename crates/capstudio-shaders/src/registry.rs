// SPDX-License-Identifier: Apache-2.0

//! Embedded WGSL shader registry with strict `naga` parse & WebGPU validation.

use std::collections::BTreeMap;

use naga::valid::{Capabilities, ValidationFlags, Validator};
use serde::{Deserialize, Serialize};

use crate::error::{ShaderError, ShaderResult};

const CHROMA_KEY_DESPILL_WGSL: &str = include_str!("wgsl/chroma_key_despill.wgsl");
const OKLAB_COLOR_MATCH_WGSL: &str = include_str!("wgsl/oklab_color_match.wgsl");
const VIRTUAL_RELIGHTING_25D_WGSL: &str = include_str!("wgsl/virtual_relighting_25d.wgsl");
const FILM_EMULATION_WGSL: &str = include_str!("wgsl/film_emulation.wgsl");

/// Canonical identifiers for built-in CapStudio WGSL compute passes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShaderId {
    /// Single-pass chroma key + despill + background light-wrap.
    ChromaKeyDespill,
    /// Oklab Monge-Kantorovich Linear (MKL) color match.
    OklabColorMatch,
    /// 2.5D depth-gradient virtual relighting pass.
    VirtualRelighting25d,
    /// Film halation, procedural PCG grain, vignette, and radial chromatic aberration.
    FilmEmulation,
}

impl ShaderId {
    /// Returns the stable string key for this shader pass.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ChromaKeyDespill => "chroma_key_despill",
            Self::OklabColorMatch => "oklab_color_match",
            Self::VirtualRelighting25d => "virtual_relighting_25d",
            Self::FilmEmulation => "film_emulation",
        }
    }
}

/// Metadata and WGSL source for a registered GPU compute shader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShaderDescriptor {
    /// Canonical shader identifier.
    pub id: ShaderId,
    /// Compute entry-point function name.
    pub entry_point: &'static str,
    /// Compute workgroup size `[x, y, z]`.
    pub workgroup_size: [u32; 3],
    /// Embedded WGSL source code.
    pub wgsl_source: &'static str,
}

/// In-memory registry of validated CapStudio WGSL compute shaders.
#[derive(Debug, Clone)]
pub struct ShaderRegistry {
    descriptors: BTreeMap<ShaderId, ShaderDescriptor>,
}

impl ShaderRegistry {
    /// Builds the built-in shader registry and validates every WGSL module with `naga`.
    pub fn build_and_validate() -> ShaderResult<Self> {
        let built_ins = [
            ShaderDescriptor {
                id: ShaderId::ChromaKeyDespill,
                entry_point: "main",
                workgroup_size: [8, 8, 1],
                wgsl_source: CHROMA_KEY_DESPILL_WGSL,
            },
            ShaderDescriptor {
                id: ShaderId::OklabColorMatch,
                entry_point: "main",
                workgroup_size: [8, 8, 1],
                wgsl_source: OKLAB_COLOR_MATCH_WGSL,
            },
            ShaderDescriptor {
                id: ShaderId::VirtualRelighting25d,
                entry_point: "main",
                workgroup_size: [8, 8, 1],
                wgsl_source: VIRTUAL_RELIGHTING_25D_WGSL,
            },
            ShaderDescriptor {
                id: ShaderId::FilmEmulation,
                entry_point: "main",
                workgroup_size: [8, 8, 1],
                wgsl_source: FILM_EMULATION_WGSL,
            },
        ];

        let mut descriptors = BTreeMap::new();
        for desc in built_ins {
            validate_wgsl_source(desc.id.as_str(), desc.wgsl_source)?;
            descriptors.insert(desc.id, desc);
        }

        Ok(Self { descriptors })
    }

    /// Retrieves a validated [`ShaderDescriptor`] by [`ShaderId`].
    #[must_use]
    pub fn get(&self, id: ShaderId) -> Option<&ShaderDescriptor> {
        self.descriptors.get(&id)
    }

    /// Resolves a shader descriptor by its stable string identifier.
    pub fn get_by_name(&self, name: &str) -> ShaderResult<&ShaderDescriptor> {
        let id = match name {
            "chroma_key_despill" => ShaderId::ChromaKeyDespill,
            "oklab_color_match" => ShaderId::OklabColorMatch,
            "virtual_relighting_25d" => ShaderId::VirtualRelighting25d,
            "film_emulation" => ShaderId::FilmEmulation,
            _ => return Err(ShaderError::UnknownShader(name.to_string())),
        };
        self.descriptors
            .get(&id)
            .ok_or_else(|| ShaderError::UnknownShader(name.to_string()))
    }

    /// Returns all registered shader descriptors in deterministic order.
    #[must_use]
    pub fn all(&self) -> Vec<&ShaderDescriptor> {
        self.descriptors.values().collect()
    }
}

/// Parses and validates an arbitrary WGSL module string against WebGPU baseline rules.
pub fn validate_wgsl_source(label: &str, wgsl_source: &str) -> ShaderResult<()> {
    let module = naga::front::wgsl::parse_str(wgsl_source).map_err(|err| ShaderError::WgslParse {
        shader: label.to_string(),
        message: err.emit_to_string(wgsl_source),
    })?;

    let mut validator = Validator::new(ValidationFlags::all(), Capabilities::empty());
    validator
        .validate(&module)
        .map_err(|err| ShaderError::WgslValidation {
            shader: label.to_string(),
            message: err.emit_to_string(wgsl_source),
        })?;

    Ok(())
}
