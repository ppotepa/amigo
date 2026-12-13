use amigo_core::AmigoResult;
use amigo_runtime::{RuntimePlugin, ServiceRegistry, SystemPhase, SystemRegistry};

use crate::service::register_ui_services;

pub struct UiPlugin;

impl RuntimePlugin for UiPlugin {
    fn name(&self) -> &'static str {
        "amigo-ui"
    }

    fn register(&self, registry: &mut ServiceRegistry) -> AmigoResult<()> {
        register_ui_services(registry)?;
        amigo_scene::register_scene_reset_handler(registry, crate::UiSceneResetHandler)?;
        amigo_scene::register_scene_component_plugin_spec::<crate::UiDocumentSceneComponentSpec>(
            registry,
        )?;
        amigo_scene::register_scene_component_plugin_spec::<crate::UiThemeSetSceneComponentSpec>(
            registry,
        )?;
        amigo_scene::register_scene_component_plugin_spec::<
            crate::UiModelBindingsSceneComponentSpec,
        >(registry)?;
        let plugin_scene_handlers =
            registry.required::<amigo_scene::ScenePluginCommandHandlerRegistry>()?;
        plugin_scene_handlers.register(
            crate::UI_DOCUMENT_PLUGIN_SCENE_COMMAND_TYPE,
            std::sync::Arc::new(crate::scene_command::UiSceneCommandHandler),
        );
        plugin_scene_handlers.register(
            crate::UI_THEME_SET_PLUGIN_SCENE_COMMAND_TYPE,
            std::sync::Arc::new(crate::scene_command::UiSceneCommandHandler),
        );
        plugin_scene_handlers.register(
            crate::UI_MODEL_BINDINGS_PLUGIN_SCENE_COMMAND_TYPE,
            std::sync::Arc::new(crate::scene_command::UiSceneCommandHandler),
        );
        let script_handlers =
            registry.required::<amigo_scripting_api::RuntimeScriptCommandHandlerRegistry>()?;
        amigo_scripting_api::register_runtime_script_command_handler(
            script_handlers.as_ref(),
            crate::script_command::UiScriptCommandHandler,
        );
        registry.required::<SystemRegistry>()?.register_fn(
            SystemPhase::PostUpdate,
            "ui_bindings",
            crate::tick_ui_bindings,
        );
        registry.required::<SystemRegistry>()?.register_fn(
            SystemPhase::PreUpdate,
            "ui_input",
            crate::process_ui_input,
        );
        Ok(())
    }
}
