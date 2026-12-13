use super::material_candidates::WgpuMaterialCandidate2d;
use super::*;
use crate::renderer::npr::world_pass::{
    collect_npr_triangle_hatching, push_npr_hatch_segments, push_npr_ink_edge,
};
use amigo_material_api::MaterialCandidateDecision2d;
use amigo_render_api::{LightSource2dCommon, RenderAssetSource, RenderLightMap2dSource};
use amigo_render_npr::{NprBackgroundCommand, NprDrawCommand, NprMeshDrawCommand, NprRenderInput};

#[derive(Clone, Copy)]
pub(super) struct WorldRenderContext<'a> {
    pub scene_view: &'a amigo_render_api::RenderSceneView,
    pub assets: &'a dyn RenderAssetSource,
    pub renderables: &'a [Renderable2dItem],
    pub light_sources: &'a [LightSource2dCommon],
    pub lightmaps: &'a [RenderLightMap2dSource],
    pub meshes: &'a [MeshDrawCommand],
    pub materials: &'a [MaterialDrawCommand],
    pub text3d: Option<&'a [Text3dDrawCommand]>,
    pub npr_meshes: &'a [NprMeshDrawCommand],
    pub npr: &'a [NprDrawCommand],
    pub npr_background: Option<NprBackgroundCommand>,
    pub render_layers: &'a [RenderLayer2dCommand],
    pub light_routes: &'a [LightRoute2dCommand],
}

impl<'a> WorldRenderContext<'a> {
    pub(super) fn from_request(request: &'a WgpuFrameRenderRequest<'a>) -> Self {
        Self {
            scene_view: request.scene_view,
            assets: request.assets,
            renderables: request.world_2d.renderables,
            light_sources: request.world_2d.light_sources,
            lightmaps: request.world_2d.lightmaps,
            meshes: request.world_3d.meshes,
            materials: request.world_3d.materials,
            text3d: request.world_3d.text3d,
            npr_meshes: request.world_3d.extensions.npr_meshes(),
            npr: request.world_3d.extensions.npr(),
            npr_background: request.world_3d.extensions.npr_background(),
            render_layers: request.world_2d.render_layers,
            light_routes: request.world_2d.light_routes,
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn renderable_adapter_context<'a>(
    renderer: &'a mut WgpuSceneRenderer,
    texture_batches: &'a mut Vec<TextureBatch>,
    color_batches: &'a mut Vec<ColorBatch>,
    target: &'a WgpuOffscreenTarget,
    assets: &'a dyn RenderAssetSource,
    viewport: &'a Viewport,
    layer_camera: Transform2,
    layer_opacity: f32,
    transform: Transform2,
    material_candidates: &'a mut Vec<WgpuMaterialCandidate2d>,
    material_decisions: &'a mut Vec<MaterialCandidateDecision2d>,
    included_layered_image_parts: Option<&'a BTreeSet<String>>,
    excluded_layered_image_parts: Option<&'a BTreeSet<String>>,
    include_base_layered_image: bool,
    particle_lights: &'a [ParticleRenderLight],
    lightmap_samplers: &'a [LightMap2dSampler],
    light_sources: &'a [LightSource2dCommon],
    light_routes: &'a [LightRoute2dCommand],
) -> crate::WgpuRenderable2dAdapterContext<'a> {
    crate::WgpuRenderable2dAdapterContext {
        renderer,
        texture_batches,
        color_batches,
        device: &target.device,
        queue: &target.queue,
        assets,
        viewport,
        layer_camera,
        layer_opacity,
        transform,
        material_candidates,
        material_decisions,
        included_layered_image_parts,
        excluded_layered_image_parts,
        include_base_layered_image,
        particle_lights,
        lightmap_samplers,
        light_sources,
        light_routes,
    }
}

#[allow(clippy::too_many_arguments)]
fn render_renderable_2d_item(
    renderer: &mut WgpuSceneRenderer,
    target: &WgpuOffscreenTarget,
    ctx: WorldRenderContext<'_>,
    selection: &WorldRenderSelection<'_>,
    viewport: &Viewport,
    render_layer_lookup: &BTreeMap<String, RenderLayer2dCommand>,
    renderable_adapters: &crate::WgpuRenderable2dAdapterRegistry,
    item: &Renderable2dItem,
    layer_camera: Transform2,
    texture_batches: &mut Vec<TextureBatch>,
    color_batches: &mut Vec<ColorBatch>,
    particle_lights: &[ParticleRenderLight],
    lightmap_samplers: &[LightMap2dSampler],
    light_sources: &[LightSource2dCommon],
    material_candidates: &mut Vec<WgpuMaterialCandidate2d>,
    material_decisions: &mut Vec<MaterialCandidateDecision2d>,
) {
    let layer_opacity = render_layer_opacity(item.render_layer(), render_layer_lookup);
    let included_parts = selection
        .layered_image_part_filter
        .included_parts(item.object_id());
    let mut adapter_ctx = renderable_adapter_context(
        renderer,
        texture_batches,
        color_batches,
        target,
        ctx.assets,
        viewport,
        layer_camera,
        layer_opacity,
        item.primitive.transform(),
        material_candidates,
        material_decisions,
        included_parts,
        selection
            .layered_image_part_filter
            .excluded_parts(item.object_id()),
        included_parts.is_none(),
        particle_lights,
        lightmap_samplers,
        light_sources,
        ctx.light_routes,
    );
    let _ = renderable_adapters.append_batches(&mut adapter_ctx, item);
}

fn camera2d_for_render_layer(
    base_camera: Transform2,
    render_layer: &str,
    render_layers: &BTreeMap<String, RenderLayer2dCommand>,
) -> Transform2 {
    let Some(layer) = render_layers.get(render_layer) else {
        return base_camera;
    };

    if layer.depth.is_overlay() {
        return base_camera;
    }

    let motion_scale = amigo_2d_spatial::z_depth_to_camera_motion_scale(layer.depth.z_depth);
    Transform2 {
        translation: Vec2::new(
            base_camera.translation.x * motion_scale,
            base_camera.translation.y * motion_scale,
        ),
        rotation_radians: base_camera.rotation_radians,
        scale: base_camera.scale,
    }
}

pub(super) fn execute_world_to_offscreen(
    renderer: &mut WgpuSceneRenderer,
    target: &mut WgpuOffscreenTarget,
    ctx: WorldRenderContext<'_>,
    selection: WorldRenderSelection<'_>,
    ui_primitives: &[UiDrawPrimitive],
) -> AmigoResult<()> {
    let viewport = Viewport::from_offscreen(target);
    renderer.npr_stroke_history.begin_frame();
    let mut color_batches = Vec::new();
    let mut texture_batches = Vec::new();
    let mut ui_texture_batches = Vec::new();
    if let Some(style) = ctx.npr_meshes.first().map(|command| command.style) {
        let color = ColorRgba::new(
            style.background[0],
            style.background[1],
            style.background[2],
            style.background[3],
        );
        let vertices = color_batch_vertices(&mut color_batches, ParticleBlendMode2d::Alpha);
        push_quad(
            vertices,
            Vec2::new(-1.0, -1.0),
            Vec2::new(1.0, -1.0),
            Vec2::new(1.0, 1.0),
            Vec2::new(-1.0, 1.0),
            color,
        );
    }
    let camera2d = resolve_camera2d_transform(ctx.scene_view);
    let particle_lights = particle_render_lights_from_renderables(ctx.renderables);
    let render_layer_lookup = render_layer_lookup(ctx.render_layers);
    let lightmap_samplers =
        renderer.lightmap_2d_samplers(ctx.assets, &viewport, ctx.renderables, ctx.lightmaps);
    let mut world2d_items = ctx.renderables.iter().collect::<Vec<_>>();
    world2d_items.retain(|item| {
        selection.layer_filter.allows(item.render_layer())
            && selection.object_filter.allows(item.object_id())
    });
    let renderable_adapters = crate::default_renderable_2d_adapter_registry();
    world2d_items.sort_by_key(|item| world2d_sort_key(item, &render_layer_lookup));
    let mut material_candidates: Vec<WgpuMaterialCandidate2d> = Vec::new();
    let mut material_decisions: Vec<MaterialCandidateDecision2d> = Vec::new();

    for item in world2d_items {
        let layer_camera =
            camera2d_for_render_layer(camera2d, item.render_layer(), &render_layer_lookup);
        render_renderable_2d_item(
            renderer,
            target,
            ctx,
            &selection,
            &viewport,
            &render_layer_lookup,
            renderable_adapters,
            item,
            layer_camera,
            &mut texture_batches,
            &mut color_batches,
            &particle_lights,
            &lightmap_samplers,
            ctx.light_sources,
            &mut material_candidates,
            &mut material_decisions,
        );
    }

    let camera = resolve_camera_transform(ctx.scene_view);
    renderer.npr_stroke_history.observe_camera(camera);
    let camera_settings = ctx.scene_view.camera_3d_settings();
    let light_settings = ctx.scene_view.light_3d_settings();
    let material_lookup = material_lookup_from_commands(ctx.materials);
    let mut projected_triangles = Vec::new();

    if selection.layer_filter.allows_layerless() && !ctx.meshes.is_empty() {
        for command in ctx.meshes {
            let transform =
                resolve_transform3(ctx.scene_view, &command.entity_name, command.mesh.transform);
            let material = material_lookup.get(&command.entity_name).copied();
            let color = material
                .map(|material| material.albedo)
                .unwrap_or_else(|| mesh_color(command.mesh.mesh_asset.as_str()));
            let render_order = material.map(|material| material.render_order).unwrap_or(0);
            append_mesh_triangles(
                &mut projected_triangles,
                &viewport,
                camera,
                camera_settings,
                light_settings,
                transform,
                command.mesh.geometry.as_deref(),
                color,
                render_order,
            );
        }
    }

    if selection.layer_filter.allows_layerless() && !ctx.npr_meshes.is_empty() {
        for command in ctx.npr_meshes {
            let transform = resolve_transform3(
                ctx.scene_view,
                &command.mesh.entity_name,
                command.mesh.mesh.transform,
            );
            append_npr_mesh_triangles(
                &mut projected_triangles,
                &viewport,
                camera,
                camera_settings,
                transform,
                command.mesh.entity_id,
                command.mesh.mesh.geometry.as_deref(),
                command.style,
                &mut renderer.npr_stroke_history,
            );
        }
    }

    projected_triangles.sort_by(|left, right| {
        left.render_order.cmp(&right.render_order).then_with(|| {
            right
                .depth
                .partial_cmp(&left.depth)
                .unwrap_or(Ordering::Equal)
        })
    });

    // Establish surface visibility before drawing translucent graphite. Strokes
    // test this depth but must not occlude one another through empty coverage.
    for triangle in &projected_triangles {
        let vertices = world_depth_vertices(&mut color_batches, false, true);
        if triangle.color.a > 0.0 {
            for (point, depth) in triangle.points.into_iter().zip(triangle.depths) {
                let mut vertex = ColorVertex::new(point, triangle.color);
                vertex.depth = 0.001 / depth;
                vertices.push(vertex);
            }
        }
    }
    let mut hatch_segments = Vec::new();
    for triangle in &projected_triangles {
        if let Some(hatch) = triangle.hatch {
            collect_npr_triangle_hatching(&mut hatch_segments, &viewport, triangle.points, hatch);
        }
    }
    if !hatch_segments.is_empty() {
        let hatch_vertices = world_depth_vertices(&mut color_batches, true, false);
        push_npr_hatch_segments(hatch_vertices, &viewport, &mut hatch_segments);
    }
    for triangle in projected_triangles {
        if let Some(ink) = triangle.ink {
            for (edge, style, depths) in [
                (
                    [triangle.points[0], triangle.points[1]],
                    ink.edges[0],
                    [triangle.depths[0], triangle.depths[1]],
                ),
                (
                    [triangle.points[1], triangle.points[2]],
                    ink.edges[1],
                    [triangle.depths[1], triangle.depths[2]],
                ),
                (
                    [triangle.points[2], triangle.points[0]],
                    ink.edges[2],
                    [triangle.depths[2], triangle.depths[0]],
                ),
            ] {
                if let Some(mut style) = style {
                    style.depths = depths;
                    let ink_vertices =
                        world_depth_vertices(&mut color_batches, style.pencil_grain > 0.0, false);
                    push_npr_ink_edge(ink_vertices, &viewport, edge, style);
                }
            }
        }
    }

    if let Some(text3d) = ctx
        .text3d
        .filter(|text3d| selection.layer_filter.allows_layerless() && !text3d.is_empty())
    {
        for command in text3d {
            let transform =
                resolve_transform3(ctx.scene_view, &command.entity_name, command.text.transform);
            const USE_TEXTURED_3D_TEXT: bool = false;
            if USE_TEXTURED_3D_TEXT
                && renderer.append_text3d_ttf_font_texture_batch(
                    &mut ui_texture_batches,
                    &target.device,
                    &target.queue,
                    ctx.assets,
                    &viewport,
                    camera,
                    &command.text.font,
                    &command.text.content,
                    transform,
                    command.text.size,
                    ColorRgba::new(0.94, 0.98, 1.0, 1.0),
                )
            {
                continue;
            }
            let vertices = color_batch_vertices(&mut color_batches, ParticleBlendMode2d::Alpha);
            append_text_3d_vertices(
                vertices,
                &viewport,
                camera,
                &command.text.content,
                transform,
                command.text.size,
                ColorRgba::new(0.94, 0.98, 1.0, 1.0),
            );
        }
    }

    let mut ui_color_primitives = Vec::new();
    if selection.layer_filter.allows_layerless() && !ui_primitives.is_empty() {
        ui_color_primitives.reserve(ui_primitives.len());
        for primitive in ui_primitives {
            if let UiDrawPrimitive::Text {
                rect,
                content,
                color,
                font_size,
                font: Some(font),
                anchor,
                word_wrap,
                fit_to_width,
            } = primitive
            {
                if renderer.append_ui_ttf_font_texture_batch(
                    &mut ui_texture_batches,
                    &target.device,
                    &target.queue,
                    ctx.assets,
                    &viewport,
                    font,
                    content,
                    *rect,
                    *font_size,
                    *color,
                    *anchor,
                    *word_wrap,
                    *fit_to_width,
                ) {
                    continue;
                }

                if renderer.append_ui_bitmap_font_texture_batch(
                    &mut ui_texture_batches,
                    &target.device,
                    &target.queue,
                    ctx.assets,
                    &viewport,
                    font,
                    content,
                    *rect,
                    *font_size,
                    *color,
                    *anchor,
                    *word_wrap,
                    *fit_to_width,
                ) {
                    continue;
                }
            }
            ui_color_primitives.push(primitive.clone());
        }
    }

    {
        let vertices = color_batch_vertices(&mut color_batches, ParticleBlendMode2d::Alpha);
        append_ui_overlay_vertices(vertices, &viewport, &ui_color_primitives);
    }

    renderer.render_offscreen_batches(
        target,
        selection.pass_load.to_load_op(),
        &texture_batches,
        &color_batches,
        &ui_texture_batches,
    )?;

    // A blank NPR scene still owns its paper background. Do not make the
    // background contingent on geometry contributions: the Asset Browser may
    // intentionally leave the scene empty until the user adds a model.
    if !ctx.npr.is_empty() || ctx.npr_background.is_some() {
        renderer.npr.render(target, ctx.npr, ctx.npr_background)?;
    }
    if material_candidates.is_empty() {
        return Ok(());
    }

    super::refractive_material::execute_refractive_material_2d(
        renderer,
        target,
        ctx.assets,
        &viewport,
        &material_candidates,
        &material_decisions,
    )
}

fn world_depth_vertices(
    batches: &mut Vec<ColorBatch>,
    pencil: bool,
    depth_write: bool,
) -> &mut Vec<ColorVertex> {
    if batches
        .last()
        .is_none_or(|b| !b.world_depth || b.pencil != pencil || b.depth_write != depth_write)
    {
        batches.push(ColorBatch {
            world_depth: true,
            depth_write,
            pencil,
            blend_mode: ParticleBlendMode2d::Alpha,
            vertices: Vec::new(),
        });
    }
    &mut batches.last_mut().unwrap().vertices
}

fn render_layer_opacity(
    render_layer: &str,
    render_layers: &BTreeMap<String, RenderLayer2dCommand>,
) -> f32 {
    render_layers
        .get(render_layer)
        .map(|layer| if layer.visible { layer.opacity } else { 0.0 })
        .unwrap_or(1.0)
        .clamp(0.0, 1.0)
}

impl WgpuSceneRenderer {
    pub(super) fn render_offscreen_batches(
        &self,
        target: &mut WgpuOffscreenTarget,
        load_op: wgpu::LoadOp<wgpu::Color>,
        texture_batches: &[TextureBatch],
        color_batches: &[ColorBatch],
        ui_texture_batches: &[TextureBatch],
    ) -> AmigoResult<()> {
        let texture_batches = texture_batches
            .iter()
            .filter(|batch| !batch.vertices.is_empty())
            .collect::<Vec<_>>();
        let color_batches = color_batches
            .iter()
            .filter(|batch| !batch.vertices.is_empty())
            .collect::<Vec<_>>();
        let ui_texture_batches = ui_texture_batches
            .iter()
            .filter(|batch| !batch.vertices.is_empty())
            .collect::<Vec<_>>();

        let mut encoder = target
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("amigo-offscreen-render-encoder"),
            });

        // Preserve painter ordering across materials without allocating one GPU
        // resource for every fill/stroke transition in a triangulated model.
        let color_vertices: Vec<_> = color_batches
            .iter()
            .flat_map(|batch| batch.vertices.iter().copied())
            .collect();
        let color_vertex_buffer = (!color_vertices.is_empty()).then(|| {
            target
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("amigo-offscreen-color-vertices"),
                    contents: vertices_as_bytes(&color_vertices),
                    usage: wgpu::BufferUsages::VERTEX,
                })
        });
        let texture_vertex_buffers = texture_batches
            .iter()
            .map(|batch| {
                target
                    .device
                    .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some("amigo-offscreen-texture-vertices"),
                        contents: texture_vertices_as_bytes(&batch.vertices),
                        usage: wgpu::BufferUsages::VERTEX,
                    })
            })
            .collect::<Vec<_>>();
        let ui_texture_vertex_buffers = ui_texture_batches
            .iter()
            .map(|batch| {
                target
                    .device
                    .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some("amigo-offscreen-ui-texture-vertices"),
                        contents: texture_vertices_as_bytes(&batch.vertices),
                        usage: wgpu::BufferUsages::VERTEX,
                    })
            })
            .collect::<Vec<_>>();

        let first_world = color_batches
            .iter()
            .position(|b| b.world_depth)
            .unwrap_or(color_batches.len());
        let after_world = color_batches
            .iter()
            .rposition(|b| b.world_depth)
            .map_or(first_world, |i| i + 1);
        debug_assert!(
            color_batches[first_world..after_world]
                .iter()
                .all(|b| b.world_depth)
        );
        let phases = [
            0..first_world,
            first_world..after_world,
            after_world..color_batches.len(),
        ];
        let mut first_vertex = 0;
        for (phase, range) in phases.into_iter().enumerate() {
            if phase == 1 && range.is_empty() {
                continue;
            }
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(match phase {
                    0 => "amigo-offscreen-background-pass",
                    1 => "amigo-offscreen-world-depth-pass",
                    _ => "amigo-offscreen-overlay-pass",
                }),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target.view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: if phase == 0 {
                            load_op
                        } else {
                            wgpu::LoadOp::Load
                        },
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: (phase == 1).then(|| {
                    wgpu::RenderPassDepthStencilAttachment {
                        view: &target.depth_view,
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(0.0),
                            store: wgpu::StoreOp::Store,
                        }),
                        stencil_ops: None,
                    }
                }),
                occlusion_query_set: None,
                timestamp_writes: None,
                multiview_mask: None,
            });

            for (index, batch) in texture_batches.iter().enumerate().filter(|_| phase == 0) {
                pass.set_pipeline(self.texture_pipeline_for(batch.blend_mode));
                pass.set_bind_group(0, &batch.bind_group, &[]);
                pass.set_vertex_buffer(0, texture_vertex_buffers[index].slice(..));
                pass.draw(0..batch.vertices.len() as u32, 0..1);
            }

            if let Some(buffer) = &color_vertex_buffer {
                pass.set_vertex_buffer(0, buffer.slice(..));
            }
            for batch in &color_batches[range] {
                if batch.world_depth {
                    pass.set_pipeline(self.pipeline(match (batch.pencil, batch.depth_write) {
                        (false, true) => "core.world-depth.color",
                        (true, true) => "core.world-depth.pencil",
                        (false, false) => "core.world-depth.color-read",
                        (true, false) => "core.world-depth.pencil-read",
                    }));
                } else {
                    pass.set_pipeline(self.color_pipeline_for(batch.blend_mode));
                }
                let end_vertex = first_vertex + batch.vertices.len() as u32;
                pass.draw(first_vertex..end_vertex, 0..1);
                first_vertex = end_vertex;
            }

            for (index, batch) in ui_texture_batches.iter().enumerate().filter(|_| phase == 2) {
                pass.set_pipeline(self.texture_pipeline_for(batch.blend_mode));
                pass.set_bind_group(0, &batch.bind_group, &[]);
                pass.set_vertex_buffer(0, ui_texture_vertex_buffers[index].slice(..));
                pass.draw(0..batch.vertices.len() as u32, 0..1);
            }
        }

        target.queue.submit(Some(encoder.finish()));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn world_depth_resolves_crossings_preserves_graphite_overlap_and_ui() {
        use super::*;
        let mut target = crate::WgpuRenderBackend::default()
            .initialize_offscreen(64, 64)
            .unwrap();
        let renderer = WgpuSceneRenderer::new_for_offscreen(&target);
        let quad = |color: ColorRgba, left_depth: f32, right_depth: f32| {
            [
                (-1.0, -1.0),
                (1.0, -1.0),
                (1.0, 1.0),
                (-1.0, -1.0),
                (1.0, 1.0),
                (-1.0, 1.0),
            ]
            .map(|(x, y)| {
                let mut vertex = ColorVertex::new(Vec2::new(x, y), color);
                vertex.depth = if x < 0.0 { left_depth } else { right_depth };
                vertex
            })
        };
        let render = |target: &mut WgpuOffscreenTarget, batches: &[ColorBatch]| {
            renderer
                .render_offscreen_batches(
                    target,
                    wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    &[],
                    batches,
                    &[],
                )
                .unwrap();
            target.read_rgba8_blocking().unwrap()
        };
        let pixel = |image: &[u8], x: usize| -> [u8; 3] {
            image[(32 * 64 + x) * 4..(32 * 64 + x) * 4 + 3]
                .try_into()
                .unwrap()
        };
        let mut batches = Vec::new();
        let surfaces = world_depth_vertices(&mut batches, false, true);
        surfaces.extend(quad(ColorRgba::new(1.0, 0.0, 0.0, 1.0), 0.1, 0.9));
        surfaces.extend(quad(ColorRgba::new(0.0, 1.0, 0.0, 1.0), 0.5, 0.5));
        let pixels = render(&mut target, &batches);
        assert_eq!(
            pixel(&pixels, 16),
            [0, 255, 0],
            "left crossing must show green"
        );
        assert_eq!(
            pixel(&pixels, 48),
            [255, 0, 0],
            "right crossing must show red despite draw order"
        );

        batches.clear();
        world_depth_vertices(&mut batches, false, true).extend(quad(
            ColorRgba::new(0.0, 0.0, 0.0, 1.0),
            0.2,
            0.2,
        ));
        let strokes = world_depth_vertices(&mut batches, false, false);
        strokes.extend(quad(ColorRgba::new(1.0, 0.0, 0.0, 0.5), 0.8, 0.8));
        strokes.extend(quad(ColorRgba::new(0.0, 1.0, 0.0, 0.5), 0.7, 0.7));
        let pixels = render(&mut target, &batches);
        let [red, green, _] = pixel(&pixels, 32);
        assert!(
            red > 100 && green > red,
            "strokes must blend without writing depth: {red}, {green}"
        );

        color_batch_vertices(&mut batches, ParticleBlendMode2d::Alpha).extend(quad(
            ColorRgba::new(0.0, 0.0, 1.0, 1.0),
            0.0,
            0.0,
        ));
        let pixels = render(&mut target, &batches);
        assert_eq!(
            pixel(&pixels, 32),
            [0, 0, 255],
            "UI must render without world depth"
        );
        // Loading and pure UI frames also work after a frame using world depth.
        let pixels = render(&mut target, &batches[batches.len() - 1..]);
        assert_eq!(pixel(&pixels, 32), [0, 0, 255]);
    }
}
