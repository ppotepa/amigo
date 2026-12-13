use amigo_capabilities::{register_domain_plugin, DEFAULT_CAPABILITY_VERSION};
use amigo_runtime::{RuntimePlugin, ServiceRegistry};

#[derive(Debug, Clone)]
pub struct VectorDomainInfo {
    pub crate_name: &'static str,
    pub capability: &'static str,
}

pub struct Vector2dPlugin;

impl RuntimePlugin for Vector2dPlugin {
    fn name(&self) -> &'static str {
        "amigo-vector-2d-plugin"
    }

    fn register(&self, registry: &mut ServiceRegistry) -> amigo_core::AmigoResult<()> {
        registry.register(super::service::VectorSceneService::default())?;
        amigo_2d_composition::register_render_layer_participant_provider_2d(
            registry,
            crate::render_layer_participants::VectorRenderLayerParticipants,
        )?;
        amigo_scripting_rhai_api::register_rhai_domain_bindings(
            registry,
            crate::scripting::rhai_api::Vector2dRhaiBindings,
        )?;
        amigo_scene::register_scene_reset_handler(
            registry,
            super::reset::Vector2dSceneResetHandler,
        )?;
        amigo_scene::register_scene_component_plugin_spec::<
            crate::scene::Vector2dSceneComponentSpec,
        >(registry)?;
        if let Some(render_extractors) =
            registry.resolve::<amigo_render_api::RuntimeRenderExtractorIdRegistry>()
        {
            crate::render::register_vector_2d_render_extractor_id(render_extractors.as_ref());
        }
        registry.register(VectorDomainInfo {
            crate_name: "amigo-vector-2d-plugin",
            capability: "vector_2d",
        })?;
        register_domain_plugin(
            registry,
            "amigo-vector-2d-plugin",
            &["vector_2d"],
            &[],
            DEFAULT_CAPABILITY_VERSION,
        )?;
        let scene_handlers =
            registry.required::<amigo_scene::RuntimeSceneCommandHandlerRegistry>()?;
        amigo_scene::register_runtime_scene_command_handler(
            scene_handlers.as_ref(),
            super::scene_command::Vector2dSceneCommandHandler,
        );
        if let Some(plugin_scene_handlers) =
            registry.resolve::<amigo_scene::ScenePluginCommandHandlerRegistry>()
        {
            plugin_scene_handlers.register(
                "amigo.gfx.vector-2d.scene-command.VectorShape2D",
                std::sync::Arc::new(super::scene_command::Vector2dSceneCommandHandler),
            );
        }
        Ok(())
    }
}
