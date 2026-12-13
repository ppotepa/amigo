use serde::{Deserialize, Serialize};

use amigo_scene::{
    PluginComponentHydrationContext, PluginComponentHydrator, SceneCommand, SceneDocumentResult,
    SceneVec2Document,
};

use super::support::{
    shutter_motion_component_support, wrong_payload, zero_vec2, SHUTTER_MOTION_PLUGIN_ID,
};
use super::{projectile_emitter_2d_plugin_scene_command, ProjectileEmitter2dSceneCommand};
use amigo_scene::hydration_support::vec2_from_document;

pub const PROJECTILE_EMITTER_2D_COMPONENT_TYPE: &str =
    "amigo.camera.shutter-motion.ProjectileEmitter2D";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProjectileEmitter2dDocument {
    pub pool: String,
    pub speed: f32,
    #[serde(default = "zero_vec2")]
    pub spawn_offset: SceneVec2Document,
    #[serde(default)]
    pub inherit_velocity_scale: f32,
}

shutter_motion_component_support! {
    document: ProjectileEmitter2dDocument,
    component_type: PROJECTILE_EMITTER_2D_COMPONENT_TYPE,
    alias: "ProjectileEmitter2D",
    descriptor: projectile_emitter_2d_scene_descriptor,
    descriptor_provider: ProjectileEmitter2dSceneDescriptorProvider,
    schema_provider: ProjectileEmitter2dSceneSchemaProvider,
    graph_provider: ProjectileEmitter2dPluginGraphProvider,
}

#[derive(Default)]
pub struct ProjectileEmitter2dPluginComponentHydrator;

impl PluginComponentHydrator for ProjectileEmitter2dPluginComponentHydrator {
    fn provider_id(&self) -> &'static str {
        SHUTTER_MOTION_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        PROJECTILE_EMITTER_2D_COMPONENT_TYPE
    }

    fn hydrate_plugin_payload(
        &self,
        ctx: PluginComponentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let Some(document) = ctx
            .payload
            .as_any()
            .downcast_ref::<ProjectileEmitter2dDocument>()
        else {
            return Err(wrong_payload(&ctx, "ProjectileEmitter2D"));
        };
        ctx.commands.push(SceneCommand::Plugin {
            command: projectile_emitter_2d_plugin_scene_command(
                ProjectileEmitter2dSceneCommand::new(
                    ctx.source_mod.to_owned(),
                    ctx.entity_name.to_owned(),
                    document.pool.clone(),
                    document.speed,
                    vec2_from_document(document.spawn_offset),
                    document.inherit_velocity_scale,
                ),
            ),
        });
        Ok(())
    }
}
