// SPDX-License-Identifier: Apache-2.0
// CapStudio 2.5D Depth-Aware Virtual Relighting Compute Shader

struct VirtualRelightingUniforms {
    light_dir: vec4<f32>,
    light_color: vec4<f32>,
    normal_strength: f32,
    ambient_intensity: f32,
    rim_intensity: f32,
    specular_power: f32,
};

@group(0) @binding(0) var<uniform> params: VirtualRelightingUniforms;
@group(0) @binding(1) var color_tex: texture_2d<f32>;
@group(0) @binding(2) var depth_tex: texture_2d<f32>;
@group(0) @binding(3) var out_tex: texture_storage_2d<rgba8unorm, write>;

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(out_tex);
    if (gid.x >= dims.x || gid.y >= dims.y) {
        return;
    }

    let max_coord = vec2<i32>(i32(dims.x) - 1, i32(dims.y) - 1);
    let coord = vec2<i32>(i32(gid.x), i32(gid.y));
    let px = textureLoad(color_tex, coord, 0);

    let left = textureLoad(depth_tex, clamp(coord + vec2<i32>(-1, 0), vec2<i32>(0), max_coord), 0).r;
    let right = textureLoad(depth_tex, clamp(coord + vec2<i32>(1, 0), vec2<i32>(0), max_coord), 0).r;
    let up = textureLoad(depth_tex, clamp(coord + vec2<i32>(0, -1), vec2<i32>(0), max_coord), 0).r;
    let down = textureLoad(depth_tex, clamp(coord + vec2<i32>(0, 1), vec2<i32>(0), max_coord), 0).r;

    let dx = (right - left) * params.normal_strength;
    let dy = (down - up) * params.normal_strength;
    let normal = normalize(vec3<f32>(-dx, -dy, 1.0));

    let light_vec = normalize(params.light_dir.xyz);
    let view_vec = vec3<f32>(0.0, 0.0, 1.0);
    let ndotl = max(dot(normal, light_vec), 0.0);

    let half_vec = normalize(light_vec + view_vec);
    let spec = pow(max(dot(normal, half_vec), 0.0), max(params.specular_power, 1.0)) * 0.25;
    let rim = pow(1.0 - max(dot(normal, view_vec), 0.0), 2.5) * params.rim_intensity;

    let lighting = vec3<f32>(params.ambient_intensity) + params.light_color.rgb * (ndotl + spec + rim);
    let relit_rgb = clamp(px.rgb * lighting, vec3<f32>(0.0), vec3<f32>(1.0));
    textureStore(out_tex, coord, vec4<f32>(relit_rgb, px.a));
}
