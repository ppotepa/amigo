mod command;
mod document;
mod hydration;
mod support;

pub use command::*;
pub use document::*;
pub use hydration::*;

pub struct Mesh3dSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for Mesh3dSceneComponentSpec {
    const PLUGIN_ID: &'static str = support::MESH_3D_PLUGIN_ID;
    const COMPONENT_TYPE: &'static str = MESH_3D_COMPONENT_TYPE;

    type Payload = Mesh3dDocument;
    type DescriptorProvider = Mesh3dSceneDescriptorProvider;
    type SchemaProvider = Mesh3dSceneSchemaProvider;
    type PluginHydrator = Mesh3dPluginComponentHydrator;
    type GraphProvider = Mesh3dPluginGraphProvider;
    type MetadataProvider = crate::Mesh3dComponentMetadataProvider;
}
