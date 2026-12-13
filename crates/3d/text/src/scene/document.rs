use serde::{Deserialize, Serialize};
use serde_yaml::Value;

use amigo_plugin_api::PluginSceneComponentDescriptor;
use amigo_scene::{
    PluginComponentGraphContext, PluginComponentGraphProvider, SceneComponentPayload,
    SceneComponentSchemaProvider, SceneDocumentError, SceneDocumentResult,
    ScenePluginDescriptorProvider, ScenePluginDescriptorRegistry, SceneReferenceKind,
    SceneReferenceTargetKind,
};

use super::support::TEXT_3D_PLUGIN_ID;

pub const TEXT_3D_COMPONENT_TYPE: &str = "amigo.3d.text.Text3D";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Text3dDocument {
    pub content: String,
    pub font: String,
    pub size: f32,
}

impl SceneComponentPayload for Text3dDocument {
    fn component_type(&self) -> &'static str {
        TEXT_3D_COMPONENT_TYPE
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

pub fn parse_text_3d_payload(payload: &Value) -> SceneDocumentResult<Text3dDocument> {
    serde_yaml::from_value::<Text3dDocument>(payload.clone())
        .map_err(|source| SceneDocumentError::Parse { path: None, source })
}

pub fn text_3d_scene_descriptor() -> PluginSceneComponentDescriptor {
    PluginSceneComponentDescriptor::new(TEXT_3D_COMPONENT_TYPE, "render3d", "Text3D")
}

#[derive(Default)]
pub struct Text3dSceneDescriptorProvider;

impl ScenePluginDescriptorProvider for Text3dSceneDescriptorProvider {
    fn register_scene_descriptors(&self, registry: &mut ScenePluginDescriptorRegistry) {
        registry.insert(text_3d_scene_descriptor());
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Text3dSceneSchemaProvider;

impl SceneComponentSchemaProvider for Text3dSceneSchemaProvider {
    fn component_type(&self) -> &'static str {
        TEXT_3D_COMPONENT_TYPE
    }

    fn aliases(&self) -> &'static [&'static str] {
        &["Text3D"]
    }

    fn parse_yaml(&self, payload: serde_yaml::Mapping) -> Result<Value, serde_yaml::Error> {
        serde_yaml::to_value(serde_yaml::from_value::<Text3dDocument>(Value::Mapping(
            payload,
        ))?)
    }

    fn parse_payload_value(
        &self,
        payload: &Value,
    ) -> SceneDocumentResult<Box<dyn SceneComponentPayload>> {
        Ok(Box::new(parse_text_3d_payload(payload)?))
    }
}

#[derive(Default)]
pub struct Text3dPluginGraphProvider;

impl PluginComponentGraphProvider for Text3dPluginGraphProvider {
    fn provider_id(&self) -> &'static str {
        TEXT_3D_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        TEXT_3D_COMPONENT_TYPE
    }

    fn primary_render_layer(&self, _payload: &dyn SceneComponentPayload) -> Option<String> {
        None
    }

    fn add_references(&self, ctx: &mut PluginComponentGraphContext<'_>) {
        let Some(payload) = ctx.payload.as_any().downcast_ref::<Text3dDocument>() else {
            return;
        };
        ctx.add_external_ref(
            "font",
            SceneReferenceKind::UsesFont,
            SceneReferenceTargetKind::Font,
            &payload.font,
            true,
        );
    }
}
