// SPDX-License-Identifier: Apache-2.0

//! Headless `wgpu` GPU compositor backend, `capstudio-shaders` registry integration,
//! and TV-range BT.709 `YUV420p` WGSL compute pipeline with graceful CPU fallback.

use capstudio_shaders::{ShaderRegistry, validate_wgsl_source};
use wgpu_types::MemoryHints;

use crate::budget::{GpuBudgetPolicy, RenderSurfaceTier};
use crate::compositor::{
    CompositedPassOutput, CompositorBackend, Yuv420Frame, rgba8_to_yuv420p_bt709_tv,
};
use crate::error::{RenderError, RenderResult};
use crate::graph::CompositeGraphPlan;
use crate::oracle::{Rgba8Frame, render_textured_cpu_reference_frame};

/// Embedded TV-range BT.709 `RGBA8 -> YUV420p` WGSL compute shader source.
pub const RGBA_TO_YUV420P_BT709_WGSL: &str = include_str!("wgsl/rgba_to_yuv420p_bt709.wgsl");

/// Metadata describing an embedded `capstudio-render` WGSL compute shader pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderShaderMetadata {
    /// Stable shader identifier.
    pub name: &'static str,
    /// Compute entry-point function name.
    pub entry_point: &'static str,
    /// Compute workgroup dimensions `[x, y, z]`.
    pub workgroup_size: [u32; 3],
    /// Embedded WGSL source string.
    pub wgsl_source: &'static str,
}

/// Returns metadata and WGSL source for the TV-range BT.709 `RGBA8 -> YUV420p` compute shader.
#[must_use]
pub const fn bt709_yuv420p_shader_metadata() -> RenderShaderMetadata {
    RenderShaderMetadata {
        name: "rgba_to_yuv420p_bt709",
        entry_point: "main",
        workgroup_size: [8, 8, 1],
        wgsl_source: RGBA_TO_YUV420P_BT709_WGSL,
    }
}

/// Validates the embedded BT.709 `YUV420p` WGSL compute shader and all built-in
/// `capstudio-shaders` passes via `naga` WebGPU baseline validation.
pub fn validate_render_shaders() -> RenderResult<ShaderRegistry> {
    let meta = bt709_yuv420p_shader_metadata();
    validate_wgsl_source(meta.name, meta.wgsl_source).map_err(|err| {
        RenderError::ShaderValidation {
            shader: meta.name.to_string(),
            reason: err.to_string(),
        }
    })?;

    ShaderRegistry::build_and_validate().map_err(|err| RenderError::ShaderValidation {
        shader: "capstudio_shaders".to_string(),
        reason: err.to_string(),
    })
}

/// Headless GPU/software compositor backend enforcing `MemoryHints::MemoryUsage`.
///
/// When compiled with `--features gpu-wgpu` and a compatible hardware adapter is present,
/// executes the BT.709 `YUV420p` WGSL compute pass on `wgpu::Device`/`wgpu::Queue`;
/// otherwise falls back cleanly to the deterministic CPU reference kernel.
#[derive(Debug)]
pub struct WgpuHeadlessCompositor {
    policy: GpuBudgetPolicy,
    backend: CompositorBackend,
    adapter_name: Option<String>,
    #[cfg(feature = "gpu-wgpu")]
    gpu_state: Option<WgpuDeviceState>,
}

impl Clone for WgpuHeadlessCompositor {
    fn clone(&self) -> Self {
        Self::new(
            self.policy.tier,
            self.backend == CompositorBackend::WgpuHardware,
        )
    }
}

impl WgpuHeadlessCompositor {
    /// Creates a headless compositor for `tier`.
    ///
    /// If `prefer_hardware_gpu` is `true` and `--features gpu-wgpu` is enabled, probes for a
    /// real `wgpu` adapter and creates a `Device`/`Queue` with `MemoryHints::MemoryUsage`.
    /// Falls back transparently to [`CompositorBackend::HeadlessSoftware`] in CPU-only sandboxes.
    #[must_use]
    pub fn new(tier: RenderSurfaceTier, prefer_hardware_gpu: bool) -> Self {
        let policy = GpuBudgetPolicy::for_tier(tier);
        debug_assert_eq!(policy.memory_hints, MemoryHints::MemoryUsage);

        #[cfg(feature = "gpu-wgpu")]
        if prefer_hardware_gpu
            && let Some(state) = try_init_wgpu_device(&policy)
        {
            let adapter_name = Some(state.adapter_name.clone());
            return Self {
                policy,
                backend: CompositorBackend::WgpuHardware,
                adapter_name,
                gpu_state: Some(state),
            };
        }

        let _ = prefer_hardware_gpu;
        Self {
            policy,
            backend: CompositorBackend::HeadlessSoftware,
            adapter_name: None,
            #[cfg(feature = "gpu-wgpu")]
            gpu_state: None,
        }
    }

    /// Returns the active VRAM budget policy (`MemoryHints::MemoryUsage`).
    #[must_use]
    pub fn policy(&self) -> &GpuBudgetPolicy {
        &self.policy
    }

    /// Returns the active execution backend (`WgpuHardware` or `HeadlessSoftware`).
    #[must_use]
    pub fn backend(&self) -> CompositorBackend {
        self.backend
    }

    /// Returns the initialized GPU adapter name when running on hardware `wgpu`.
    #[must_use]
    pub fn adapter_name(&self) -> Option<&str> {
        self.adapter_name.as_deref()
    }

    /// Returns `true` when a real `wgpu` hardware GPU device is active.
    #[must_use]
    pub fn is_hardware_gpu_active(&self) -> bool {
        self.backend == CompositorBackend::WgpuHardware
    }

    /// Composites a multi-layer [`CompositeGraphPlan`] while enforcing VRAM budget limits.
    pub fn composite_frame(&self, plan: &CompositeGraphPlan) -> RenderResult<CompositedPassOutput> {
        plan.validate()?;
        let target_count = (plan.layers.len() as u32).clamp(2, 8);
        let estimated_vram_bytes =
            self.policy
                .validate_frame_allocation(plan.width, plan.height, target_count)?;
        let rgba_frame = render_textured_cpu_reference_frame(plan)?;
        Ok(CompositedPassOutput {
            backend: self.backend,
            rgba_frame,
            estimated_vram_bytes,
        })
    }

    /// Converts an `Rgba8Frame` to TV-range BT.709 planar `YUV420p` (`Y in [16, 235]`,
    /// `Cb/Cr in [16, 240]`) using the `wgpu` compute pipeline when active or the exact
    /// deterministic CPU reference kernel otherwise.
    pub fn convert_rgba8_to_yuv420p_bt709(&self, frame: &Rgba8Frame) -> RenderResult<Yuv420Frame> {
        #[cfg(feature = "gpu-wgpu")]
        if let Some(state) = &self.gpu_state {
            return dispatch_bt709_yuv420p_wgpu(state, frame);
        }
        rgba8_to_yuv420p_bt709_tv(frame)
    }
}

#[cfg(feature = "gpu-wgpu")]
struct WgpuDeviceState {
    adapter_name: String,
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::ComputePipeline,
    bind_group_layout: wgpu::BindGroupLayout,
}

#[cfg(feature = "gpu-wgpu")]
impl std::fmt::Debug for WgpuDeviceState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WgpuDeviceState")
            .field("adapter_name", &self.adapter_name)
            .finish()
    }
}

#[cfg(feature = "gpu-wgpu")]
fn try_init_wgpu_device(policy: &GpuBudgetPolicy) -> Option<WgpuDeviceState> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        force_fallback_adapter: false,
        compatible_surface: None,
    }))
    .ok()?;

    let adapter_name = adapter.get_info().name;
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("capstudio_headless_compositor"),
        required_features: wgpu::Features::empty(),
        required_limits: wgpu::Limits::downlevel_defaults(),
        experimental_features: wgpu::ExperimentalFeatures::disabled(),
        memory_hints: policy.memory_hints.clone(),
        trace: wgpu::Trace::Off,
    }))
    .ok()?;

    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("rgba_to_yuv420p_bt709"),
        source: wgpu::ShaderSource::Wgsl(RGBA_TO_YUV420P_BT709_WGSL.into()),
    });

    let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("bt709_yuv420p_bgl"),
        entries: &[
            bgl_entry(0, wgpu::BufferBindingType::Uniform),
            bgl_entry(1, wgpu::BufferBindingType::Storage { read_only: true }),
            bgl_entry(2, wgpu::BufferBindingType::Storage { read_only: false }),
            bgl_entry(3, wgpu::BufferBindingType::Storage { read_only: false }),
            bgl_entry(4, wgpu::BufferBindingType::Storage { read_only: false }),
        ],
    });

    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("bt709_yuv420p_layout"),
        bind_group_layouts: &[Some(&bind_group_layout)],
        immediate_size: 0,
    });

    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("bt709_yuv420p_pipeline"),
        layout: Some(&pipeline_layout),
        module: &shader,
        entry_point: Some("main"),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        cache: None,
    });

    Some(WgpuDeviceState {
        adapter_name,
        device,
        queue,
        pipeline,
        bind_group_layout,
    })
}

#[cfg(feature = "gpu-wgpu")]
fn bgl_entry(binding: u32, ty: wgpu::BufferBindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

#[cfg(feature = "gpu-wgpu")]
fn dispatch_bt709_yuv420p_wgpu(
    state: &WgpuDeviceState,
    frame: &Rgba8Frame,
) -> RenderResult<Yuv420Frame> {
    if frame.width == 0
        || frame.height == 0
        || !frame.width.is_multiple_of(2)
        || !frame.height.is_multiple_of(2)
    {
        return Err(RenderError::InvalidDimensions {
            width: frame.width,
            height: frame.height,
            reason: "YUV420p conversion requires non-zero even frame dimensions".to_string(),
        });
    }

    let w = frame.width;
    let h = frame.height;
    let cw = w / 2;
    let ch = h / 2;
    let y_len = (w as usize) * (h as usize);
    let c_len = (cw as usize) * (ch as usize);

    let params_bytes: Vec<u8> = [w, h, cw, ch]
        .into_iter()
        .flat_map(u32::to_le_bytes)
        .collect();

    let params_buf = create_init_buffer(
        &state.device,
        &state.queue,
        "yuv_params",
        &params_bytes,
        wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    );
    let rgba_buf = create_init_buffer(
        &state.device,
        &state.queue,
        "rgba_in",
        &frame.pixels,
        wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
    );

    let y_byte_len = (y_len * 4) as u64;
    let c_byte_len = (c_len * 4) as u64;
    let y_buf = create_storage_out(&state.device, "y_out", y_byte_len);
    let u_buf = create_storage_out(&state.device, "u_out", c_byte_len);
    let v_buf = create_storage_out(&state.device, "v_out", c_byte_len);
    let y_stage = create_readback_buffer(&state.device, "y_stage", y_byte_len);
    let u_stage = create_readback_buffer(&state.device, "u_stage", c_byte_len);
    let v_stage = create_readback_buffer(&state.device, "v_stage", c_byte_len);

    let bind_group = state.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("bt709_yuv420p_bg"),
        layout: &state.bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: params_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: rgba_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: y_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: u_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: v_buf.as_entire_binding(),
            },
        ],
    });

    let mut encoder = state
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("bt709_yuv420p_encoder"),
        });
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("bt709_yuv420p_pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&state.pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups(cw.div_ceil(8), ch.div_ceil(8), 1);
    }
    encoder.copy_buffer_to_buffer(&y_buf, 0, &y_stage, 0, y_byte_len);
    encoder.copy_buffer_to_buffer(&u_buf, 0, &u_stage, 0, c_byte_len);
    encoder.copy_buffer_to_buffer(&v_buf, 0, &v_stage, 0, c_byte_len);
    state.queue.submit(Some(encoder.finish()));

    let y_plane = read_u32_plane_as_u8(&state.device, &y_stage)?;
    let u_plane = read_u32_plane_as_u8(&state.device, &u_stage)?;
    let v_plane = read_u32_plane_as_u8(&state.device, &v_stage)?;

    Ok(Yuv420Frame {
        width: w,
        height: h,
        y_plane,
        u_plane,
        v_plane,
    })
}

#[cfg(feature = "gpu-wgpu")]
fn create_init_buffer(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    label: &str,
    data: &[u8],
    usage: wgpu::BufferUsages,
) -> wgpu::Buffer {
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: data.len() as u64,
        usage,
        mapped_at_creation: false,
    });
    queue.write_buffer(&buf, 0, data);
    buf
}

#[cfg(feature = "gpu-wgpu")]
fn create_storage_out(device: &wgpu::Device, label: &str, size: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    })
}

#[cfg(feature = "gpu-wgpu")]
fn create_readback_buffer(device: &wgpu::Device, label: &str, size: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

#[cfg(feature = "gpu-wgpu")]
fn read_u32_plane_as_u8(device: &wgpu::Device, buffer: &wgpu::Buffer) -> RenderResult<Vec<u8>> {
    let slice = buffer.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |res| {
        let _ = tx.send(res);
    });
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    rx.recv()
        .map_err(|err| RenderError::InvalidArgument(format!("GPU readback channel error: {err}")))?
        .map_err(|err| RenderError::InvalidArgument(format!("GPU buffer map failed: {err}")))?;

    let mapped = slice.get_mapped_range();
    let out: Vec<u8> = mapped
        .chunks_exact(4)
        .map(|chunk| u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]) as u8)
        .collect();
    drop(mapped);
    buffer.unmap();
    Ok(out)
}
