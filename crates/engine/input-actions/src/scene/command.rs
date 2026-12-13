use std::collections::BTreeMap;

use amigo_scene::{PluginSceneCommand, PluginSceneCommandPayload};

pub const INPUT_ACTION_MAP_PLUGIN_SCENE_COMMAND_TYPE: &str =
    "amigo.input-actions.scene-command.InputActionMap";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputActionMapSceneCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub id: String,
    pub active: bool,
    pub actions: BTreeMap<String, InputActionBindingSceneCommand>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputActionBindingSceneCommand {
    Axis {
        positive: Vec<String>,
        negative: Vec<String>,
    },
    Button {
        pressed: Vec<String>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct InputActionMapSceneCommandPluginPayload(pub InputActionMapSceneCommand);

impl PluginSceneCommandPayload for InputActionMapSceneCommandPluginPayload {
    fn command_type(&self) -> &'static str {
        INPUT_ACTION_MAP_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<InputActionMapSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }
}

pub fn input_action_map_plugin_scene_command(
    command: InputActionMapSceneCommand,
) -> PluginSceneCommand {
    PluginSceneCommand::new(std::sync::Arc::new(
        InputActionMapSceneCommandPluginPayload(command),
    ))
}
