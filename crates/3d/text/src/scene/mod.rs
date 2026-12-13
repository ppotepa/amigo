mod command;
mod document;
mod hydration;
mod support;

pub use command::*;
pub use document::*;
pub use hydration::*;

pub struct Text3dSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for Text3dSceneComponentSpec {
    const PLUGIN_ID: &'static str = support::TEXT_3D_PLUGIN_ID;
    const COMPONENT_TYPE: &'static str = TEXT_3D_COMPONENT_TYPE;

    type Payload = Text3dDocument;
    type DescriptorProvider = Text3dSceneDescriptorProvider;
    type SchemaProvider = Text3dSceneSchemaProvider;
    type PluginHydrator = Text3dPluginComponentHydrator;
    type GraphProvider = Text3dPluginGraphProvider;
    type MetadataProvider = crate::Text3dComponentMetadataProvider;
}
