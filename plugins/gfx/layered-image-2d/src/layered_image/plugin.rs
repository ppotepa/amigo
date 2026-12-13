use amigo_capabilities::{register_domain_plugin, DEFAULT_CAPABILITY_VERSION};
use amigo_core::AmigoResult;
use amigo_runtime::{RuntimePlugin, ServiceRegistry};
use amigo_runtime_control::RuntimeControlService;
use std::sync::Arc;

use crate::LayeredImageSceneService;

pub struct LayeredImagePlugin;

impl RuntimePlugin for LayeredImagePlugin {
    fn name(&self) -> &'static str {
        "amigo-layered-image-2d-plugin"
    }

    fn register(&self, registry: &mut ServiceRegistry) -> AmigoResult<()> {
        registry.register(LayeredImageSceneService::default())?;
        if !registry.has::<amigo_render_api::LayeredImageEntityAssetSourceRegistry>() {
            registry
                .register(amigo_render_api::LayeredImageEntityAssetSourceRegistry::default())?;
        }
        if let (Some(sources), Some(layered)) = (
            registry.resolve::<amigo_render_api::LayeredImageEntityAssetSourceRegistry>(),
            registry.resolve::<LayeredImageSceneService>(),
        ) {
            sources.register(Arc::new(crate::LayeredImageSceneEntityAssetSource::new(
                layered,
            )));
        }
        amigo_2d_composition::register_render_layer_participant_provider_2d(
            registry,
            crate::render_layer_participants::LayeredImageRenderLayerParticipants,
        )?;
        if !registry.has::<amigo_editor_api::EditorRuntimeApplyProviderRegistry>() {
            registry.register(amigo_editor_api::EditorRuntimeApplyProviderRegistry::default())?;
        }
        if let Some(editor_apply) =
            registry.resolve::<amigo_editor_api::EditorRuntimeApplyProviderRegistry>()
        {
            editor_apply.register(crate::LayeredImageEditorRuntimeApplyProvider);
        }
        amigo_scene::register_scene_reset_handler(
            registry,
            super::reset::LayeredImage2dSceneResetHandler,
        )?;
        amigo_scene::register_scene_component_plugin_spec::<
            crate::scene::LayeredImage2dSceneComponentSpec,
        >(registry)?;
        if let Some(render_extractors) =
            registry.resolve::<amigo_render_api::RuntimeRenderExtractorIdRegistry>()
        {
            crate::render::register_layered_image_2d_render_extractor_id(
                render_extractors.as_ref(),
            );
        }
        if let (Some(control), Some(layered), Some(assets)) = (
            registry.resolve::<RuntimeControlService>(),
            registry.resolve::<LayeredImageSceneService>(),
            registry.resolve::<amigo_assets::AssetCatalog>(),
        ) {
            control.register_provider(Arc::new(crate::LayeredImage2dControlProvider::new(
                layered, assets,
            )));
        }
        register_domain_plugin(
            registry,
            "amigo-layered-image-2d-plugin",
            &["rendering_2d"],
            &[],
            DEFAULT_CAPABILITY_VERSION,
        )?;
        let scene_handlers =
            registry.required::<amigo_scene::RuntimeSceneCommandHandlerRegistry>()?;
        amigo_scene::register_runtime_scene_command_handler(
            scene_handlers.as_ref(),
            super::scene_command::LayeredImage2dSceneCommandHandler,
        );
        if let Some(plugin_scene_handlers) =
            registry.resolve::<amigo_scene::ScenePluginCommandHandlerRegistry>()
        {
            plugin_scene_handlers.register(
                crate::LAYERED_IMAGE_2D_PLUGIN_SCENE_COMMAND_TYPE,
                Arc::new(super::scene_command::LayeredImage2dSceneCommandHandler),
            );
        }
        let script_handlers =
            registry.required::<amigo_scripting_api::RuntimeScriptCommandHandlerRegistry>()?;
        amigo_scripting_api::register_runtime_script_command_handler(
            script_handlers.as_ref(),
            super::script_command::LayeredImage2dScriptCommandHandler,
        );
        if !registry.has::<amigo_console_api::RuntimeConsoleCommandRegistry>() {
            registry.register(amigo_console_api::RuntimeConsoleCommandRegistry::default())?;
        }
        amigo_console_api::register_runtime_console_command_handler(
            registry
                .required::<amigo_console_api::RuntimeConsoleCommandRegistry>()?
                .as_ref(),
            super::dev_console::LayeredImageConsoleCommandHandler,
        );
        Ok(())
    }
}
