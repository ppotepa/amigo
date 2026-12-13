use std::collections::BTreeMap;
use std::path::PathBuf;

use amigo_scene::{PluginSceneCommand, PluginSceneCommandPayload};

pub const SCRIPT_COMPONENT_PLUGIN_SCENE_COMMAND_TYPE: &str =
    "amigo.scripting-rhai.scene-command.ScriptComponent";

#[derive(Debug, Clone, PartialEq)]
pub struct ScriptComponentSceneCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub script: PathBuf,
    pub params: BTreeMap<String, ScriptComponentParamValueSceneCommand>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ScriptComponentParamValueSceneCommand {
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct ScriptComponentSceneCommandPluginPayload(pub ScriptComponentSceneCommand);

impl PluginSceneCommandPayload for ScriptComponentSceneCommandPluginPayload {
    fn command_type(&self) -> &'static str {
        SCRIPT_COMPONENT_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<ScriptComponentSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }
}

pub fn script_component_plugin_scene_command(
    command: ScriptComponentSceneCommand,
) -> PluginSceneCommand {
    PluginSceneCommand::new(std::sync::Arc::new(
        ScriptComponentSceneCommandPluginPayload(command),
    ))
}
