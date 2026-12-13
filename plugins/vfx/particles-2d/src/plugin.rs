use amigo_capabilities::{DEFAULT_CAPABILITY_VERSION, register_domain_plugin};
use amigo_runtime::{RuntimePlugin, ServiceRegistry, SystemPhase, SystemRegistry};
use amigo_runtime_control::RuntimeControlService;
use std::sync::Arc;

use crate::model::{
    PARTICLES_2D_CAPABILITY, PARTICLES_2D_PLUGIN_LABEL, Particle2dSourceVelocityProviderRegistry,
};
use crate::service::{Particle2dSceneService, ParticlePreset2dService};

pub const PLUGIN_ID: &str = "amigo.vfx.particles-2d";

pub struct Particle2dDomainInfo {
    pub crate_name: &'static str,
    pub capability: &'static str,
}

pub struct Particle2dPlugin;

impl RuntimePlugin for Particle2dPlugin {
    fn name(&self) -> &'static str {
        PARTICLES_2D_PLUGIN_LABEL
    }

    fn register(&self, registry: &mut ServiceRegistry) -> amigo_core::AmigoResult<()> {
        registry.register(Particle2dSceneService::default())?;
        if !registry.has::<amigo_material_api::LightReceiverSourceCatalog2dRegistry>() {
            registry
                .register(amigo_material_api::LightReceiverSourceCatalog2dRegistry::default())?;
        }
        amigo_2d_composition::register_render_layer_participant_provider_2d(
            registry,
            crate::render_layer_participants::ParticleRenderLayerParticipants,
        )?;
        registry.register(Particle2dSourceVelocityProviderRegistry::default())?;
        amigo_scene::register_scene_reset_handler(registry, crate::Particle2dSceneResetHandler)?;
        amigo_scene::register_scene_component_plugin_spec::<
            crate::scene::ParticleEmitter2dSceneComponentSpec,
        >(registry)?;
        registry.register(ParticlePreset2dService::default())?;
        amigo_scripting_rhai_api::register_rhai_domain_bindings(
            registry,
            crate::scripting::rhai_api::ParticlesRhaiBindings,
        )?;
        if let Some(render_extractors) =
            registry.resolve::<amigo_render_api::RuntimeRenderExtractorIdRegistry>()
        {
            crate::render::register_particle_2d_render_extractor_id(render_extractors.as_ref());
        }
        if !registry.has::<amigo_editor_api::EditorRuntimeApplyProviderRegistry>() {
            registry.register(amigo_editor_api::EditorRuntimeApplyProviderRegistry::default())?;
        }
        if let Some(editor_apply) =
            registry.resolve::<amigo_editor_api::EditorRuntimeApplyProviderRegistry>()
        {
            editor_apply.register(crate::Particle2dEditorRuntimeApplyProvider);
        }
        if let (Some(control), Some(particles)) = (
            registry.resolve::<RuntimeControlService>(),
            registry.resolve::<Particle2dSceneService>(),
        ) {
            control.register_provider(Arc::new(
                crate::service::ParticleEmitter2dControlProvider::new(particles),
            ));
        }
        registry.register(Particle2dDomainInfo {
            crate_name: "amigo-particles-2d-plugin",
            capability: PARTICLES_2D_CAPABILITY,
        })?;
        register_domain_plugin(
            registry,
            PARTICLES_2D_PLUGIN_LABEL,
            &[PARTICLES_2D_CAPABILITY],
            &[],
            DEFAULT_CAPABILITY_VERSION,
        )?;
        let scene_handlers =
            registry.required::<amigo_scene::RuntimeSceneCommandHandlerRegistry>()?;
        amigo_scene::register_runtime_scene_command_handler(
            scene_handlers.as_ref(),
            crate::scene_command::Particles2dSceneCommandHandler,
        );
        if let Some(plugin_scene_handlers) =
            registry.resolve::<amigo_scene::ScenePluginCommandHandlerRegistry>()
        {
            plugin_scene_handlers.register(
                amigo_scene::PARTICLE_EMITTER_2D_PLUGIN_SCENE_COMMAND_TYPE,
                Arc::new(crate::scene_command::Particles2dSceneCommandHandler),
            );
        }
        if !registry.has::<amigo_console_api::RuntimeConsoleCommandRegistry>() {
            registry.register(amigo_console_api::RuntimeConsoleCommandRegistry::default())?;
        }
        amigo_console_api::register_runtime_console_command_handler(
            registry
                .required::<amigo_console_api::RuntimeConsoleCommandRegistry>()?
                .as_ref(),
            crate::devtools_console::ParticlesConsoleCommandHandler,
        );
        registry.required::<SystemRegistry>()?.register_fn(
            SystemPhase::Update,
            "particles_2d",
            move |runtime| {
                let dt = amigo_session::simulation_delta_seconds(runtime);
                crate::tick_particles_2d_world(runtime, dt)
            },
        );
        Ok(())
    }
}
