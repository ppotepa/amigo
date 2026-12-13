use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_yaml::Value;

use amigo_plugin_api::PluginSceneComponentDescriptor;
use amigo_scene::{
    PluginComponentGraphContext, PluginComponentGraphProvider, SceneComponentPayload,
    SceneComponentSchemaProvider, SceneDocumentError, SceneDocumentResult,
    ScenePluginDescriptorProvider, ScenePluginDescriptorRegistry,
};

use super::support::INPUT_ACTIONS_PLUGIN_ID;

pub const INPUT_ACTION_MAP_COMPONENT_TYPE: &str = "amigo.input-actions.InputActionMap";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SceneInputActionBindingDocument {
    Axis {
        #[serde(default)]
        positive: Vec<String>,
        #[serde(default)]
        negative: Vec<String>,
    },
    Button {
        #[serde(default)]
        pressed: Vec<String>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InputActionMapDocument {
    pub id: String,
    #[serde(default)]
    pub active: bool,
    #[serde(default)]
    pub actions: BTreeMap<String, SceneInputActionBindingDocument>,
}

impl SceneComponentPayload for InputActionMapDocument {
    fn component_type(&self) -> &'static str {
        INPUT_ACTION_MAP_COMPONENT_TYPE
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

pub fn parse_input_action_map_payload(
    payload: &Value,
) -> SceneDocumentResult<InputActionMapDocument> {
    serde_yaml::from_value::<InputActionMapDocument>(payload.clone())
        .map_err(|source| SceneDocumentError::Parse { path: None, source })
}

pub fn input_action_map_scene_descriptor() -> PluginSceneComponentDescriptor {
    PluginSceneComponentDescriptor::new(INPUT_ACTION_MAP_COMPONENT_TYPE, "input", "InputActionMap")
}

#[derive(Default)]
pub struct InputActionMapSceneDescriptorProvider;

impl ScenePluginDescriptorProvider for InputActionMapSceneDescriptorProvider {
    fn register_scene_descriptors(&self, registry: &mut ScenePluginDescriptorRegistry) {
        registry.insert(input_action_map_scene_descriptor());
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct InputActionMapSceneSchemaProvider;

impl SceneComponentSchemaProvider for InputActionMapSceneSchemaProvider {
    fn component_type(&self) -> &'static str {
        INPUT_ACTION_MAP_COMPONENT_TYPE
    }

    fn aliases(&self) -> &'static [&'static str] {
        &["InputActionMap"]
    }

    fn parse_yaml(&self, payload: serde_yaml::Mapping) -> Result<Value, serde_yaml::Error> {
        serde_yaml::to_value(serde_yaml::from_value::<InputActionMapDocument>(
            Value::Mapping(payload),
        )?)
    }

    fn parse_payload_value(
        &self,
        payload: &Value,
    ) -> SceneDocumentResult<Box<dyn SceneComponentPayload>> {
        Ok(Box::new(parse_input_action_map_payload(payload)?))
    }
}

#[derive(Default)]
pub struct InputActionMapPluginGraphProvider;

impl PluginComponentGraphProvider for InputActionMapPluginGraphProvider {
    fn provider_id(&self) -> &'static str {
        INPUT_ACTIONS_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        INPUT_ACTION_MAP_COMPONENT_TYPE
    }

    fn primary_render_layer(&self, _payload: &dyn SceneComponentPayload) -> Option<String> {
        None
    }

    fn add_references(&self, _ctx: &mut PluginComponentGraphContext<'_>) {}
}
