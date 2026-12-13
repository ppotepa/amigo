mod command;
mod document;
mod hydration;
mod support;

pub use command::*;
pub use document::*;
pub use hydration::*;

pub struct EventPipelineSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for EventPipelineSceneComponentSpec {
    const PLUGIN_ID: &'static str = support::EVENT_PIPELINE_PLUGIN_ID;
    const COMPONENT_TYPE: &'static str = EVENT_PIPELINE_COMPONENT_TYPE;

    type Payload = EventPipelineDocument;
    type DescriptorProvider = EventPipelineSceneDescriptorProvider;
    type SchemaProvider = EventPipelineSceneSchemaProvider;
    type PluginHydrator = EventPipelinePluginComponentHydrator;
    type GraphProvider = EventPipelinePluginGraphProvider;
    type MetadataProvider = crate::EventPipelineComponentMetadataProvider;
}
