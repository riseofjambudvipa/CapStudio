// SPDX-License-Identifier: Apache-2.0

use capstudio_text::dotlottie_rig::{
    LottieLayerNode, hex_to_oklab, validate_precomp_hierarchy,
};

#[test]
fn dotlottie_rejects_multibyte_hex_and_hidden_precomp_cycles() {
    assert!(hex_to_oklab("#1A2B3C").is_ok());
    assert!(hex_to_oklab("#ééé").is_err());

    let valid = vec![
        LottieLayerNode { id: "a".into(), parent_id: Some("b".into()), precomp_ref: None },
        LottieLayerNode { id: "b".into(), parent_id: None, precomp_ref: None },
    ];
    assert_eq!(validate_precomp_hierarchy(&valid).expect("valid dag"), 1);

    let hidden_cycle = vec![
        LottieLayerNode { id: "root".into(), parent_id: None, precomp_ref: None },
        LottieLayerNode {
            id: "a".into(),
            parent_id: Some("root".into()),
            precomp_ref: Some("b".into()),
        },
        LottieLayerNode {
            id: "b".into(),
            parent_id: Some("root".into()),
            precomp_ref: Some("a".into()),
        },
    ];
    assert!(validate_precomp_hierarchy(&hidden_cycle).is_err());
}
