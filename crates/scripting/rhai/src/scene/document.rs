use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_yaml::Value;

use amigo_plugin_api::PluginSceneComponentDescriptor;
use amigo_scene::{
    PluginComponentGraphContext, PluginComponentGraphProvider, SceneComponentPayload,
    SceneComponentSchemaProvider, SceneDocumentError, SceneDocumentResult,
    ScenePluginDescriptorProvider, ScenePluginDescriptorRegistry, ScenePropertyValueDocument,
    SceneReferenceKind, SceneReferenceTargetKind,
};

use super::support::RHAI_PLUGIN_ID;

pub const SCRIPT_COMPONENT_COMPONENT_TYPE: &str = "amigo.scripting-rhai.ScriptComponent";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ScriptComponentDocument {
    pub script: String,
    #[serde(default)]
    pub params: BTreeMap<String, ScenePropertyValueDocument>,
}

impl SceneComponentPayload for ScriptComponentDocument {
    fn component_type(&self) -> &'static str {
        SCRIPT_COMPONENT_COMPONENT_TYPE
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

pub fn parse_script_component_payload(
    payload: &Value,
) -> SceneDocumentResult<ScriptComponentDocument> {
    serde_yaml::from_value::<ScriptComponentDocument>(payload.clone())
        .map_err(|source| SceneDocumentError::Parse { path: None, source })
}

pub fn script_component_scene_descriptor() -> PluginSceneComponentDescriptor {
    PluginSceneComponentDescriptor::new(
        SCRIPT_COMPONENT_COMPONENT_TYPE,
        "scripting",
        "ScriptComponent",
    )
}

#[derive(Default)]
pub struct ScriptComponentSceneDescriptorProvider;

impl ScenePluginDescriptorProvider for ScriptComponentSceneDescriptorProvider {
    fn register_scene_descriptors(&self, registry: &mut ScenePluginDescriptorRegistry) {
        registry.insert(script_component_scene_descriptor());
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ScriptComponentSceneSchemaProvider;

impl SceneComponentSchemaProvider for ScriptComponentSceneSchemaProvider {
    fn component_type(&self) -> &'static str {
        SCRIPT_COMPONENT_COMPONENT_TYPE
    }

    fn aliases(&self) -> &'static [&'static str] {
        &["ScriptComponent"]
    }

    fn parse_yaml(&self, payload: serde_yaml::Mapping) -> Result<Value, serde_yaml::Error> {
        serde_yaml::to_value(serde_yaml::from_value::<ScriptComponentDocument>(
            Value::Mapping(payload),
        )?)
    }

    fn parse_payload_value(
        &self,
        payload: &Value,
    ) -> SceneDocumentResult<Box<dyn SceneComponentPayload>> {
        Ok(Box::new(parse_script_component_payload(payload)?))
    }
}

#[derive(Default)]
pub struct ScriptComponentPluginGraphProvider;

impl PluginComponentGraphProvider for ScriptComponentPluginGraphProvider {
    fn provider_id(&self) -> &'static str {
        RHAI_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        SCRIPT_COMPONENT_COMPONENT_TYPE
    }

    fn primary_render_layer(&self, _payload: &dyn SceneComponentPayload) -> Option<String> {
        None
    }

    fn add_references(&self, ctx: &mut PluginComponentGraphContext<'_>) {
        let Some(payload) = ctx
            .payload
            .as_any()
            .downcast_ref::<ScriptComponentDocument>()
        else {
            return;
        };
        ctx.add_external_ref(
            "script",
            SceneReferenceKind::UsesScript,
            SceneReferenceTargetKind::Script,
            &payload.script,
            true,
        );
    }
}
