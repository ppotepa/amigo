mod command;
mod document;
mod hydration;
mod support;

pub use command::*;
pub use document::*;
pub use hydration::*;

pub struct UiDocumentSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for UiDocumentSceneComponentSpec {
    const PLUGIN_ID: &'static str = support::UI_PLUGIN_ID;
    const COMPONENT_TYPE: &'static str = UI_DOCUMENT_COMPONENT_TYPE;

    type Payload = UiDocumentComponentDocument;
    type DescriptorProvider = UiDocumentSceneDescriptorProvider;
    type SchemaProvider = UiDocumentSceneSchemaProvider;
    type PluginHydrator = UiDocumentPluginComponentHydrator;
    type GraphProvider = UiDocumentPluginGraphProvider;
    type MetadataProvider = crate::UiDocumentComponentMetadataProvider;
}

pub struct UiThemeSetSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for UiThemeSetSceneComponentSpec {
    const PLUGIN_ID: &'static str = support::UI_PLUGIN_ID;
    const COMPONENT_TYPE: &'static str = UI_THEME_SET_COMPONENT_TYPE;

    type Payload = UiThemeSetComponentDocument;
    type DescriptorProvider = UiThemeSetSceneDescriptorProvider;
    type SchemaProvider = UiThemeSetSceneSchemaProvider;
    type PluginHydrator = UiThemeSetPluginComponentHydrator;
    type GraphProvider = UiThemeSetPluginGraphProvider;
    type MetadataProvider = crate::UiThemeSetComponentMetadataProvider;
}

pub struct UiModelBindingsSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for UiModelBindingsSceneComponentSpec {
    const PLUGIN_ID: &'static str = support::UI_PLUGIN_ID;
    const COMPONENT_TYPE: &'static str = UI_MODEL_BINDINGS_COMPONENT_TYPE;

    type Payload = UiModelBindingsComponentDocument;
    type DescriptorProvider = UiModelBindingsSceneDescriptorProvider;
    type SchemaProvider = UiModelBindingsSceneSchemaProvider;
    type PluginHydrator = UiModelBindingsPluginComponentHydrator;
    type GraphProvider = UiModelBindingsPluginGraphProvider;
    type MetadataProvider = crate::UiModelBindingsComponentMetadataProvider;
}
