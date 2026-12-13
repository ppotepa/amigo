mod command;
mod document;
mod hydration;
mod support;

pub use command::*;
pub use document::*;
pub use hydration::*;

pub struct BehaviorSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for BehaviorSceneComponentSpec {
    const PLUGIN_ID: &'static str = support::BEHAVIOR_PLUGIN_ID;
    const COMPONENT_TYPE: &'static str = BEHAVIOR_COMPONENT_TYPE;

    type Payload = BehaviorDocument;
    type DescriptorProvider = BehaviorSceneDescriptorProvider;
    type SchemaProvider = BehaviorSceneSchemaProvider;
    type PluginHydrator = BehaviorPluginComponentHydrator;
    type GraphProvider = BehaviorPluginGraphProvider;
    type MetadataProvider = crate::BehaviorComponentMetadataProvider;
}
