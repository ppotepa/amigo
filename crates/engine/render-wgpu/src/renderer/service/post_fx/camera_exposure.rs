use amigo_core::AmigoResult;
use amigo_math::{ColorRgba, Vec2};
use amigo_render_api::{CameraExposure2d, CameraExposureMode2d};
use wgpu::util::DeviceExt;

use crate::WgpuOffscreenTarget;
use crate::renderer::TextureVertex;
use crate::renderer::service::WgpuSceneRenderer;

use super::executor::effect_executor;

pub(super) struct CameraExposureExecutor;

effect_executor!(
    CameraExposureExecutor,
    crate::renderer::service::POST_FX_EXECUTOR_CAMERA_EXPOSURE,
    into_camera_exposure,
    |renderer, ctx, effect| execute_camera_exposure(renderer, effect, ctx.input_view, ctx.output)
);

#[repr(C)]
#[derive(Clone, Copy)]
struct CameraExposureUniform {
    iso: f32,
    compensation: f32,
    white_balance: f32,
    nd_stops: f32,
    target_luma: f32,
    adaptation_speed: f32,
    min_iso: f32,
    max_iso: f32,
    opacity: f32,
    mode: f32,
}

pub(crate) fn execute_camera_exposure(
    renderer: &mut WgpuSceneRenderer,
    effect: CameraExposure2d,
    input_view: &wgpu::TextureView,
    output: &mut WgpuOffscreenTarget,
) -> AmigoResult<()> {
    let effect = effect.normalized();
    if !effect.is_active() {
        return renderer.copy_offscreen_to_offscreen(output, input_view);
    }

    let device = &output.device;
    let queue = &output.queue;
    let source_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("amigo-camera-exposure-sampler"),
        address_mode_u: wgpu::AddressMode::ClampToEdge,
        address_mode_v: wgpu::AddressMode::ClampToEdge,
        address_mode_w: wgpu::AddressMode::ClampToEdge,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Nearest,
        ..Default::default()
    });
    let texture_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("amigo-camera-exposure-texture-bind-group"),
        layout: &renderer.texture_bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(input_view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&source_sampler),
            },
        ],
    });

    let uniforms = CameraExposureUniform {
        iso: effect.iso,
        compensation: effect.compensation,
        white_balance: effect.white_balance,
        nd_stops: effect.nd_stops,
        target_luma: effect.target_luma,
        adaptation_speed: effect.adaptation_speed,
        min_iso: effect.min_iso,
        max_iso: effect.max_iso,
        opacity: effect.opacity,
        mode: match effect.mode {
            CameraExposureMode2d::Auto => 1.0,
            CameraExposureMode2d::Manual => 0.0,
        },
    };
    let uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("amigo-camera-exposure-uniform-buffer"),
        contents: bytes_of(&uniforms),
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    });
    let uniform_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("amigo-camera-exposure-uniform-bind-group"),
        layout: &renderer.wet_reflections_uniform_bind_group_layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: uniform_buffer.as_entire_binding(),
        }],
    });

    let vertices = fullscreen_vertices();
    let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("amigo-camera-exposure-vertex-buffer"),
        contents: bytes_of_slice(&vertices),
        usage: wgpu::BufferUsages::VERTEX,
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("amigo-camera-exposure-encoder"),
    });
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("amigo-camera-exposure-pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &output.view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            occlusion_query_set: None,
            timestamp_writes: None,
            multiview_mask: None,
        });
        pass.set_pipeline(
            renderer.post_fx_pipeline(crate::renderer::service::POST_FX_EXECUTOR_CAMERA_EXPOSURE),
        );
        pass.set_bind_group(0, &texture_bind_group, &[]);
        pass.set_bind_group(1, &uniform_bind_group, &[]);
        pass.set_vertex_buffer(0, vertex_buffer.slice(..));
        pass.draw(0..vertices.len() as u32, 0..1);
    }

    queue.submit(Some(encoder.finish()));
    Ok(())
}

fn fullscreen_vertices() -> [TextureVertex; 6] {
    [
        TextureVertex::new(Vec2::new(-1.0, -1.0), Vec2::new(0.0, 1.0), ColorRgba::WHITE),
        TextureVertex::new(Vec2::new(1.0, -1.0), Vec2::new(1.0, 1.0), ColorRgba::WHITE),
        TextureVertex::new(Vec2::new(1.0, 1.0), Vec2::new(1.0, 0.0), ColorRgba::WHITE),
        TextureVertex::new(Vec2::new(-1.0, -1.0), Vec2::new(0.0, 1.0), ColorRgba::WHITE),
        TextureVertex::new(Vec2::new(1.0, 1.0), Vec2::new(1.0, 0.0), ColorRgba::WHITE),
        TextureVertex::new(Vec2::new(-1.0, 1.0), Vec2::new(0.0, 0.0), ColorRgba::WHITE),
    ]
}

fn bytes_of<T>(value: &T) -> &[u8] {
    // SAFETY: the reference is valid and aligned for `size_of::<T>()` bytes for the whole
    // borrow and u8 has alignment 1, so the byte view cannot outlive or outrun the value;
    // callers pass only `#[repr(C)]` plain-data uniform/vertex structs without pointers, whose
    // bytes are only copied into GPU buffers.
    unsafe {
        std::slice::from_raw_parts((value as *const T) as *const u8, std::mem::size_of::<T>())
    }
}

fn bytes_of_slice<T>(slice: &[T]) -> &[u8] {
    // SAFETY: the slice is valid for `size_of_val(slice)` contiguous bytes for the whole
    // borrow and u8 has alignment 1; callers pass only `#[repr(C)]` plain-data vertex/instance
    // elements without pointers, whose bytes are only copied into GPU buffers.
    unsafe { std::slice::from_raw_parts(slice.as_ptr() as *const u8, std::mem::size_of_val(slice)) }
}
