use std::{mem::size_of, path::PathBuf};

use amigo_assets::AssetKey;
use amigo_core::AmigoResult;
use amigo_math::Vec2;
use amigo_render_api::RenderDepthAuxMap2d;
use wgpu::util::DeviceExt;

use crate::renderer::*;

const MAX_PLATE_RELIGHT_LIGHTS: usize = 16;

mod diagnostics;
mod sources;
#[cfg(test)]
mod tests;

use diagnostics::*;
use sources::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PlateRelightSkipReason {
    None,
    NoAuxCommand,
    NoSurfaceAsset,
    MissingSurfaceTexture,
    MissingAuxTexture,
    MissingDepthTexture,
    NoLightsFinalOutput,
}

impl PlateRelightSkipReason {
    fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::NoAuxCommand => "no_aux_command",
            Self::NoSurfaceAsset => "no_surface_asset",
            Self::MissingSurfaceTexture => "missing_surface_texture",
            Self::MissingAuxTexture => "missing_aux_texture",
            Self::MissingDepthTexture => "missing_depth_texture",
            Self::NoLightsFinalOutput => "no_lights_final_output",
        }
    }

    fn diagnostic_color(self) -> ColorRgba {
        match self {
            Self::None => ColorRgba::new(0.0, 0.0, 0.0, 1.0),
            Self::NoAuxCommand => ColorRgba::new(1.0, 0.0, 1.0, 1.0),
            Self::NoSurfaceAsset => ColorRgba::new(1.0, 0.85, 0.0, 1.0),
            Self::MissingSurfaceTexture => ColorRgba::new(1.0, 0.05, 0.02, 1.0),
            Self::MissingAuxTexture => ColorRgba::new(0.05, 0.25, 1.0, 1.0),
            Self::MissingDepthTexture => ColorRgba::new(0.0, 0.9, 1.0, 1.0),
            Self::NoLightsFinalOutput => ColorRgba::new(0.15, 0.15, 0.15, 1.0),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct PlateRelightUniform {
    canvas: [f32; 4],
    params0: [f32; 4],
    params1: [f32; 4],
    params2: [f32; 4],
    params3: [f32; 4],
    params4: [f32; 4],
    light_pos_rad: [[f32; 4]; MAX_PLATE_RELIGHT_LIGHTS],
    light_color_intensity: [[f32; 4]; MAX_PLATE_RELIGHT_LIGHTS],
    light_dir_type: [[f32; 4]; MAX_PLATE_RELIGHT_LIGHTS],
    light_extra: [[f32; 4]; MAX_PLATE_RELIGHT_LIGHTS],
}

#[derive(Clone, Copy)]
struct PlateRelightLight {
    pos_rad: [f32; 4],
    color_intensity: [f32; 4],
    dir_type: [f32; 4],
    extra: [f32; 4],
}

#[derive(Clone, Copy)]
enum PlateRelightSourcePayload {
    BeaconContract,
    Unsupported,
}

struct WgpuPlateRelightSource {
    common: amigo_render_api::LightSource2dCommon,
    payload: PlateRelightSourcePayload,
}

pub(super) fn apply_plate_relight_after_world(
    renderer: &mut WgpuSceneRenderer,
    request: &WgpuFrameRenderRequest<'_>,
    target: &mut WgpuOffscreenTarget,
) -> AmigoResult<()> {
    let aux_commands = request.world_2d.depth_aux_maps;
    let aux_count = aux_commands.len();
    let debug_requested = is_plate_relight_debug(request);
    let relight_sources = plate_relight_sources_from_frame(request.world_2d.light_sources);
    let light_count = relight_sources
        .iter()
        .filter(|source| plate_relight_source_active(source))
        .count();

    let Some(aux) = aux_commands
        .iter()
        .find(|command| command.surface_asset.is_some())
    else {
        set_status(
            renderer,
            request,
            PlateRelightSkipReason::NoAuxCommand,
            false,
            debug_requested,
            aux_count,
            light_count,
            None,
            None,
            false,
            false,
            false,
        );
        if debug_requested {
            return draw_plate_relight_debug_skip(
                renderer,
                target,
                PlateRelightSkipReason::NoAuxCommand.diagnostic_color(),
            );
        }
        return Ok(());
    };
    let Some(surface_asset) = aux.surface_asset.as_ref() else {
        set_status(
            renderer,
            request,
            PlateRelightSkipReason::NoSurfaceAsset,
            false,
            debug_requested,
            aux_count,
            light_count,
            Some(aux),
            None,
            false,
            false,
            false,
        );
        if debug_requested {
            return draw_plate_relight_debug_skip(
                renderer,
                target,
                PlateRelightSkipReason::NoSurfaceAsset.diagnostic_color(),
            );
        }
        return Ok(());
    };

    let device = target.device.clone();
    let queue = target.queue.clone();
    let mut scene_source =
        super::offscreen_ops::compatible_offscreen_target(target, "amigo-plate-relight-source");
    renderer.copy_offscreen_to_offscreen(&mut scene_source, &target.view.clone())?;

    let Some((surface_view, sampler)) = texture_view_for_asset(
        renderer,
        &device,
        &queue,
        request,
        &aux.asset,
        surface_asset,
        "surface",
    ) else {
        set_status(
            renderer,
            request,
            PlateRelightSkipReason::MissingSurfaceTexture,
            false,
            debug_requested,
            aux_count,
            light_count,
            Some(aux),
            Some(surface_asset),
            false,
            false,
            false,
        );
        if debug_requested {
            return draw_plate_relight_debug_skip(
                renderer,
                target,
                PlateRelightSkipReason::MissingSurfaceTexture.diagnostic_color(),
            );
        }
        return Ok(());
    };
    let Some((aux_view, _)) = texture_view_for_asset(
        renderer,
        &device,
        &queue,
        request,
        &aux.asset,
        &aux.asset,
        "depth_aux",
    ) else {
        set_status(
            renderer,
            request,
            PlateRelightSkipReason::MissingAuxTexture,
            false,
            debug_requested,
            aux_count,
            light_count,
            Some(aux),
            Some(surface_asset),
            true,
            false,
            false,
        );
        if debug_requested {
            return draw_plate_relight_debug_skip(
                renderer,
                target,
                PlateRelightSkipReason::MissingAuxTexture.diagnostic_color(),
            );
        }
        return Ok(());
    };
    let depth_commands = request.world_2d.depth_maps;
    let depth_command = depth_commands
        .iter()
        .find(|command| same_canvas_size(command.size, aux.size))
        .or_else(|| depth_commands.first());

    let mut depth_mode = 0.0f32;
    let mut depth_loaded = false;
    let depth_view = if let Some(command) = depth_command {
        match texture_view_for_asset(
            renderer,
            &device,
            &queue,
            request,
            &aux.asset,
            &command.asset,
            "depth",
        ) {
            Some((view, _)) => {
                depth_loaded = true;
                depth_mode = if command.white_is_near { -1.0 } else { 1.0 };
                view
            }
            None => {
                if debug_requested {
                    set_status(
                        renderer,
                        request,
                        PlateRelightSkipReason::MissingDepthTexture,
                        false,
                        true,
                        aux_count,
                        light_count,
                        Some(aux),
                        Some(surface_asset),
                        true,
                        true,
                        false,
                    );
                    return draw_plate_relight_debug_skip(
                        renderer,
                        target,
                        PlateRelightSkipReason::MissingDepthTexture.diagnostic_color(),
                    );
                }
                aux_view.clone()
            }
        }
    } else {
        aux_view.clone()
    };

    let mut uniforms = plate_relight_uniforms(relight_sources.as_slice(), aux.size, depth_mode);
    uniforms.params4[1] = plate_relight_debug_mode(&request.camera_debug_view);
    if uniforms.canvas[3] <= 0.0 && uniforms.params4[1] <= 0.5 {
        set_status(
            renderer,
            request,
            PlateRelightSkipReason::NoLightsFinalOutput,
            false,
            false,
            aux_count,
            light_count,
            Some(aux),
            Some(surface_asset),
            true,
            true,
            depth_loaded,
        );
        return Ok(());
    }

    let texture_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("amigo-plate-relight-texture-bind-group"),
        layout: &renderer.wet_reflections_texture_bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&scene_source.view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&surface_view),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(&aux_view),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::TextureView(&depth_view),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: wgpu::BindingResource::Sampler(&sampler),
            },
        ],
    });
    let uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("amigo-plate-relight-uniform-buffer"),
        contents: bytes_of(&uniforms),
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    });
    let uniform_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("amigo-plate-relight-uniform-bind-group"),
        layout: &renderer.wet_reflections_uniform_bind_group_layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: uniform_buffer.as_entire_binding(),
        }],
    });
    let vertices = fullscreen_vertices();
    let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("amigo-plate-relight-vertex-buffer"),
        contents: bytes_of_slice(&vertices),
        usage: wgpu::BufferUsages::VERTEX,
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("amigo-plate-relight-encoder"),
    });
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("amigo-plate-relight-pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &target.view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
                depth_slice: None,
            })],
            depth_stencil_attachment: None,
            occlusion_query_set: None,
            timestamp_writes: None,
            multiview_mask: None,
        });
        pass.set_pipeline(
            renderer.post_fx_pipeline(crate::renderer::service::POST_FX_AUX_PLATE_RELIGHT),
        );
        pass.set_bind_group(0, &texture_bind_group, &[]);
        pass.set_bind_group(1, &uniform_bind_group, &[]);
        pass.set_vertex_buffer(0, vertex_buffer.slice(..));
        pass.draw(0..vertices.len() as u32, 0..1);
    }
    queue.submit(std::iter::once(encoder.finish()));
    set_status(
        renderer,
        request,
        PlateRelightSkipReason::None,
        true,
        false,
        aux_count,
        light_count,
        Some(aux),
        Some(surface_asset),
        true,
        true,
        depth_loaded,
    );

    Ok(())
}

fn texture_view_for_asset(
    renderer: &mut WgpuSceneRenderer,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    request: &WgpuFrameRenderRequest<'_>,
    aux_asset: &AssetKey,
    asset: &AssetKey,
    label: &str,
) -> Option<(wgpu::TextureView, wgpu::Sampler)> {
    let image_path = request
        .assets
        .prepared_asset(asset)
        .and_then(|prepared| crate::renderer::assets::resolve_image_path(&prepared))
        .or_else(|| direct_asset_path(aux_asset, asset));
    let image_path = image_path?;
    let texture = renderer.ensure_data_texture_from_path(
        device,
        queue,
        format!("plate-relight:{label}:{}", asset.as_str()),
        image_path,
        true,
        false,
    )?;
    Some((texture._view.clone(), texture._sampler.clone()))
}

fn direct_asset_candidates(aux_asset: &AssetKey, asset: &AssetKey) -> Vec<PathBuf> {
    let key = asset.as_str();
    let mod_id = asset
        .as_str()
        .split('/')
        .next()
        .filter(|segment| !segment.is_empty())
        .or_else(|| {
            aux_asset
                .as_str()
                .split('/')
                .next()
                .filter(|segment| !segment.is_empty())
        })
        .unwrap_or_default();
    let stripped_key = key
        .strip_prefix(&format!("{mod_id}/"))
        .unwrap_or(key)
        .to_owned();

    let mut candidates = vec![
        PathBuf::from(key),
        PathBuf::from("mods").join(key),
        PathBuf::from("..").join(key),
        PathBuf::from("..").join("..").join("mods").join(key),
        PathBuf::from("mods").join("office_desk_mod").join(key),
    ];
    if !mod_id.is_empty() {
        candidates.push(PathBuf::from(&stripped_key));
        candidates.push(PathBuf::from("..").join(mod_id).join(&stripped_key));
        candidates.push(PathBuf::from("mods").join(mod_id).join(&stripped_key));
    }
    candidates
}

fn direct_asset_path(aux_asset: &AssetKey, asset: &AssetKey) -> Option<PathBuf> {
    direct_asset_candidates(aux_asset, asset)
        .into_iter()
        .find(|path| path.is_file())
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
    unsafe { std::slice::from_raw_parts((value as *const T).cast::<u8>(), size_of::<T>()) }
}

fn bytes_of_slice<T>(values: &[T]) -> &[u8] {
    // SAFETY: the slice is valid for `size_of_val(slice)` contiguous bytes for the whole
    // borrow and u8 has alignment 1; callers pass only `#[repr(C)]` plain-data vertex/instance
    // elements without pointers, whose bytes are only copied into GPU buffers.
    unsafe {
        std::slice::from_raw_parts(values.as_ptr().cast::<u8>(), std::mem::size_of_val(values))
    }
}
