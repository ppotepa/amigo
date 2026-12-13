use amigo_core::AmigoResult;
use amigo_runtime::{RuntimePlugin, ServiceRegistry};

use crate::{BehaviorSceneResetHandler, BehaviorSceneService};

pub struct BehaviorPlugin;

impl RuntimePlugin for BehaviorPlugin {
    fn name(&self) -> &'static str {
        "amigo-behavior"
    }

    fn register(&self, registry: &mut ServiceRegistry) -> AmigoResult<()> {
        registry.register(BehaviorSceneService::default())?;
        amigo_scene::register_scene_reset_handler(registry, BehaviorSceneResetHandler)?;
        amigo_scripting_rhai_api::register_rhai_domain_bindings(
            registry,
            crate::scripting::rhai_api::ArcadeRhaiBindings,
        )?;
        amigo_scene::register_scene_component_plugin_spec::<crate::BehaviorSceneComponentSpec>(
            registry,
        )?;
        let scene_handlers =
            registry.required::<amigo_scene::RuntimeSceneCommandHandlerRegistry>()?;
        amigo_scene::register_runtime_scene_command_handler(
            scene_handlers.as_ref(),
            crate::scene_command::BehaviorSceneCommandHandler,
        );
        if let Some(plugin_scene_handlers) =
            registry.resolve::<amigo_scene::ScenePluginCommandHandlerRegistry>()
        {
            plugin_scene_handlers.register(
                crate::BEHAVIOR_PLUGIN_SCENE_COMMAND_TYPE,
                std::sync::Arc::new(crate::scene_command::BehaviorSceneCommandHandler),
            );
        }
        registry
            .required::<amigo_runtime::SystemRegistry>()?
            .register_fn(
                amigo_runtime::SystemPhase::Update,
                "behavior",
                move |runtime| {
                    let dt = amigo_session::simulation_delta_seconds(runtime);
                    crate::tick_behaviors(runtime, dt)
                },
            );
        Ok(())
    }
}
