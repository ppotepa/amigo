use serde::{Deserialize, Serialize};

use amigo_scene::{
    PluginComponentHydrationContext, PluginComponentHydrator, SceneCommand, SceneDocumentResult,
};

use super::support::{shutter_motion_component_support, wrong_payload, SHUTTER_MOTION_PLUGIN_ID};
use super::{motion_controller_2d_plugin_scene_command, MotionController2dSceneCommand};

pub const MOTION_CONTROLLER_2D_COMPONENT_TYPE: &str =
    "amigo.camera.shutter-motion.MotionController2D";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MotionController2dDocument {
    pub max_speed: f32,
    pub acceleration: f32,
    pub deceleration: f32,
    pub air_acceleration: f32,
    pub gravity: f32,
    pub jump_velocity: f32,
    pub terminal_velocity: f32,
}

shutter_motion_component_support! {
    document: MotionController2dDocument,
    component_type: MOTION_CONTROLLER_2D_COMPONENT_TYPE,
    alias: "MotionController2D",
    descriptor: motion_controller_2d_scene_descriptor,
    descriptor_provider: MotionController2dSceneDescriptorProvider,
    schema_provider: MotionController2dSceneSchemaProvider,
    graph_provider: MotionController2dPluginGraphProvider,
}

#[derive(Default)]
pub struct MotionController2dPluginComponentHydrator;

impl PluginComponentHydrator for MotionController2dPluginComponentHydrator {
    fn provider_id(&self) -> &'static str {
        SHUTTER_MOTION_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        MOTION_CONTROLLER_2D_COMPONENT_TYPE
    }

    fn hydrate_plugin_payload(
        &self,
        ctx: PluginComponentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let Some(document) = ctx
            .payload
            .as_any()
            .downcast_ref::<MotionController2dDocument>()
        else {
            return Err(wrong_payload(&ctx, "MotionController2D"));
        };
        ctx.commands.push(SceneCommand::Plugin {
            command: motion_controller_2d_plugin_scene_command(
                MotionController2dSceneCommand::new(
                    ctx.source_mod.to_owned(),
                    ctx.entity_name.to_owned(),
                    document.max_speed,
                    document.acceleration,
                    document.deceleration,
                    document.air_acceleration,
                    document.gravity,
                    document.jump_velocity,
                    document.terminal_velocity,
                ),
            ),
        });
        Ok(())
    }
}
