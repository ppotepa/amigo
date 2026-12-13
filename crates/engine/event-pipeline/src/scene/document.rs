use serde::{Deserialize, Serialize};
use serde_yaml::Value;

use amigo_plugin_api::PluginSceneComponentDescriptor;
use amigo_scene::{
    PluginComponentGraphContext, PluginComponentGraphProvider, SceneComponentPayload,
    SceneComponentSchemaProvider, SceneDocumentError, SceneDocumentResult,
    ScenePluginDescriptorProvider, ScenePluginDescriptorRegistry,
};

use super::support::EVENT_PIPELINE_PLUGIN_ID;

pub const EVENT_PIPELINE_COMPONENT_TYPE: &str = "amigo.event-pipeline.EventPipeline";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SceneEventPipelineStepDocument {
    PlayAudio {
        clip: String,
    },
    SetState {
        key: String,
        value: String,
    },
    IncrementState {
        key: String,
        by: f64,
    },
    ShowUi {
        path: String,
    },
    HideUi {
        path: String,
    },
    BurstParticles {
        emitter: String,
        count: usize,
    },
    TransitionScene {
        scene: String,
    },
    EmitEvent {
        topic: String,
        #[serde(default)]
        payload: Vec<String>,
    },
    Script {
        function: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EventPipelineDocument {
    pub id: String,
    pub topic: String,
    #[serde(default)]
    pub steps: Vec<SceneEventPipelineStepDocument>,
}

impl SceneComponentPayload for EventPipelineDocument {
    fn component_type(&self) -> &'static str {
        EVENT_PIPELINE_COMPONENT_TYPE
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

pub fn parse_event_pipeline_payload(payload: &Value) -> SceneDocumentResult<EventPipelineDocument> {
    serde_yaml::from_value::<EventPipelineDocument>(payload.clone())
        .map_err(|source| SceneDocumentError::Parse { path: None, source })
}

pub fn event_pipeline_scene_descriptor() -> PluginSceneComponentDescriptor {
    PluginSceneComponentDescriptor::new(EVENT_PIPELINE_COMPONENT_TYPE, "events", "EventPipeline")
}

#[derive(Default)]
pub struct EventPipelineSceneDescriptorProvider;

impl ScenePluginDescriptorProvider for EventPipelineSceneDescriptorProvider {
    fn register_scene_descriptors(&self, registry: &mut ScenePluginDescriptorRegistry) {
        registry.insert(event_pipeline_scene_descriptor());
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct EventPipelineSceneSchemaProvider;

impl SceneComponentSchemaProvider for EventPipelineSceneSchemaProvider {
    fn component_type(&self) -> &'static str {
        EVENT_PIPELINE_COMPONENT_TYPE
    }

    fn aliases(&self) -> &'static [&'static str] {
        &["EventPipeline"]
    }

    fn parse_yaml(&self, payload: serde_yaml::Mapping) -> Result<Value, serde_yaml::Error> {
        serde_yaml::to_value(serde_yaml::from_value::<EventPipelineDocument>(
            Value::Mapping(payload),
        )?)
    }

    fn parse_payload_value(
        &self,
        payload: &Value,
    ) -> SceneDocumentResult<Box<dyn SceneComponentPayload>> {
        Ok(Box::new(parse_event_pipeline_payload(payload)?))
    }
}

#[derive(Default)]
pub struct EventPipelinePluginGraphProvider;

impl PluginComponentGraphProvider for EventPipelinePluginGraphProvider {
    fn provider_id(&self) -> &'static str {
        EVENT_PIPELINE_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        EVENT_PIPELINE_COMPONENT_TYPE
    }

    fn primary_render_layer(&self, _payload: &dyn SceneComponentPayload) -> Option<String> {
        None
    }

    fn add_references(&self, _ctx: &mut PluginComponentGraphContext<'_>) {}
}
