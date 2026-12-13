use amigo_scene::{PluginSceneCommand, PluginSceneCommandPayload};

pub const EVENT_PIPELINE_PLUGIN_SCENE_COMMAND_TYPE: &str =
    "amigo.event-pipeline.scene-command.EventPipeline";

#[derive(Debug, Clone, PartialEq)]
pub struct EventPipelineSceneCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub id: String,
    pub topic: String,
    pub steps: Vec<EventPipelineStepSceneCommand>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum EventPipelineStepSceneCommand {
    PlayAudio { clip: String },
    SetState { key: String, value: String },
    IncrementState { key: String, by: f64 },
    ShowUi { path: String },
    HideUi { path: String },
    BurstParticles { emitter: String, count: usize },
    TransitionScene { scene: String },
    EmitEvent { topic: String, payload: Vec<String> },
    Script { function: String },
}

#[derive(Debug, Clone, PartialEq)]
pub struct EventPipelineSceneCommandPluginPayload(pub EventPipelineSceneCommand);

impl PluginSceneCommandPayload for EventPipelineSceneCommandPluginPayload {
    fn command_type(&self) -> &'static str {
        EVENT_PIPELINE_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<EventPipelineSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }
}

pub fn event_pipeline_plugin_scene_command(
    command: EventPipelineSceneCommand,
) -> PluginSceneCommand {
    PluginSceneCommand::new(std::sync::Arc::new(EventPipelineSceneCommandPluginPayload(
        command,
    )))
}
