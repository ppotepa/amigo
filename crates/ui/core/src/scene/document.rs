use serde::{Deserialize, Serialize};
use serde_yaml::Value;

use amigo_plugin_api::PluginSceneComponentDescriptor;
use amigo_scene::{
    PluginComponentGraphContext, PluginComponentGraphProvider, SceneComponentPayload,
    SceneComponentSchemaProvider, SceneDocumentError, SceneDocumentResult,
    ScenePluginDescriptorProvider, ScenePluginDescriptorRegistry, SceneUiNodeComponentDocument,
    SceneUiTargetComponentDocument, SceneUiThemeComponentDocument,
};

use super::support::UI_PLUGIN_ID;

pub const UI_DOCUMENT_COMPONENT_TYPE: &str = "amigo.ui.UiDocument";
pub const UI_THEME_SET_COMPONENT_TYPE: &str = "amigo.ui.UiThemeSet";
pub const UI_MODEL_BINDINGS_COMPONENT_TYPE: &str = "amigo.ui.UiModelBindings";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UiDocumentComponentDocument {
    pub target: SceneUiTargetComponentDocument,
    pub root: SceneUiNodeComponentDocument,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UiThemeSetComponentDocument {
    #[serde(default)]
    pub active: Option<String>,
    pub themes: Vec<SceneUiThemeComponentDocument>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UiModelBindingsComponentDocument {
    #[serde(default)]
    pub bindings: Vec<SceneUiModelBindingDocument>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SceneUiModelBindingDocument {
    pub path: String,
    pub state: String,
    pub kind: SceneUiModelBindingKindDocument,
    #[serde(default)]
    pub format: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SceneUiModelBindingKindDocument {
    Text,
    Value,
    Height,
    Visible,
    Enabled,
    Selected,
    Options,
    Color,
    Background,
    Theme,
}

impl SceneComponentPayload for UiDocumentComponentDocument {
    fn component_type(&self) -> &'static str {
        UI_DOCUMENT_COMPONENT_TYPE
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

pub fn parse_ui_document_payload(
    payload: &Value,
) -> SceneDocumentResult<UiDocumentComponentDocument> {
    serde_yaml::from_value::<UiDocumentComponentDocument>(payload.clone())
        .map_err(|source| SceneDocumentError::Parse { path: None, source })
}

pub fn ui_document_scene_descriptor() -> PluginSceneComponentDescriptor {
    PluginSceneComponentDescriptor::new(UI_DOCUMENT_COMPONENT_TYPE, "ui", "UiDocument")
}

#[derive(Default)]
pub struct UiDocumentSceneDescriptorProvider;

impl ScenePluginDescriptorProvider for UiDocumentSceneDescriptorProvider {
    fn register_scene_descriptors(&self, registry: &mut ScenePluginDescriptorRegistry) {
        registry.insert(ui_document_scene_descriptor());
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct UiDocumentSceneSchemaProvider;

impl SceneComponentSchemaProvider for UiDocumentSceneSchemaProvider {
    fn component_type(&self) -> &'static str {
        UI_DOCUMENT_COMPONENT_TYPE
    }

    fn aliases(&self) -> &'static [&'static str] {
        &["UiDocument"]
    }

    fn parse_yaml(&self, payload: serde_yaml::Mapping) -> Result<Value, serde_yaml::Error> {
        serde_yaml::to_value(serde_yaml::from_value::<UiDocumentComponentDocument>(
            Value::Mapping(payload),
        )?)
    }

    fn parse_payload_value(
        &self,
        payload: &Value,
    ) -> SceneDocumentResult<Box<dyn SceneComponentPayload>> {
        Ok(Box::new(parse_ui_document_payload(payload)?))
    }
}

#[derive(Default)]
pub struct UiDocumentPluginGraphProvider;

impl PluginComponentGraphProvider for UiDocumentPluginGraphProvider {
    fn provider_id(&self) -> &'static str {
        UI_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        UI_DOCUMENT_COMPONENT_TYPE
    }

    fn primary_render_layer(&self, _payload: &dyn SceneComponentPayload) -> Option<String> {
        None
    }

    fn add_references(&self, _ctx: &mut PluginComponentGraphContext<'_>) {}
}
impl SceneComponentPayload for UiThemeSetComponentDocument {
    fn component_type(&self) -> &'static str {
        UI_THEME_SET_COMPONENT_TYPE
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

pub fn parse_ui_theme_set_payload(
    payload: &Value,
) -> SceneDocumentResult<UiThemeSetComponentDocument> {
    serde_yaml::from_value::<UiThemeSetComponentDocument>(payload.clone())
        .map_err(|source| SceneDocumentError::Parse { path: None, source })
}

pub fn ui_theme_set_scene_descriptor() -> PluginSceneComponentDescriptor {
    PluginSceneComponentDescriptor::new(UI_THEME_SET_COMPONENT_TYPE, "ui", "UiThemeSet")
}

#[derive(Default)]
pub struct UiThemeSetSceneDescriptorProvider;

impl ScenePluginDescriptorProvider for UiThemeSetSceneDescriptorProvider {
    fn register_scene_descriptors(&self, registry: &mut ScenePluginDescriptorRegistry) {
        registry.insert(ui_theme_set_scene_descriptor());
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct UiThemeSetSceneSchemaProvider;

impl SceneComponentSchemaProvider for UiThemeSetSceneSchemaProvider {
    fn component_type(&self) -> &'static str {
        UI_THEME_SET_COMPONENT_TYPE
    }

    fn aliases(&self) -> &'static [&'static str] {
        &["UiThemeSet"]
    }

    fn parse_yaml(&self, payload: serde_yaml::Mapping) -> Result<Value, serde_yaml::Error> {
        serde_yaml::to_value(serde_yaml::from_value::<UiThemeSetComponentDocument>(
            Value::Mapping(payload),
        )?)
    }

    fn parse_payload_value(
        &self,
        payload: &Value,
    ) -> SceneDocumentResult<Box<dyn SceneComponentPayload>> {
        Ok(Box::new(parse_ui_theme_set_payload(payload)?))
    }
}

#[derive(Default)]
pub struct UiThemeSetPluginGraphProvider;

impl PluginComponentGraphProvider for UiThemeSetPluginGraphProvider {
    fn provider_id(&self) -> &'static str {
        UI_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        UI_THEME_SET_COMPONENT_TYPE
    }

    fn primary_render_layer(&self, _payload: &dyn SceneComponentPayload) -> Option<String> {
        None
    }

    fn add_references(&self, _ctx: &mut PluginComponentGraphContext<'_>) {}
}
impl SceneComponentPayload for UiModelBindingsComponentDocument {
    fn component_type(&self) -> &'static str {
        UI_MODEL_BINDINGS_COMPONENT_TYPE
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

pub fn parse_ui_model_bindings_payload(
    payload: &Value,
) -> SceneDocumentResult<UiModelBindingsComponentDocument> {
    serde_yaml::from_value::<UiModelBindingsComponentDocument>(payload.clone())
        .map_err(|source| SceneDocumentError::Parse { path: None, source })
}

pub fn ui_model_bindings_scene_descriptor() -> PluginSceneComponentDescriptor {
    PluginSceneComponentDescriptor::new(UI_MODEL_BINDINGS_COMPONENT_TYPE, "ui", "UiModelBindings")
}

#[derive(Default)]
pub struct UiModelBindingsSceneDescriptorProvider;

impl ScenePluginDescriptorProvider for UiModelBindingsSceneDescriptorProvider {
    fn register_scene_descriptors(&self, registry: &mut ScenePluginDescriptorRegistry) {
        registry.insert(ui_model_bindings_scene_descriptor());
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct UiModelBindingsSceneSchemaProvider;

impl SceneComponentSchemaProvider for UiModelBindingsSceneSchemaProvider {
    fn component_type(&self) -> &'static str {
        UI_MODEL_BINDINGS_COMPONENT_TYPE
    }

    fn aliases(&self) -> &'static [&'static str] {
        &["UiModelBindings"]
    }

    fn parse_yaml(&self, payload: serde_yaml::Mapping) -> Result<Value, serde_yaml::Error> {
        serde_yaml::to_value(serde_yaml::from_value::<UiModelBindingsComponentDocument>(
            Value::Mapping(payload),
        )?)
    }

    fn parse_payload_value(
        &self,
        payload: &Value,
    ) -> SceneDocumentResult<Box<dyn SceneComponentPayload>> {
        Ok(Box::new(parse_ui_model_bindings_payload(payload)?))
    }
}

#[derive(Default)]
pub struct UiModelBindingsPluginGraphProvider;

impl PluginComponentGraphProvider for UiModelBindingsPluginGraphProvider {
    fn provider_id(&self) -> &'static str {
        UI_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        UI_MODEL_BINDINGS_COMPONENT_TYPE
    }

    fn primary_render_layer(&self, _payload: &dyn SceneComponentPayload) -> Option<String> {
        None
    }

    fn add_references(&self, _ctx: &mut PluginComponentGraphContext<'_>) {}
}
