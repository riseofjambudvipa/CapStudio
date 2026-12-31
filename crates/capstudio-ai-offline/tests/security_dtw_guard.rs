// SPDX-License-Identifier: Apache-2.0

use capstudio_ai_offline::dtw_align::dtw_align_tokens;

#[test]
fn dtw_align_rejects_oversized_dp_grid_before_cost_allocation_and_accepts_valid() {
    // 2001 * 2001 = 4,004,001 > MAX_DTW_DP_CELLS (4,000,000)
    let words: Vec<String> = (0..2_000).map(|i| format!("w{i}")).collect();
    let attention = vec![0.5_f32; 2_000 * 2_000];
    assert!(dtw_align_tokens(&attention, 2_000, 2_000, 20.0, &words).is_err());

    let small_words = vec!["hello".to_string(), "world".to_string()];
    let small_attn = vec![1.0_f32, 0.1, 0.1, 1.0];
    let aligned = dtw_align_tokens(&small_attn, 2, 2, 20.0, &small_words)
        .expect("small valid DTW alignment must pass");
    assert_eq!(aligned.len(), 2);
}
