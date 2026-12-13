//! WGPU-based renderer and overlay implementation.
//! This crate owns GPU setup, scene rendering, and the immediate UI overlay used by tooling and diagnostics.
#![deny(unsafe_op_in_unsafe_fn)]
#![warn(clippy::undocumented_unsafe_blocks)]

/// GPU backend bootstrap, surfaces, and platform-facing WGPU helpers.
mod backend;
mod frame_packet;
mod plugin_pass;
mod renderable_adapter;
mod renderable_adapters;
/// Frame extraction and scene rendering code built on top of WGPU.
mod renderer;
/// Immediate overlay model, layout, and drawing primitives for tools.
mod ui_overlay;
mod world_pass_extension;

pub use amigo_render_api::{RenderSpace2d, Renderable2dItem};
pub use backend::WgpuRenderBackend;
pub use backend::WgpuRenderPlugin;
#[cfg(windows)]
pub use backend::WgpuSharedTextures;
pub use backend::{WgpuHeadlessContext, WgpuOffscreenTarget, WgpuSurfaceState};
pub use backend::{WgpuReadbackFrame, WgpuReadbackPool};
pub use frame_packet::{WgpuRenderFramePacket, WgpuVisualSourceFlags2d};
pub use plugin_pass::*;
pub(crate) use renderable_adapter::*;
pub(crate) use renderable_adapters::*;
pub use renderer::{
    ColorBatch, ColorVertex, ProjectedPoint, ProjectedTriangle, Viewport, WgpuTriangleDecoration,
    append_mesh_triangles, cross, dot, force_opaque, normalize, project_point_with_camera,
    projected_triangle_is_sane, sub, transform_point_3d, triangle_center,
};
pub use renderer::{
    WgpuEmergencyOverlayLevel, WgpuEmergencyOverlayLine, WgpuFrameRenderRequest,
    WgpuFrameRenderTarget, WgpuGameViewportPlacement, WgpuSceneRenderer, WgpuSurfaceRect,
    WgpuWorld2dRenderInput, WgpuWorld3dRenderInput,
};
pub use ui_overlay::{
    UiDrawPrimitive, UiLayoutNode, UiOverlayCurvePoint, UiOverlayDocument, UiOverlayLayer,
    UiOverlayNode, UiOverlayNodeKind, UiOverlayStyle, UiOverlayTab, UiOverlayTextGlow,
    UiOverlayTextOutline, UiOverlayTextShadow, UiOverlayViewport, UiOverlayViewportScaling, UiRect,
    UiTextAnchor, UiViewportSize, build_ui_layout_tree, build_ui_overlay_primitives,
    tab_view_tab_from_mouse,
};
pub use world_pass_extension::{
    WgpuWorldOverlayContext, WgpuWorldPassExtension, WgpuWorldStrokeContext,
    WgpuWorldTriangleContext,
};
