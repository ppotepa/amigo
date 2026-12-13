use amigo_core::AmigoResult;
use amigo_math::ColorRgba;
use amigo_render_api::PostFxRenderDescriptor;

use crate::{WgpuOffscreenTarget, renderer::service::WgpuSceneRenderer};

pub(super) struct DescriptorVisualSourceViews {
    pub(super) normal: Option<wgpu::TextureView>,
    pub(super) wetness: Option<wgpu::TextureView>,
    pub(super) highlight: Option<wgpu::TextureView>,
    pub(super) emissive: Option<wgpu::TextureView>,
}

pub(super) fn descriptor_visual_source_views(
    renderer: &WgpuSceneRenderer,
    descriptor: &PostFxRenderDescriptor,
) -> DescriptorVisualSourceViews {
    let wants = |input| descriptor.required_inputs.contains(&input);
    DescriptorVisualSourceViews {
        normal: wants(amigo_render_api::PostFxRenderInput::SceneNormal)
            .then(|| {
                renderer
                    .visual_source_targets_2d
                    .scene_normal
                    .as_ref()
                    .map(|target| target.view.clone())
            })
            .flatten(),
        wetness: wants(amigo_render_api::PostFxRenderInput::SceneWetness)
            .then(|| {
                renderer
                    .visual_source_targets_2d
                    .scene_wetness
                    .as_ref()
                    .map(|target| target.view.clone())
            })
            .flatten(),
        highlight: wants(amigo_render_api::PostFxRenderInput::SceneHighlight)
            .then(|| {
                renderer
                    .visual_source_targets_2d
                    .scene_highlight
                    .as_ref()
                    .map(|target| target.view.clone())
            })
            .flatten(),
        emissive: wants(amigo_render_api::PostFxRenderInput::SceneEmissive)
            .then(|| {
                renderer
                    .visual_source_targets_2d
                    .scene_emissive
                    .as_ref()
                    .map(|target| target.view.clone())
            })
            .flatten(),
    }
}

pub(super) fn composite_descriptor_visual_source_response(
    renderer: &mut WgpuSceneRenderer,
    descriptor: &PostFxRenderDescriptor,
    output: &mut WgpuOffscreenTarget,
    strength: f32,
) -> AmigoResult<()> {
    if descriptor.output != amigo_render_api::PostFxRenderOutput::CompositeVisualSourceResponse {
        return Ok(());
    }
    composite_camera_visual_source_response(renderer, output, strength)
}

fn composite_camera_visual_source_response(
    renderer: &mut WgpuSceneRenderer,
    output: &mut WgpuOffscreenTarget,
    strength: f32,
) -> AmigoResult<()> {
    // Temporary bridge only. CameraOptics, FilmEmulsion and RainGlass sample
    // visual source buffers directly; this keeps older neutral paths visible
    // without becoming the primary optical response.
    let strength = strength.clamp(0.0, 0.12);
    if strength <= 0.0 {
        return Ok(());
    }
    let highlight_view = renderer
        .visual_source_targets_2d
        .scene_highlight
        .as_ref()
        .map(|target| target.view.clone());
    if let Some(view) = highlight_view {
        renderer.composite_tinted_offscreen_over_offscreen(
            output,
            &view,
            ColorRgba::new(strength, strength * 0.85, strength * 0.45, strength),
        )?;
    }
    let emissive_view = renderer
        .visual_source_targets_2d
        .scene_emissive
        .as_ref()
        .map(|target| target.view.clone());
    if let Some(view) = emissive_view {
        renderer.composite_tinted_offscreen_over_offscreen(
            output,
            &view,
            ColorRgba::new(strength * 0.85, strength * 0.48, strength * 0.24, strength),
        )?;
    }
    Ok(())
}
