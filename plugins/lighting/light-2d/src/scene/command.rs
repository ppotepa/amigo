use std::sync::Arc;

use amigo_scene::{PluginSceneCommand, PluginSceneCommandPayload};

pub const LIGHTMAP_2D_SOURCE_PLUGIN_SCENE_COMMAND_TYPE: &str =
    "amigo.lighting.light-2d.scene-command.LightMap2dSource";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightMap2dSourceKindSceneCommand {
    LayeredImage2d,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightMap2dSourceRefSceneCommand {
    pub kind: LightMap2dSourceKindSceneCommand,
    pub entity_name: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightMap2dChannelSceneCommand {
    pub id: String,
    pub layers: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightMap2dSourceSceneCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub id: String,
    pub source: LightMap2dSourceRefSceneCommand,
    pub channels: Vec<LightMap2dChannelSceneCommand>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightMap2dSourcePluginSceneCommandPayload(pub LightMap2dSourceSceneCommand);

impl PluginSceneCommandPayload for LightMap2dSourcePluginSceneCommandPayload {
    fn command_type(&self) -> &'static str {
        LIGHTMAP_2D_SOURCE_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<LightMap2dSourceSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }
}

pub fn lightmap_2d_source_plugin_scene_command(
    command: LightMap2dSourceSceneCommand,
) -> PluginSceneCommand {
    PluginSceneCommand::new(Arc::new(LightMap2dSourcePluginSceneCommandPayload(command)))
}
