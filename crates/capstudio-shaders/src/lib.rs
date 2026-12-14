// SPDX-License-Identifier: Apache-2.0

//! CapStudio WGSL shader registry, single-pass chroma key + despill + light-wrap,
//! Oklab MKL color match, and 2.5D virtual relighting uniforms & validators.

#![deny(clippy::all)]
#![deny(missing_docs)]

pub mod error;
pub mod registry;
pub mod uniforms;

pub use error::{ShaderError, ShaderResult};
pub use registry::{ShaderDescriptor, ShaderId, ShaderRegistry, validate_wgsl_source};
pub use uniforms::{
    ChromaKeyUniforms, OklabColorMatchUniforms, VirtualRelightingUniforms,
    compute_oklab_mkl_uniforms, linear_srgb_to_oklab, oklab_to_linear_srgb,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_wgsl_shaders_parse_and_validate_cleanly_in_naga() {
        let registry = ShaderRegistry::build_and_validate().expect("validate built-in shaders");
        assert_eq!(registry.all().len(), 3);

        for id in [
            ShaderId::ChromaKeyDespill,
            ShaderId::OklabColorMatch,
            ShaderId::VirtualRelighting25d,
        ] {
            let desc = registry.get(id).expect("shader present");
            assert_eq!(desc.entry_point, "main");
            assert_eq!(desc.workgroup_size, [8, 8, 1]);
            assert!(!desc.wgsl_source.is_empty());
        }

        let by_name = registry
            .get_by_name("oklab_color_match")
            .expect("lookup by name");
        assert_eq!(by_name.id, ShaderId::OklabColorMatch);
    }

    #[test]
    fn oklab_round_trip_and_mkl_color_match_math_are_accurate() {
        let samples = [
            [0.85_f32, 0.25, 0.15],
            [0.12, 0.68, 0.34],
            [0.20, 0.35, 0.90],
        ];
        for rgb in samples {
            let lab = linear_srgb_to_oklab(rgb);
            let roundtrip = oklab_to_linear_srgb(lab);
            for c in 0..3 {
                assert!((rgb[c] - roundtrip[c]).abs() < 1e-4);
            }
        }

        let src = [[0.2, 0.2, 0.2], [0.4, 0.4, 0.4]];
        let dst = [[0.3, 0.3, 0.3], [0.7, 0.7, 0.7]];
        let mkl = compute_oklab_mkl_uniforms(&src, &dst, 1.0).expect("compute mkl");
        assert!(mkl.dst_mean[0] > mkl.src_mean[0]);
        assert!(mkl.mkl_row0[0] > 1.0);
    }

    #[test]
    fn uniform_defaults_validate_and_invalid_inputs_are_rejected() {
        ChromaKeyUniforms::default()
            .validate()
            .expect("default chroma key");
        OklabColorMatchUniforms::default()
            .validate()
            .expect("default oklab");
        VirtualRelightingUniforms::default()
            .validate()
            .expect("default relighting");

        let bad_chroma = ChromaKeyUniforms {
            similarity: 1.5,
            ..ChromaKeyUniforms::default()
        };
        assert!(matches!(
            bad_chroma.validate(),
            Err(ShaderError::InvalidUniform {
                field: "similarity",
                ..
            })
        ));

        let bad_relight = VirtualRelightingUniforms {
            light_dir: [0.0, 0.0, 0.0, 0.0],
            ..VirtualRelightingUniforms::default()
        };
        assert!(matches!(
            bad_relight.validate(),
            Err(ShaderError::InvalidUniform {
                field: "light_dir",
                ..
            })
        ));

        assert!(matches!(
            validate_wgsl_source("broken", "@compute fn main( { broken }"),
            Err(ShaderError::WgslParse { .. })
        ));
    }
}
