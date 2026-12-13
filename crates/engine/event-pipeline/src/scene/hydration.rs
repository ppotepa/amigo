use amigo_scene::{
    PluginComponentHydrationContext, PluginComponentHydrator, SceneCommand, SceneDocumentError,
    SceneDocumentResult,
};

use super::support::EVENT_PIPELINE_PLUGIN_ID;
use super::{
    EVENT_PIPELINE_COMPONENT_TYPE, EventPipelineDocument, EventPipelineSceneCommand,
    EventPipelineStepSceneCommand, SceneEventPipelineStepDocument,
    event_pipeline_plugin_scene_command,
};

#[derive(Default)]
pub struct EventPipelinePluginComponentHydrator;

impl PluginComponentHydrator for EventPipelinePluginComponentHydrator {
    fn provider_id(&self) -> &'static str {
        EVENT_PIPELINE_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        EVENT_PIPELINE_COMPONENT_TYPE
    }

    fn hydrate_plugin_payload(
        &self,
        ctx: PluginComponentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let Some(document) = ctx.payload.as_any().downcast_ref::<EventPipelineDocument>() else {
            return Err(SceneDocumentError::Hydration {
                scene_id: ctx.document.scene.id.clone(),
                entity_id: ctx.entity.id.clone(),
                component_kind: ctx.component_type.to_owned(),
                message: "EventPipeline plugin hydrator received wrong payload".to_owned(),
            });
        };

        ctx.commands.push(SceneCommand::Plugin {
            command: event_pipeline_plugin_scene_command(EventPipelineSceneCommand {
                source_mod: ctx.source_mod.to_owned(),
                entity_name: ctx.entity_name.to_owned(),
                id: document.id.clone(),
                topic: document.topic.clone(),
                steps: document
                    .steps
                    .iter()
                    .map(event_pipeline_step_from_document)
                    .collect(),
            }),
        });
        Ok(())
    }
}

fn event_pipeline_step_from_document(
    step: &SceneEventPipelineStepDocument,
) -> EventPipelineStepSceneCommand {
    match step {
        SceneEventPipelineStepDocument::PlayAudio { clip } => {
            EventPipelineStepSceneCommand::PlayAudio { clip: clip.clone() }
        }
        SceneEventPipelineStepDocument::SetState { key, value } => {
            EventPipelineStepSceneCommand::SetState {
                key: key.clone(),
                value: value.clone(),
            }
        }
        SceneEventPipelineStepDocument::IncrementState { key, by } => {
            EventPipelineStepSceneCommand::IncrementState {
                key: key.clone(),
                by: *by,
            }
        }
        SceneEventPipelineStepDocument::ShowUi { path } => {
            EventPipelineStepSceneCommand::ShowUi { path: path.clone() }
        }
        SceneEventPipelineStepDocument::HideUi { path } => {
            EventPipelineStepSceneCommand::HideUi { path: path.clone() }
        }
        SceneEventPipelineStepDocument::BurstParticles { emitter, count } => {
            EventPipelineStepSceneCommand::BurstParticles {
                emitter: emitter.clone(),
                count: *count,
            }
        }
        SceneEventPipelineStepDocument::TransitionScene { scene } => {
            EventPipelineStepSceneCommand::TransitionScene {
                scene: scene.clone(),
            }
        }
        SceneEventPipelineStepDocument::EmitEvent { topic, payload } => {
            EventPipelineStepSceneCommand::EmitEvent {
                topic: topic.clone(),
                payload: payload.clone(),
            }
        }
        SceneEventPipelineStepDocument::Script { function } => {
            EventPipelineStepSceneCommand::Script {
                function: function.clone(),
            }
        }
    }
}
