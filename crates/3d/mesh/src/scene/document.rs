use serde::{Deserialize, Serialize};
use serde_yaml::Value;

use amigo_plugin_api::PluginSceneComponentDescriptor;
use amigo_scene::{
    PluginComponentGraphContext, PluginComponentGraphProvider, SceneComponentPayload,
    SceneComponentSchemaProvider, SceneDocumentError, SceneDocumentResult,
    ScenePluginDescriptorProvider, ScenePluginDescriptorRegistry, SceneReferenceKind,
    SceneReferenceTargetKind,
};

use super::support::MESH_3D_PLUGIN_ID;

pub const MESH_3D_COMPONENT_TYPE: &str = "amigo.3d.mesh.Mesh3D";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Mesh3dDocument {
    pub mesh: String,
}

impl SceneComponentPayload for Mesh3dDocument {
    fn component_type(&self) -> &'static str {
        MESH_3D_COMPONENT_TYPE
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

pub fn parse_mesh_3d_payload(payload: &Value) -> SceneDocumentResult<Mesh3dDocument> {
    serde_yaml::from_value::<Mesh3dDocument>(payload.clone())
        .map_err(|source| SceneDocumentError::Parse { path: None, source })
}

pub fn mesh_3d_scene_descriptor() -> PluginSceneComponentDescriptor {
    PluginSceneComponentDescriptor::new(MESH_3D_COMPONENT_TYPE, "render3d", "Mesh3D")
}

#[derive(Default)]
pub struct Mesh3dSceneDescriptorProvider;

impl ScenePluginDescriptorProvider for Mesh3dSceneDescriptorProvider {
    fn register_scene_descriptors(&self, registry: &mut ScenePluginDescriptorRegistry) {
        registry.insert(mesh_3d_scene_descriptor());
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Mesh3dSceneSchemaProvider;

impl SceneComponentSchemaProvider for Mesh3dSceneSchemaProvider {
    fn component_type(&self) -> &'static str {
        MESH_3D_COMPONENT_TYPE
    }

    fn aliases(&self) -> &'static [&'static str] {
        &["Mesh3D"]
    }

    fn parse_yaml(&self, payload: serde_yaml::Mapping) -> Result<Value, serde_yaml::Error> {
        serde_yaml::to_value(serde_yaml::from_value::<Mesh3dDocument>(Value::Mapping(
            payload,
        ))?)
    }

    fn parse_payload_value(
        &self,
        payload: &Value,
    ) -> SceneDocumentResult<Box<dyn SceneComponentPayload>> {
        Ok(Box::new(parse_mesh_3d_payload(payload)?))
    }
}

#[derive(Default)]
pub struct Mesh3dPluginGraphProvider;

impl PluginComponentGraphProvider for Mesh3dPluginGraphProvider {
    fn provider_id(&self) -> &'static str {
        MESH_3D_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        MESH_3D_COMPONENT_TYPE
    }

    fn primary_render_layer(&self, _payload: &dyn SceneComponentPayload) -> Option<String> {
        None
    }

    fn add_references(&self, ctx: &mut PluginComponentGraphContext<'_>) {
        let Some(payload) = ctx.payload.as_any().downcast_ref::<Mesh3dDocument>() else {
            return;
        };
        ctx.add_external_ref(
            "mesh",
            SceneReferenceKind::UsesMesh,
            SceneReferenceTargetKind::Mesh,
            &payload.mesh,
            true,
        );
    }
}
