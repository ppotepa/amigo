use amigo_core::{AmigoError, AmigoResult};
use amigo_render_api::{
    PostFx2dId, PostFxHost2dId, PostFxPipelineKind, PostFxRenderDescriptor, PostFxScope2d,
    RenderFeatureId,
};

use crate::{
    WgpuOffscreenTarget,
    renderer::service::{WgpuFrameRenderRequest, WgpuSceneRenderer},
};

use super::{
    WgpuPostFxExecutionContext, WgpuPostFxExecutionContext as Context, WgpuPostFxExecutor,
    WgpuPostFxExecutorRegistry,
    camera_exposure::CameraExposureExecutor,
    camera_optics::CameraOpticsExecutor,
    color_quantize::{ColorQuantizeExecutor, ColorRampExecutor},
    crt::CrtExecutor,
    dirty_bloom::DirtyBloomExecutor,
    downscale::DownscaleExecutor,
    film_emulsion::FilmEmulsionExecutor,
    film_noise::FilmNoiseExecutor,
    focus_blur::FocusBlurExecutor,
    lens_droplets::LensDropletsExecutor,
    rain_glass::RainGlassExecutor,
    scan_output::ScanOutputExecutor,
    shutter_blur::ShutterBlurExecutor,
    wet_reflections::WetReflectionsExecutor,
};

#[allow(clippy::too_many_arguments)]
pub(crate) fn execute_screen_space_post_fx(
    renderer: &mut WgpuSceneRenderer,
    request: &WgpuFrameRenderRequest<'_>,
    host_id: &PostFxHost2dId,
    effect_id: &PostFx2dId,
    scope: &PostFxScope2d,
    pipeline: PostFxPipelineKind,
    feature_id: &RenderFeatureId,
    input_view: &wgpu::TextureView,
    output: &mut WgpuOffscreenTarget,
) -> AmigoResult<()> {
    let supported_scope_and_pipeline = matches!(
        (scope, pipeline),
        (PostFxScope2d::Frame, PostFxPipelineKind::FrameGraph)
            | (
                PostFxScope2d::DrawLayer { .. },
                PostFxPipelineKind::OffscreenDrawLayer
            )
            | (
                PostFxScope2d::SceneObjectPixels { .. },
                PostFxPipelineKind::OffscreenObject
            )
            | (
                PostFxScope2d::GroupSubtree { .. },
                PostFxPipelineKind::OffscreenGroup
            )
            | (
                PostFxScope2d::SourceImage { .. },
                PostFxPipelineKind::CachedImage
            )
            | (
                PostFxScope2d::ImagePart { .. },
                PostFxPipelineKind::CachedImage
            )
    );
    if !supported_scope_and_pipeline {
        return Err(post_fx_scope_pipeline_mismatch_error(
            scope, pipeline, feature_id,
        ));
    }

    let Some(effect) = request
        .post_fx_stacks
        .iter()
        .find(|stack| &stack.host_id == host_id)
        .and_then(|stack| stack.effects.iter().find(|effect| &effect.id == effect_id))
        .map(|instance| instance.effect.clone())
    else {
        return Err(AmigoError::Message(format!(
            "post-fx effect {} from host {} is missing for feature {}",
            effect_id, host_id, feature_id
        )));
    };

    let effect_kind = effect.kind();
    let descriptor = effect.render_descriptor();

    validate_post_fx_descriptor(feature_id, &descriptor, effect_kind)?;

    let ctx = WgpuPostFxExecutionContext {
        request,
        host_id,
        effect_id,
        _feature_id: feature_id,
        descriptor: &descriptor,
        effect,
        input_view,
        output,
    };
    let executor = renderer
        .post_fx_executors
        .executor(ctx.descriptor.executor_id, effect_kind)?;
    executor.execute(renderer, ctx)
}

pub(crate) fn default_wgpu_screen_effect_executors() -> WgpuPostFxExecutorRegistry {
    let mut registry = WgpuPostFxExecutorRegistry::default();
    registry.register(CameraExposureExecutor);
    registry.register(CameraOpticsExecutor);
    registry.register(ColorQuantizeExecutor);
    registry.register(ColorRampExecutor);
    registry.register(CrtExecutor);
    registry.register(DownscaleExecutor);
    registry.register(DirtyBloomExecutor);
    registry.register(FilmEmulsionExecutor);
    registry.register(FilmNoiseExecutor);
    registry.register(FocusBlurExecutor);
    registry.register(LensDropletsExecutor);
    registry.register(RainGlassExecutor);
    registry.register(ScanOutputExecutor);
    registry.register(ShutterBlurExecutor);
    registry.register(WetReflectionsExecutor);
    registry.register(CopyThroughExecutor(
        crate::renderer::service::POST_FX_EXECUTOR_BLUR,
    ));
    registry.register(CopyThroughExecutor(
        crate::renderer::service::POST_FX_EXECUTOR_EMBOSSED_EDGES,
    ));
    validate_wgpu_screen_effect_executors(&registry)
        .expect("default WGPU screen post-fx executors must cover render descriptors");
    registry
}

fn validate_wgpu_screen_effect_executors(registry: &WgpuPostFxExecutorRegistry) -> AmigoResult<()> {
    for entry in PostFxRenderDescriptor::registry() {
        let descriptor = entry.descriptor;
        if descriptor.requires_executor() {
            registry.executor(descriptor.executor_id, entry.kind)?;
        }
    }
    Ok(())
}

fn post_fx_scope_pipeline_mismatch_error(
    scope: &PostFxScope2d,
    pipeline: PostFxPipelineKind,
    feature_id: &RenderFeatureId,
) -> AmigoError {
    AmigoError::Message(format!(
        "post-fx scope/pipeline mismatch for feature {}: scope={:?} pipeline={:?}",
        feature_id, scope, pipeline
    ))
}

fn validate_post_fx_descriptor(
    feature_id: &RenderFeatureId,
    descriptor: &PostFxRenderDescriptor,
    effect_kind: &str,
) -> AmigoResult<()> {
    if descriptor.feature_id != feature_id.as_str() {
        return Err(AmigoError::Message(format!(
            "post-fx descriptor feature mismatch: graph={} descriptor={} effect={}",
            feature_id, descriptor.feature_id, effect_kind
        )));
    }

    Ok(())
}

struct CopyThroughExecutor(&'static str);

impl WgpuPostFxExecutor for CopyThroughExecutor {
    fn executor_id(&self) -> &'static str {
        self.0
    }

    fn execute(&self, renderer: &mut WgpuSceneRenderer, ctx: Context<'_>) -> AmigoResult<()> {
        renderer.copy_offscreen_to_offscreen(ctx.output, ctx.input_view)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_registry_entry_is_explicit() {
        let registry = WgpuPostFxExecutorRegistry::default();

        let error = match registry.executor("screen_space.missing", "missing_effect") {
            Ok(_) => panic!("missing executor should fail explicitly"),
            Err(error) => error,
        };

        assert!(
            error.to_string().contains(
                "post-fx executor screen_space.missing is not registered for feature missing_effect"
            ),
            "unexpected error: {error}"
        );
    }

    #[test]
    fn descriptor_feature_mismatch_is_explicit() {
        let descriptor = amigo_render_api::PostFxRenderDescriptor::for_kind("camera_optics")
            .expect("camera optics descriptor must exist");

        let error = validate_post_fx_descriptor(
            &RenderFeatureId::new("film_emulsion"),
            &descriptor,
            "camera_optics",
        )
        .expect_err("mismatched descriptor should fail explicitly");

        assert!(
            error.to_string().contains(
                "post-fx descriptor feature mismatch: graph=film_emulsion descriptor=camera_optics effect=camera_optics"
            ),
            "unexpected error: {error}"
        );
    }

    #[test]
    fn every_render_descriptor_requiring_executor_has_default_wgpu_executor() {
        let registry = default_wgpu_screen_effect_executors();

        validate_wgpu_screen_effect_executors(&registry)
            .expect("default WGPU post-fx registry must satisfy render descriptors");
    }

    #[test]
    fn unsupported_scope_pipeline_is_explicit() {
        let error = post_fx_scope_pipeline_mismatch_error(
            &PostFxScope2d::Frame,
            PostFxPipelineKind::CachedImage,
            &RenderFeatureId::new("blur"),
        );

        assert!(
            error
                .to_string()
                .contains("post-fx scope/pipeline mismatch for feature blur"),
            "unexpected error: {error}"
        );
    }
}
