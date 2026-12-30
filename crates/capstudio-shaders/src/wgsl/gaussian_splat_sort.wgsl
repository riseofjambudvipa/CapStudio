// SPDX-License-Identifier: Apache-2.0
// WebGPU Compute Bitonic Depth-Sorting for 3D/4D Gaussian Splatting (gsplat Apache-2.0)

struct SortUniforms {
    count_padded: u32,
    stage_k: u32,
    step_j: u32,
    splat_count: u32,
};

struct SplatSortKey {
    depth_key: u32,
    splat_index: u32,
};

@group(0) @binding(0) var<uniform> u: SortUniforms;
@group(0) @binding(1) var<storage, read_write> keys: array<SplatSortKey>;

@compute @workgroup_size(64, 1, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    if (i >= u.count_padded) {
        return;
    }

    let partner = i ^ u.step_j;
    if (partner <= i || partner >= u.count_padded) {
        return;
    }

    let a = keys[i];
    let b = keys[partner];
    let ascending = (i & u.stage_k) == 0u;

    let a_greater = (a.depth_key > b.depth_key) || (a.depth_key == b.depth_key && a.splat_index > b.splat_index);
    let b_greater = (b.depth_key > a.depth_key) || (b.depth_key == a.depth_key && b.splat_index > a.splat_index);

    if ((ascending && a_greater) || (!ascending && b_greater)) {
        keys[i] = b;
        keys[partner] = a;
    }
}
