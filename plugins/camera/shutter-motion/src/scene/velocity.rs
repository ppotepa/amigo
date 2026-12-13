use serde::{Deserialize, Serialize};

use amigo_scene::{
    PluginComponentHydrationContext, PluginComponentHydrator, SceneCommand, SceneDocumentResult,
    SceneVec2Document,
};

use super::support::{
    shutter_motion_component_support, wrong_payload, zero_vec2, SHUTTER_MOTION_PLUGIN_ID,
};
use super::{velocity_2d_plugin_scene_command, Velocity2dSceneCommand};
use amigo_scene::hydration_support::vec2_from_document;

pub const VELOCITY_2D_COMPONENT_TYPE: &str = "amigo.camera.shutter-motion.Velocity2D";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Velocity2dDocument {
    #[serde(default = "zero_vec2")]
    pub velocity: SceneVec2Document,
}

shutter_motion_component_support! {
    document: Velocity2dDocument,
    component_type: VELOCITY_2D_COMPONENT_TYPE,
    alias: "Velocity2D",
    descriptor: velocity_2d_scene_descriptor,
    descriptor_provider: Velocity2dSceneDescriptorProvider,
    schema_provider: Velocity2dSceneSchemaProvider,
    graph_provider: Velocity2dPluginGraphProvider,
}

#[derive(Default)]
pub struct Velocity2dPluginComponentHydrator;

impl PluginComponentHydrator for Velocity2dPluginComponentHydrator {
    fn provider_id(&self) -> &'static str {
        SHUTTER_MOTION_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        VELOCITY_2D_COMPONENT_TYPE
    }

    fn hydrate_plugin_payload(
        &self,
        ctx: PluginComponentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let Some(document) = ctx.payload.as_any().downcast_ref::<Velocity2dDocument>() else {
            return Err(wrong_payload(&ctx, "Velocity2D"));
        };
        ctx.commands.push(SceneCommand::Plugin {
            command: velocity_2d_plugin_scene_command(Velocity2dSceneCommand::new(
                ctx.source_mod.to_owned(),
                ctx.entity_name.to_owned(),
                vec2_from_document(document.velocity),
            )),
        });
        Ok(())
    }
}
