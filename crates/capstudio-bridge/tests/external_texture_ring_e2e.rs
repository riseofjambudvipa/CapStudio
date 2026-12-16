// SPDX-License-Identifier: Apache-2.0

//! End-to-end verification for M10.1 Zero-Copy `ExternalTextureTarget`, `TripleBufferSwapRing`,
//! generation fencing, and `SurfaceProducerRegistry` integration across all 6 platform handles.

use std::collections::BTreeSet;

use capstudio_bridge::{
    BridgeError, SurfacePixelFormat as BridgePixelFormat, SurfaceProducerRegistry, SurfaceState,
};
use capstudio_render::{
    BlendMode, ExternalTextureTarget, HeadlessRgbaTextureTarget, NativeTextureHandle, PixelRect,
    RenderGraphPlan, RenderLayerSpec, RenderMode, Rgba8Frame, SurfacePixelFormat,
    TextureSlotState, TripleBufferSwapRing, render_cpu_reference_frame,
    verify_preview_export_parity,
};

fn render_test_frame(width: u32, height: u32, frame_idx: u64) -> Rgba8Frame {
    let shift = ((frame_idx % 10) as f32) * 0.08;
    let plan = RenderGraphPlan {
        width,
        height,
        mode: RenderMode::Preview,
        background_rgba: [0.1 + shift * 0.5, 0.2, 0.35, 1.0],
        layers: vec![
            RenderLayerSpec {
                layer_id: "base_rect".to_string(),
                z_index: 1,
                opacity: 1.0,
                blend_mode: BlendMode::Normal,
                fill_rgba: [0.25, 0.5 + shift * 0.3, 0.75, 1.0],
                bounds: PixelRect {
                    x: 1,
                    y: 1,
                    width: width.saturating_sub(2),
                    height: height.saturating_sub(2),
                },
                visible: true,
            },
            RenderLayerSpec {
                layer_id: "accent_badge".to_string(),
                z_index: 2,
                opacity: 0.6,
                blend_mode: BlendMode::Additive,
                fill_rgba: [0.4, 0.2, 0.1 + shift * 0.4, 1.0],
                bounds: PixelRect {
                    x: 4,
                    y: 4,
                    width: width / 2,
                    height: height / 2,
                },
                visible: true,
            },
        ],
    };
    render_cpu_reference_frame(&plan).expect("render CPU reference frame")
}

#[test]
fn triple_buffer_swap_ring_60_frame_roundtrip_is_monotonic_and_tear_free() {
    let width = 16;
    let height = 16;
    let mut ring = TripleBufferSwapRing::new_headless(width, height, SurfacePixelFormat::Rgba8Unorm)
        .expect("create headless triple-buffer ring");
    assert_eq!(ring.dimensions(), (width, height));
    assert_eq!(ring.pixel_format(), SurfacePixelFormat::Rgba8Unorm);
    assert!(!ring.is_zero_copy());
    assert_eq!(ring.generation(), 1);
    assert!(ring.acquire_display_slot().expect("initial display").is_none());

    let mut seen_slots = BTreeSet::new();
    let mut prev_seq = 0_u64;
    let mut in_flight_slot: Option<usize> = None;

    for frame_idx in 1..=60_u64 {
        let rendered = render_test_frame(width, height, frame_idx);

        // 1. Acquire write slot -> must be in Writing state and NEVER collide with InFlightDisplay.
        let write_slot = ring.acquire_write_slot().expect("acquire write slot");
        assert_eq!(write_slot.state, TextureSlotState::Writing);
        assert_eq!(write_slot.generation, 1);
        if let Some(display_idx) = in_flight_slot {
            assert_ne!(
                write_slot.slot_index, display_idx,
                "writer collided with in-flight display slot {display_idx} on frame {frame_idx}"
            );
        }
        let slot_index = write_slot.slot_index;
        let generation = write_slot.generation;
        write_slot.write_rgba_bytes(&rendered.pixels);
        seen_slots.insert(slot_index);

        // 2. Commit slot -> transitions Writing -> Ready with strictly monotonic frame_seq.
        let seq = ring
            .commit_slot(slot_index, generation)
            .expect("commit write slot");
        assert_eq!(seq, frame_idx);
        assert!(seq > prev_seq);
        prev_seq = seq;
        assert_eq!(ring.slots()[slot_index].state, TextureSlotState::Ready);
        assert_eq!(ring.slots()[slot_index].frame_seq, frame_idx);

        // 3. Acquire display slot -> transitions Ready -> InFlightDisplay with exact pixel parity.
        let display_slot = ring
            .acquire_display_slot()
            .expect("acquire display slot")
            .expect("committed slot must be present");
        assert_eq!(display_slot.slot_index, slot_index);
        assert_eq!(display_slot.state, TextureSlotState::InFlightDisplay);
        assert_eq!(display_slot.frame_seq, frame_idx);
        assert_eq!(
            display_slot.rgba_staging.as_deref(),
            Some(rendered.pixels.as_slice())
        );
        in_flight_slot = Some(display_slot.slot_index);
    }

    assert_eq!(ring.last_committed_seq(), 60);
    assert_eq!(seen_slots, BTreeSet::from([0, 1, 2]));

    // Verify mailbox overwrite while a frame is InFlightDisplay still never tears the display slot.
    let pinned_display = in_flight_slot.expect("display slot active");
    let frame_a = render_test_frame(width, height, 61);
    let slot_a = ring.acquire_write_slot().expect("acquire slot A");
    assert_ne!(slot_a.slot_index, pinned_display);
    let (idx_a, gen_a) = (slot_a.slot_index, slot_a.generation);
    slot_a.write_rgba_bytes(&frame_a.pixels);
    let seq_a = ring.commit_slot(idx_a, gen_a).expect("commit A");

    let frame_b = render_test_frame(width, height, 62);
    let slot_b = ring.acquire_write_slot().expect("acquire slot B");
    assert_ne!(slot_b.slot_index, pinned_display);
    assert_ne!(slot_b.slot_index, idx_a);
    let (idx_b, gen_b) = (slot_b.slot_index, slot_b.generation);
    slot_b.write_rgba_bytes(&frame_b.pixels);
    let seq_b = ring.commit_slot(idx_b, gen_b).expect("commit B");
    assert_eq!(seq_b, seq_a + 1);

    // Consumer skips superseded slot A and receives newest slot B without tearing.
    let newest = ring
        .acquire_display_slot()
        .expect("acquire newest display")
        .expect("newest slot present");
    assert_eq!(newest.slot_index, idx_b);
    assert_eq!(newest.frame_seq, seq_b);
    assert_eq!(newest.rgba_staging.as_deref(), Some(frame_b.pixels.as_slice()));
}

#[test]
fn generation_fencing_blocks_stale_writes_after_cleanup_and_resumes_on_next_generation() {
    let mut registry = SurfaceProducerRegistry::new();
    let android_handles_gen1 = [
        NativeTextureHandle::AHardwareBuffer { ptr: 0xAA01, stride: 64 },
        NativeTextureHandle::AHardwareBuffer { ptr: 0xAA02, stride: 64 },
        NativeTextureHandle::AHardwareBuffer { ptr: 0xAA03, stride: 64 },
    ];
    let desc = registry
        .register_external_surface(
            501,
            16,
            16,
            BridgePixelFormat::Rgba8UnormSrgb,
            android_handles_gen1,
        )
        .expect("register Android external surface");
    assert_eq!(desc.state, SurfaceState::Active);
    assert_eq!(desc.generation, 1);

    // Acquire a write slot in generation 1 before backgrounding.
    let (stale_slot_idx, stale_gen) = {
        let ring = registry.swap_ring_mut(desc.surface_id).expect("swap ring");
        assert!(ring.is_zero_copy());
        let slot = ring.acquire_write_slot().expect("acquire gen1 write slot");
        (slot.slot_index, slot.generation)
    };
    assert_eq!(stale_gen, 1);

    // Android background event: on_surface_cleanup -> invalidates swap ring generation.
    let paused = registry
        .on_surface_cleanup(desc.surface_id)
        .expect("on_surface_cleanup succeeds");
    assert_eq!(paused.state, SurfaceState::PausedNeedsRecreate);

    // Stale commit, new write acquisition, display acquisition, and RGBA present MUST fail closed.
    {
        let ring = registry.swap_ring_mut(desc.surface_id).expect("swap ring");
        assert!(!ring.is_active());
        assert!(ring.commit_slot(stale_slot_idx, stale_gen).is_err());
        assert!(ring.acquire_write_slot().is_err());
        assert!(ring.acquire_display_slot().is_err());
    }
    let dummy_rgba = vec![0_u8; 16 * 16 * 4];
    let blocked_present = registry.present_frame_rgba(desc.surface_id, &dummy_rgba, 16);
    assert!(matches!(
        blocked_present,
        Err(BridgeError::InvalidSurfaceState {
            operation: "present_frame_rgba",
            state: "PausedNeedsRecreate",
            ..
        })
    ));

    // Android foreground resume: on_surface_available_with_handles bumps generation -> 2.
    let android_handles_gen2 = [
        NativeTextureHandle::AHardwareBuffer { ptr: 0xBB01, stride: 128 },
        NativeTextureHandle::AHardwareBuffer { ptr: 0xBB02, stride: 128 },
        NativeTextureHandle::AHardwareBuffer { ptr: 0xBB03, stride: 128 },
    ];
    let resumed = registry
        .on_surface_available_with_handles(desc.surface_id, 32, 32, android_handles_gen2)
        .expect("resume on generation + 1");
    assert_eq!(resumed.state, SurfaceState::Active);
    assert_eq!(resumed.generation, 2);
    assert_eq!((resumed.width, resumed.height), (32, 32));

    // Even after resume, committing with stale generation 1 MUST fail closed; generation 2 succeeds.
    {
        let ring = registry.swap_ring_mut(desc.surface_id).expect("swap ring");
        assert!(ring.is_active());
        assert_eq!(ring.generation(), 2);
        let slot = ring.acquire_write_slot().expect("acquire gen2 write slot");
        let slot_idx = slot.slot_index;
        assert_eq!(slot.generation, 2);
        assert!(ring.commit_slot(slot_idx, stale_gen).is_err());
        let seq = ring
            .commit_slot(slot_idx, 2)
            .expect("commit with active generation 2");
        assert_eq!(seq, 1);
        let display = ring
            .acquire_display_slot()
            .expect("acquire gen2 display")
            .expect("gen2 slot ready");
        assert_eq!(display.generation, 2);
        assert_eq!(display.state, TextureSlotState::InFlightDisplay);
    }

    // Permanent destruction invalidates generation and refuses further writes.
    let destroyed = registry
        .destroy_surface(desc.surface_id)
        .expect("destroy surface");
    assert_eq!(destroyed.state, SurfaceState::Destroyed);
    let ring = registry.swap_ring_mut(desc.surface_id).expect("swap ring");
    assert!(!ring.is_active());
    assert!(ring.acquire_write_slot().is_err());
}

#[test]
fn headless_rgba_fallback_and_all_six_native_handles_achieve_exact_byte_parity() {
    let width = 16;
    let height = 16;
    let rendered = render_test_frame(width, height, 7);

    // 1. Direct HeadlessRgbaTextureTarget verification (<= 1 LSB, exact 0 delta).
    let mut headless =
        HeadlessRgbaTextureTarget::new(width, height, SurfacePixelFormat::Rgba8Unorm)
            .expect("create HeadlessRgbaTextureTarget");
    assert!(!headless.is_zero_copy());
    let seq = headless
        .present_rgba_frame(&rendered)
        .expect("present rendered frame to headless target");
    assert_eq!(seq, 1);
    let report = headless
        .verify_display_parity(&rendered, 1)
        .expect("headless RGBA parity <= 1 LSB");
    assert_eq!(report.max_channel_delta, 0);
    assert_eq!(report.rmse, 0.0);

    // 2. Verify all 6 NativeTextureHandle variants through SurfaceProducerRegistry.
    let stride = width * 4;
    let variants: [(NativeTextureHandle, bool); 6] = [
        (
            NativeTextureHandle::DmaBufFd {
                fd: 42,
                modifier: 0,
                stride,
            },
            true,
        ),
        (
            NativeTextureHandle::IoSurface {
                ptr: 0x1000_0001,
                plane: 0,
                stride,
            },
            true,
        ),
        (
            NativeTextureHandle::DxgiNtHandle {
                handle: 0x2000_0002,
                keyed_mutex_key: 0,
                stride,
            },
            true,
        ),
        (
            NativeTextureHandle::AHardwareBuffer {
                ptr: 0x3000_0003,
                stride,
            },
            true,
        ),
        (NativeTextureHandle::WebCanvas { canvas_id: 99 }, true),
        (NativeTextureHandle::HeadlessRgba { width, height }, false),
    ];

    let mut registry = SurfaceProducerRegistry::new();
    for (idx, (handle, expected_zero_copy)) in variants.into_iter().enumerate() {
        let desc = registry
            .register_external_surface(
                (idx as i64) + 100,
                width,
                height,
                BridgePixelFormat::Rgba8UnormSrgb,
                [handle; 3],
            )
            .expect("register external surface variant");
        assert_eq!(
            registry
                .swap_ring(desc.surface_id)
                .expect("ring lookup")
                .is_zero_copy(),
            expected_zero_copy
        );

        let updated = registry
            .present_frame_rgba(desc.surface_id, &rendered.pixels, (idx as u64 + 1) * 16)
            .expect("present rendered RGBA frame");
        assert_eq!(updated.frames_presented, 1);

        let (latest_bytes, ts) = registry
            .latest_frame_rgba(desc.surface_id)
            .expect("read latest frame")
            .expect("frame must exist");
        assert_eq!(ts, (idx as u64 + 1) * 16);
        assert_eq!(latest_bytes, rendered.pixels.as_slice());

        let display_slot = registry
            .swap_ring(desc.surface_id)
            .expect("ring lookup")
            .current_display_slot()
            .expect("display slot active");
        assert_eq!(display_slot.handle, handle);
        assert_eq!(display_slot.state, TextureSlotState::InFlightDisplay);

        let actual_frame = Rgba8Frame {
            width,
            height,
            pixels: latest_bytes.to_vec(),
        };
        let parity =
            verify_preview_export_parity(&rendered, &actual_frame, 1).expect("parity <= 1 LSB");
        assert_eq!(parity.max_channel_delta, 0);
    }
}
