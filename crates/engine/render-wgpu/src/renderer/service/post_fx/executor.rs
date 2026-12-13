use amigo_core::AmigoResult;
use amigo_render_api::{
    PostFx2d, PostFx2dId, PostFxHost2dId, PostFxRenderDescriptor, RenderFeatureId,
};

use crate::{
    WgpuOffscreenTarget,
    renderer::service::{WgpuFrameRenderRequest, WgpuSceneRenderer},
};

pub(crate) struct WgpuPostFxExecutionContext<'a> {
    pub(crate) request: &'a WgpuFrameRenderRequest<'a>,
    pub(crate) host_id: &'a PostFxHost2dId,
    pub(crate) effect_id: &'a PostFx2dId,
    pub(crate) _feature_id: &'a RenderFeatureId,
    pub(crate) descriptor: &'a PostFxRenderDescriptor,
    pub(crate) effect: PostFx2d,
    pub(crate) input_view: &'a wgpu::TextureView,
    pub(crate) output: &'a mut WgpuOffscreenTarget,
}

pub(crate) trait WgpuPostFxExecutor: Send + Sync {
    fn executor_id(&self) -> &'static str;

    fn execute(
        &self,
        renderer: &mut WgpuSceneRenderer,
        ctx: WgpuPostFxExecutionContext<'_>,
    ) -> AmigoResult<()>;
}

pub(crate) fn post_fx_executor_mismatch_error(
    executor_id: &str,
    effect_kind: &str,
) -> amigo_core::AmigoError {
    amigo_core::AmigoError::Message(format!(
        "post-fx executor mismatch: executor={} effect={}",
        executor_id, effect_kind
    ))
}

/// Implements `WgpuPostFxExecutor` for an effect executor: extracts the typed
/// effect from the context (explicit error on mismatch) and runs `$body`.
macro_rules! effect_executor {
    ($name:ident, $executor_id:expr, $extractor:ident, |$renderer:ident, $ctx:ident, $effect:ident| $body:expr) => {
        impl $crate::renderer::service::post_fx::WgpuPostFxExecutor for $name {
            fn executor_id(&self) -> &'static str {
                $executor_id
            }

            fn execute(
                &self,
                $renderer: &mut $crate::renderer::service::WgpuSceneRenderer,
                $ctx: $crate::renderer::service::post_fx::WgpuPostFxExecutionContext<'_>,
            ) -> amigo_core::AmigoResult<()> {
                let effect_kind = $ctx.effect.kind();
                let Some($effect) = $ctx.effect.$extractor() else {
                    return Err(
                        $crate::renderer::service::post_fx::executor::post_fx_executor_mismatch_error(
                            $ctx.descriptor.executor_id,
                            effect_kind,
                        ),
                    );
                };
                $body
            }
        }
    };
}

pub(super) use effect_executor;
