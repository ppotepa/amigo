use std::sync::Arc;

use crate::{PluginSceneCommand, PluginSceneCommandPayload};

pub const GLOBAL_LIGHT_2D_PLUGIN_SCENE_COMMAND_TYPE: &str =
    "amigo.lighting.light-2d.scene-command.GlobalLight2d";

#[derive(Debug, Clone, PartialEq)]
pub struct GlobalLight2dSceneCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub id: String,
    pub color: ColorRgba,
    pub intensity: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GlobalLight2dPluginSceneCommandPayload(pub GlobalLight2dSceneCommand);

impl PluginSceneCommandPayload for GlobalLight2dPluginSceneCommandPayload {
    fn command_type(&self) -> &'static str {
        GLOBAL_LIGHT_2D_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<GlobalLight2dSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }
}

pub fn global_light_2d_plugin_scene_command(
    command: GlobalLight2dSceneCommand,
) -> PluginSceneCommand {
    PluginSceneCommand::new(Arc::new(GlobalLight2dPluginSceneCommandPayload(command)))
}
