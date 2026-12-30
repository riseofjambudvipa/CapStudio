// SPDX-License-Identifier: Apache-2.0

use capstudio_text::dotlottie_rig::{
    LottieLayerNode, parse_dotlottie_v2_zip, validate_precomp_hierarchy,
};
use capstudio_text::vello_captions::{
    CaptionPillStyle, CaptionWordSpan, SparseStripRasterizer, VelloParityTarget,
};

fn build_stored_zip(name: &str, payload: &[u8], flags: u16, uncomp_override: Option<u32>) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&0x0403_4b50_u32.to_le_bytes());
    out.extend_from_slice(&20_u16.to_le_bytes());
    out.extend_from_slice(&flags.to_le_bytes());
    out.extend_from_slice(&0_u16.to_le_bytes());
    out.extend_from_slice(&0_u16.to_le_bytes());
    out.extend_from_slice(&0_u16.to_le_bytes());
    out.extend_from_slice(&0_u32.to_le_bytes());
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(&uncomp_override.unwrap_or(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(&(name.len() as u16).to_le_bytes());
    out.extend_from_slice(&0_u16.to_le_bytes());
    out.extend_from_slice(name.as_bytes());
    out.extend_from_slice(payload);
    out
}

#[test]
fn precomp_hierarchy_accepts_shallow_dag_and_rejects_deep_chain_without_stack_overflow() {
    let ok_layers = vec![
        LottieLayerNode { id: "a".into(), parent_id: Some("b".into()), precomp_ref: None },
        LottieLayerNode { id: "b".into(), parent_id: None, precomp_ref: None },
    ];
    assert_eq!(validate_precomp_hierarchy(&ok_layers).expect("valid DAG"), 1);

    let deep: Vec<LottieLayerNode> = (0..5_000)
        .map(|i| LottieLayerNode {
            id: format!("n{i}"),
            parent_id: if i + 1 < 5_000 { Some(format!("n{}", i + 1)) } else { None },
            precomp_ref: None,
        })
        .collect();
    assert!(validate_precomp_hierarchy(&deep).is_err());
}

#[test]
fn dotlottie_zip_rejects_data_descriptor_and_size_mismatch() {
    let good = build_stored_zip("manifest.json", b"{}", 0, None);
    assert!(parse_dotlottie_v2_zip(&good).is_ok());

    let bad_flag = build_stored_zip("manifest.json", b"{}", 0x0008, None);
    assert!(parse_dotlottie_v2_zip(&bad_flag).is_err());

    let bad_size = build_stored_zip("manifest.json", b"{}", 0, Some(999));
    assert!(parse_dotlottie_v2_zip(&bad_size).is_err());
}

#[test]
fn vello_caption_rejects_excessive_words_and_text_cap() {
    let rast = SparseStripRasterizer::new(1920, 1080).expect("rasterizer");
    let pill = CaptionPillStyle::default();
    let too_many: Vec<CaptionWordSpan> = (0..260)
        .map(|i| CaptionWordSpan {
            text: format!("w{i}"),
            x: 10.0,
            y: 10.0,
            width: 40.0,
            height: 24.0,
            is_active: false,
        })
        .collect();
    assert!(rast.rasterize_caption(&too_many, &pill, &[], None, VelloParityTarget::CpuU8).is_err());

    let oversized = vec![CaptionWordSpan {
        text: "x".repeat(4_200),
        x: 10.0,
        y: 10.0,
        width: 200.0,
        height: 30.0,
        is_active: true,
    }];
    assert!(rast.rasterize_caption(&oversized, &pill, &[], None, VelloParityTarget::CpuU8).is_err());
}
