use amigo_core::AmigoResult;
use amigo_render_api::RenderPacketExtensions;
use amigo_render_npr::NprRenderInput;
use amigo_render_wgpu::{
    WgpuWorldOverlayContext, WgpuWorldPassExtension, WgpuWorldStrokeContext,
    WgpuWorldTriangleContext,
};

use crate::mesh::{NprTriangleDecoration, append_npr_mesh_triangles};
use crate::npr::WgpuNprRenderer;
use crate::npr::world_pass::{
    ProjectedHatchSegment, collect_npr_triangle_hatching, push_npr_hatch_segments,
    push_npr_ink_edge,
};
use crate::prelude::*;
use crate::strokes::NprStrokeHistory;

pub(crate) const WORLD_PASS_ID: &str = "amigo.render-wgpu-npr.world-pass";

/// The NPR contribution to the 3D world pass: model-space NPR meshes become
/// projected triangles with hand-drawn hatching and ink, and declared NPR draw
/// packets are executed after the core batches.
pub struct WgpuNprWorldPass {
    renderer: WgpuNprRenderer,
    stroke_history: NprStrokeHistory,
    decorations: Vec<NprTriangleDecoration>,
}

impl WgpuNprWorldPass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        Self {
            renderer: WgpuNprRenderer::new(device, format),
            stroke_history: NprStrokeHistory::default(),
            decorations: Vec::new(),
        }
    }
}

impl WgpuWorldPassExtension for WgpuNprWorldPass {
    fn id(&self) -> &'static str {
        WORLD_PASS_ID
    }

    fn begin_frame(&mut self) {
        self.stroke_history.begin_frame();
        self.decorations.clear();
    }

    fn background_color(&self, extensions: &RenderPacketExtensions) -> Option<ColorRgba> {
        extensions.npr_meshes().first().map(|command| {
            let background = command.style.background;
            ColorRgba::new(background[0], background[1], background[2], background[3])
        })
    }

    fn append_world_triangles(&mut self, ctx: &mut WgpuWorldTriangleContext<'_>) {
        self.stroke_history.observe_camera(ctx.camera);
        if !ctx.allows_layerless {
            return;
        }
        for command in ctx.extensions.npr_meshes() {
            let transform =
                ctx.resolve_transform3(&command.mesh.entity_name, command.mesh.mesh.transform);
            append_npr_mesh_triangles(
                ctx.triangles,
                &mut self.decorations,
                ctx.viewport,
                ctx.camera,
                ctx.camera_settings,
                transform,
                command.mesh.entity_id,
                command.mesh.mesh.geometry.as_deref(),
                command.style,
                &mut self.stroke_history,
            );
        }
    }

    fn append_world_strokes(&mut self, ctx: &mut WgpuWorldStrokeContext<'_>) {
        let decoration_of = |triangle: &ProjectedTriangle| {
            triangle
                .decoration
                .filter(|decoration| decoration.owner == WORLD_PASS_ID)
                .and_then(|decoration| self.decorations.get(decoration.slot as usize))
        };
        let viewport = ctx.viewport;
        let mut hatch_segments: Vec<ProjectedHatchSegment> = Vec::new();
        for triangle in ctx.triangles {
            if let Some(hatch) = decoration_of(triangle).and_then(|d| d.hatch) {
                collect_npr_triangle_hatching(
                    &mut hatch_segments,
                    viewport,
                    triangle.points,
                    hatch,
                );
            }
        }
        if !hatch_segments.is_empty() {
            let hatch_vertices = ctx.world_depth_vertices(true, false);
            push_npr_hatch_segments(hatch_vertices, viewport, &mut hatch_segments);
        }
        for triangle in ctx.triangles {
            let Some(decoration) = decoration_of(triangle) else {
                continue;
            };
            let ink = decoration.ink;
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
                    let ink_vertices = ctx.world_depth_vertices(style.pencil_grain > 0.0, false);
                    push_npr_ink_edge(ink_vertices, viewport, edge, style);
                }
            }
        }
    }

    fn render_after_world(&mut self, ctx: &mut WgpuWorldOverlayContext<'_>) -> AmigoResult<()> {
        // A blank NPR scene still owns its paper background. Do not make the
        // background contingent on geometry contributions: the Asset Browser may
        // intentionally leave the scene empty until the user adds a model.
        let commands = ctx.extensions.npr();
        let background = ctx.extensions.npr_background();
        if commands.is_empty() && background.is_none() {
            return Ok(());
        }
        self.renderer.render(ctx.target, commands, background)
    }
}
