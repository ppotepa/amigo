use amigo_scene::{
    PluginComponentHydrationContext, PluginComponentHydrator, SceneCommand, SceneDocumentError,
    SceneDocumentResult, ScenePropertyValueDocument,
};

use super::support::RHAI_PLUGIN_ID;
use super::{
    SCRIPT_COMPONENT_COMPONENT_TYPE, ScriptComponentDocument,
    ScriptComponentParamValueSceneCommand, ScriptComponentSceneCommand,
    script_component_plugin_scene_command,
};

#[derive(Default)]
pub struct ScriptComponentPluginComponentHydrator;

impl PluginComponentHydrator for ScriptComponentPluginComponentHydrator {
    fn provider_id(&self) -> &'static str {
        RHAI_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        SCRIPT_COMPONENT_COMPONENT_TYPE
    }

    fn hydrate_plugin_payload(
        &self,
        ctx: PluginComponentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let Some(document) = ctx
            .payload
            .as_any()
            .downcast_ref::<ScriptComponentDocument>()
        else {
            return Err(SceneDocumentError::Hydration {
                scene_id: ctx.document.scene.id.clone(),
                entity_id: ctx.entity.id.clone(),
                component_kind: ctx.component_type.to_owned(),
                message: "ScriptComponent plugin hydrator received wrong payload".to_owned(),
            });
        };

        ctx.commands.push(SceneCommand::Plugin {
            command: script_component_plugin_scene_command(ScriptComponentSceneCommand {
                source_mod: ctx.source_mod.to_owned(),
                entity_name: ctx.entity_name.to_owned(),
                script: document.script.clone().into(),
                params: document
                    .params
                    .iter()
                    .map(|(key, value)| (key.clone(), script_component_param_from_document(value)))
                    .collect(),
            }),
        });
        Ok(())
    }
}

fn script_component_param_from_document(
    value: &ScenePropertyValueDocument,
) -> ScriptComponentParamValueSceneCommand {
    match value {
        ScenePropertyValueDocument::Bool(value) => {
            ScriptComponentParamValueSceneCommand::Bool(*value)
        }
        ScenePropertyValueDocument::Int(value) => {
            ScriptComponentParamValueSceneCommand::Int(*value)
        }
        ScenePropertyValueDocument::Float(value) => {
            ScriptComponentParamValueSceneCommand::Float(*value)
        }
        ScenePropertyValueDocument::String(value) => {
            ScriptComponentParamValueSceneCommand::String(value.clone())
        }
    }
}
