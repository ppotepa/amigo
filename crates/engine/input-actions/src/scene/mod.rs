mod command;
mod document;
mod hydration;
mod support;

pub use command::*;
pub use document::*;
pub use hydration::*;

pub struct InputActionMapSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for InputActionMapSceneComponentSpec {
    const PLUGIN_ID: &'static str = support::INPUT_ACTIONS_PLUGIN_ID;
    const COMPONENT_TYPE: &'static str = INPUT_ACTION_MAP_COMPONENT_TYPE;

    type Payload = InputActionMapDocument;
    type DescriptorProvider = InputActionMapSceneDescriptorProvider;
    type SchemaProvider = InputActionMapSceneSchemaProvider;
    type PluginHydrator = InputActionMapPluginComponentHydrator;
    type GraphProvider = InputActionMapPluginGraphProvider;
    type MetadataProvider = crate::InputActionMapComponentMetadataProvider;
}
