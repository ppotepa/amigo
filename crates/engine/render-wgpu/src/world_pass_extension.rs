//! Extension point for the 3D world pass.
//!
//! A [`WgpuWorldPassExtension`] is registered on a [`WgpuSceneRenderer`] from
//! outside this crate. It reads its own typed contributions from the frame's
//! [`RenderPacketExtensions`], so the renderer core carries no knowledge of the
//! extension's command types.

use amigo_core::AmigoResult;
use amigo_math::{ColorRgba, Transform3};
use amigo_render_api::{Camera3dRenderSettings, RenderPacketExtensions, RenderSceneView};

use crate::WgpuOffscreenTarget;
use crate::renderer::{ColorBatch, ColorVertex, ProjectedTriangle, Viewport};

/// Inputs for [`WgpuWorldPassExtension::append_world_triangles`].
pub struct WgpuWorldTriangleContext<'a> {
    pub extensions: &'a RenderPacketExtensions,
    pub scene_view: &'a RenderSceneView,
    pub viewport: &'a Viewport,
    pub camera: Transform3,
    pub camera_settings: Camera3dRenderSettings,
    /// False when the active layer filter excludes layerless 3D content.
    pub allows_layerless: bool,
    /// Triangles shared with the core 3D meshes; they are depth-sorted together.
    pub triangles: &'a mut Vec<ProjectedTriangle>,
}

impl WgpuWorldTriangleContext<'_> {
    pub fn resolve_transform3(
        &self,
        entity_name: &str,
        default_transform: Transform3,
    ) -> Transform3 {
        self.scene_view
            .transform3_of(entity_name)
            .unwrap_or(default_transform)
    }
}

/// Inputs for [`WgpuWorldPassExtension::append_world_strokes`].
pub struct WgpuWorldStrokeContext<'a> {
    pub viewport: &'a Viewport,
    /// All projected triangles of the frame in final draw order.
    pub triangles: &'a [ProjectedTriangle],
    pub color_batches: &'a mut Vec<ColorBatch>,
}

impl WgpuWorldStrokeContext<'_> {
    /// Vertices of the trailing world-depth batch with the requested flags,
    /// opening a new batch when the last one does not match.
    pub fn world_depth_vertices(
        &mut self,
        pencil: bool,
        depth_write: bool,
    ) -> &mut Vec<ColorVertex> {
        crate::renderer::world_depth_vertices(self.color_batches, pencil, depth_write)
    }
}

/// Inputs for [`WgpuWorldPassExtension::render_after_world`].
pub struct WgpuWorldOverlayContext<'a> {
    pub extensions: &'a RenderPacketExtensions,
    pub target: &'a mut WgpuOffscreenTarget,
}

/// A renderer-external participant of the 3D world pass. Every hook has a no-op
/// default so an extension implements only the stages it uses.
pub trait WgpuWorldPassExtension: Send + Sync {
    /// Unique id, also used to own [`crate::WgpuTriangleDecoration`] values.
    fn id(&self) -> &'static str;

    /// Called once at the start of every world render.
    fn begin_frame(&mut self) {}

    /// Solid colour drawn before any 2D content, when the extension owns one.
    fn background_color(&self, _extensions: &RenderPacketExtensions) -> Option<ColorRgba> {
        None
    }

    /// Adds projected triangles to the frame's shared triangle list.
    fn append_world_triangles(&mut self, _ctx: &mut WgpuWorldTriangleContext<'_>) {}

    /// Emits world-depth stroke geometry after surface triangles are laid down.
    fn append_world_strokes(&mut self, _ctx: &mut WgpuWorldStrokeContext<'_>) {}

    /// Draws directly on the target after the core batches were submitted.
    fn render_after_world(&mut self, _ctx: &mut WgpuWorldOverlayContext<'_>) -> AmigoResult<()> {
        Ok(())
    }
}
