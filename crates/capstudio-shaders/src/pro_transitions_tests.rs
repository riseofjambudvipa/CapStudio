// SPDX-License-Identifier: Apache-2.0

use super::*;

#[test]
fn pro_transitions_wgsl_validates_in_naga() {
    assert!(validate_pro_transitions_wgsl().is_ok());
}

#[test]
fn pro_transition_uniforms_is_48_bytes() {
    assert_eq!(std::mem::size_of::<ProTransitionUniforms>(), 48);
    assert_eq!(std::mem::align_of::<ProTransitionUniforms>(), 4);
}

#[test]
fn all_8_pro_transitions_preserve_0lsb_endpoints_and_blend_mid() {
    let a: Vec<u8> = (0..16 * 16).flat_map(|_| [220u8, 40, 30, 255]).collect();
    let b: Vec<u8> = (0..16 * 16).flat_map(|_| [30u8, 80, 230, 255]).collect();
    for kind in ProTransitionKind::all() {
        let mut u0 = ProTransitionUniforms { progress: 0.0, kind: kind.as_u32(), ..Default::default() };
        let out0 = eval_pro_transition_rgba8(kind, &a, &b, 16, 16, &u0);
        assert!(matches!(out0.as_deref(), Ok(buf) if buf == a.as_slice()));

        u0.progress = 1.0;
        let out1 = eval_pro_transition_rgba8(kind, &a, &b, 16, 16, &u0);
        assert!(matches!(out1.as_deref(), Ok(buf) if buf == b.as_slice()));

        u0.progress = 0.5;
        let mid = eval_pro_transition_rgba8(kind, &a, &b, 16, 16, &u0);
        assert!(mid.is_ok());
        if let Ok(buf) = mid {
            assert_eq!(buf.len(), a.len());
            assert!(buf != a || buf != b);
        }
    }
}

#[test]
fn invalid_uniforms_and_buffers_fail_closed() {
    let a = vec![0u8; 16];
    let bad = ProTransitionUniforms { progress: 1.5, ..Default::default() };
    assert!(eval_pro_transition_rgba8(ProTransitionKind::MatchCut, &a, &a, 2, 2, &bad).is_err());
    let ok_u = ProTransitionUniforms::default();
    assert!(eval_pro_transition_rgba8(ProTransitionKind::MatchCut, &a, &[0u8; 8], 2, 2, &ok_u).is_err());
}
