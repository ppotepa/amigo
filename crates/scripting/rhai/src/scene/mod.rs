mod command;
mod document;
mod hydration;
mod support;

pub use command::*;
pub use document::*;
pub use hydration::*;

pub struct ScriptComponentSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for ScriptComponentSceneComponentSpec {
    const PLUGIN_ID: &'static str = support::RHAI_PLUGIN_ID;
    const COMPONENT_TYPE: &'static str = SCRIPT_COMPONENT_COMPONENT_TYPE;
    const SEMANTIC_CLASS: amigo_scene::SceneComponentSemanticClass =
        amigo_scene::SceneComponentSemanticClass::Script;

    type Payload = ScriptComponentDocument;
    type DescriptorProvider = ScriptComponentSceneDescriptorProvider;
    type SchemaProvider = ScriptComponentSceneSchemaProvider;
    type PluginHydrator = ScriptComponentPluginComponentHydrator;
    type GraphProvider = ScriptComponentPluginGraphProvider;
    type MetadataProvider = crate::ScriptComponentMetadataProvider;
}
