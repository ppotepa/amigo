//! Scene renderer construction for hosts. The engine renderer knows no concrete
//! world pass extensions; this is the one place that registers the bundled ones.

use amigo_core::AmigoResult;
use amigo_render_wgpu::{WgpuOffscreenTarget, WgpuSceneRenderer, WgpuSurfaceState};
#[cfg(feature = "npr")]
use amigo_render_wgpu_npr::WgpuNprWorldPass;

/// Renderer for a window surface with the bundled world pass extensions.
pub fn create_scene_renderer(surface: &WgpuSurfaceState) -> AmigoResult<WgpuSceneRenderer> {
    #[cfg_attr(not(feature = "npr"), allow(unused_mut))]
    let mut renderer = WgpuSceneRenderer::new(surface);
    #[cfg(feature = "npr")]
    renderer.register_world_pass_extension(Box::new(WgpuNprWorldPass::new(
        &surface.device,
        surface.format(),
    )))?;
    Ok(renderer)
}

/// Renderer for an offscreen target with the bundled world pass extensions.
pub fn create_offscreen_scene_renderer(
    target: &WgpuOffscreenTarget,
) -> AmigoResult<WgpuSceneRenderer> {
    #[cfg_attr(not(feature = "npr"), allow(unused_mut))]
    let mut renderer = WgpuSceneRenderer::new_for_offscreen(target);
    #[cfg(feature = "npr")]
    renderer.register_world_pass_extension(Box::new(WgpuNprWorldPass::new(
        &target.device,
        target.format,
    )))?;
    Ok(renderer)
}
