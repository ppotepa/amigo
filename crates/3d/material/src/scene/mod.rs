mod command;
mod document;
mod hydration;
mod support;

pub use command::*;
pub use document::*;
pub use hydration::*;

pub struct Material3dSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for Material3dSceneComponentSpec {
    const PLUGIN_ID: &'static str = support::MATERIAL_3D_PLUGIN_ID;
    const COMPONENT_TYPE: &'static str = MATERIAL_3D_COMPONENT_TYPE;

    type Payload = Material3dDocument;
    type DescriptorProvider = Material3dSceneDescriptorProvider;
    type SchemaProvider = Material3dSceneSchemaProvider;
    type PluginHydrator = Material3dPluginComponentHydrator;
    type GraphProvider = Material3dPluginGraphProvider;
    type MetadataProvider = crate::Material3dComponentMetadataProvider;
}
