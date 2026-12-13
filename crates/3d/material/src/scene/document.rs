use serde::{Deserialize, Serialize};
use serde_yaml::Value;

use amigo_plugin_api::PluginSceneComponentDescriptor;
use amigo_scene::{
    PluginComponentGraphContext, PluginComponentGraphProvider, SceneComponentPayload,
    SceneComponentSchemaProvider, SceneDocumentError, SceneDocumentResult,
    ScenePluginDescriptorProvider, ScenePluginDescriptorRegistry, SceneReferenceKind,
    SceneReferenceTargetKind,
};

use super::support::MATERIAL_3D_PLUGIN_ID;

pub const MATERIAL_3D_COMPONENT_TYPE: &str = "amigo.3d.material.Material3D";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Material3dDocument {
    pub label: String,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub albedo: Option<String>,
    #[serde(default)]
    pub render_order: i32,
}

impl SceneComponentPayload for Material3dDocument {
    fn component_type(&self) -> &'static str {
        MATERIAL_3D_COMPONENT_TYPE
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

pub fn parse_material_3d_payload(payload: &Value) -> SceneDocumentResult<Material3dDocument> {
    serde_yaml::from_value::<Material3dDocument>(payload.clone())
        .map_err(|source| SceneDocumentError::Parse { path: None, source })
}

pub fn material_3d_scene_descriptor() -> PluginSceneComponentDescriptor {
    PluginSceneComponentDescriptor::new(MATERIAL_3D_COMPONENT_TYPE, "render3d", "Material3D")
}

#[derive(Default)]
pub struct Material3dSceneDescriptorProvider;

impl ScenePluginDescriptorProvider for Material3dSceneDescriptorProvider {
    fn register_scene_descriptors(&self, registry: &mut ScenePluginDescriptorRegistry) {
        registry.insert(material_3d_scene_descriptor());
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Material3dSceneSchemaProvider;

impl SceneComponentSchemaProvider for Material3dSceneSchemaProvider {
    fn component_type(&self) -> &'static str {
        MATERIAL_3D_COMPONENT_TYPE
    }

    fn aliases(&self) -> &'static [&'static str] {
        &["Material3D"]
    }

    fn parse_yaml(&self, payload: serde_yaml::Mapping) -> Result<Value, serde_yaml::Error> {
        serde_yaml::to_value(serde_yaml::from_value::<Material3dDocument>(
            Value::Mapping(payload),
        )?)
    }

    fn parse_payload_value(
        &self,
        payload: &Value,
    ) -> SceneDocumentResult<Box<dyn SceneComponentPayload>> {
        Ok(Box::new(parse_material_3d_payload(payload)?))
    }
}

#[derive(Default)]
pub struct Material3dPluginGraphProvider;

impl PluginComponentGraphProvider for Material3dPluginGraphProvider {
    fn provider_id(&self) -> &'static str {
        MATERIAL_3D_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        MATERIAL_3D_COMPONENT_TYPE
    }

    fn primary_render_layer(&self, _payload: &dyn SceneComponentPayload) -> Option<String> {
        None
    }

    fn add_references(&self, ctx: &mut PluginComponentGraphContext<'_>) {
        let Some(payload) = ctx.payload.as_any().downcast_ref::<Material3dDocument>() else {
            return;
        };
        if let Some(source) = &payload.source {
            ctx.add_external_ref(
                "source",
                SceneReferenceKind::UsesMaterial,
                SceneReferenceTargetKind::Material,
                source,
                false,
            );
        }
        if let Some(albedo) = &payload.albedo {
            ctx.add_external_ref(
                "albedo",
                SceneReferenceKind::UsesAsset,
                SceneReferenceTargetKind::Asset,
                albedo,
                false,
            );
        }
    }
}
