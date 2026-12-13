use amigo_scene::{
    PluginComponentHydrationContext, PluginComponentHydrator, SceneCommand, SceneDocumentError,
    SceneDocumentResult,
};

use super::support::INPUT_ACTIONS_PLUGIN_ID;
use super::{
    INPUT_ACTION_MAP_COMPONENT_TYPE, InputActionBindingSceneCommand, InputActionMapDocument,
    InputActionMapSceneCommand, SceneInputActionBindingDocument,
    input_action_map_plugin_scene_command,
};

#[derive(Default)]
pub struct InputActionMapPluginComponentHydrator;

impl PluginComponentHydrator for InputActionMapPluginComponentHydrator {
    fn provider_id(&self) -> &'static str {
        INPUT_ACTIONS_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        INPUT_ACTION_MAP_COMPONENT_TYPE
    }

    fn hydrate_plugin_payload(
        &self,
        ctx: PluginComponentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let Some(document) = ctx
            .payload
            .as_any()
            .downcast_ref::<InputActionMapDocument>()
        else {
            return Err(SceneDocumentError::Hydration {
                scene_id: ctx.document.scene.id.clone(),
                entity_id: ctx.entity.id.clone(),
                component_kind: ctx.component_type.to_owned(),
                message: "InputActionMap plugin hydrator received wrong payload".to_owned(),
            });
        };

        ctx.commands.push(SceneCommand::Plugin {
            command: input_action_map_plugin_scene_command(InputActionMapSceneCommand {
                source_mod: ctx.source_mod.to_owned(),
                entity_name: ctx.entity_name.to_owned(),
                id: document.id.clone(),
                active: document.active,
                actions: document
                    .actions
                    .iter()
                    .map(|(action, binding)| {
                        (action.clone(), input_action_binding_from_document(binding))
                    })
                    .collect(),
            }),
        });
        Ok(())
    }
}

fn input_action_binding_from_document(
    binding: &SceneInputActionBindingDocument,
) -> InputActionBindingSceneCommand {
    match binding {
        SceneInputActionBindingDocument::Axis { positive, negative } => {
            InputActionBindingSceneCommand::Axis {
                positive: positive.clone(),
                negative: negative.clone(),
            }
        }
        SceneInputActionBindingDocument::Button { pressed } => {
            InputActionBindingSceneCommand::Button {
                pressed: pressed.clone(),
            }
        }
    }
}
