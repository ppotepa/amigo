use amigo_assets::AssetKey;
use amigo_scene::{
    PluginSceneCommand, PluginSceneCommandPayload, SceneAssetDependency, SceneUiNode,
    SceneUiNodeKind, SceneUiTheme,
};

pub const UI_DOCUMENT_PLUGIN_SCENE_COMMAND_TYPE: &str = "amigo.ui.scene-command.UiDocument";
pub const UI_THEME_SET_PLUGIN_SCENE_COMMAND_TYPE: &str = "amigo.ui.scene-command.UiThemeSet";
pub const UI_MODEL_BINDINGS_PLUGIN_SCENE_COMMAND_TYPE: &str =
    "amigo.ui.scene-command.UiModelBindings";

#[derive(Debug, Clone, PartialEq)]
pub struct UiSceneCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub document: amigo_scene::SceneUiDocument,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UiThemeSetSceneCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub active: Option<String>,
    pub themes: Vec<SceneUiTheme>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiModelBindingsSceneCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub bindings: Vec<UiModelBindingSceneCommand>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiModelBindingSceneCommand {
    pub path: String,
    pub state_key: String,
    pub kind: UiModelBindingKindSceneCommand,
    pub format: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiModelBindingKindSceneCommand {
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

#[derive(Debug, Clone, PartialEq)]
pub struct UiModelBindingsSceneCommandPluginPayload(pub UiModelBindingsSceneCommand);

impl PluginSceneCommandPayload for UiModelBindingsSceneCommandPluginPayload {
    fn command_type(&self) -> &'static str {
        UI_MODEL_BINDINGS_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<UiModelBindingsSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }
}

pub fn ui_model_bindings_plugin_scene_command(
    command: UiModelBindingsSceneCommand,
) -> PluginSceneCommand {
    PluginSceneCommand::new(std::sync::Arc::new(
        UiModelBindingsSceneCommandPluginPayload(command),
    ))
}

#[derive(Debug, Clone, PartialEq)]
pub struct UiSceneCommandPluginPayload(pub UiSceneCommand);

impl PluginSceneCommandPayload for UiSceneCommandPluginPayload {
    fn command_type(&self) -> &'static str {
        UI_DOCUMENT_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<UiSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }

    fn asset_dependencies(&self) -> Vec<SceneAssetDependency> {
        let command = &self.0;
        let mut dependencies = Vec::new();
        push_ui_node_font_dependencies(
            &mut dependencies,
            &command.source_mod,
            &command.document.root,
        );
        dependencies
    }
}

pub fn ui_document_plugin_scene_command(command: UiSceneCommand) -> PluginSceneCommand {
    PluginSceneCommand::new(std::sync::Arc::new(UiSceneCommandPluginPayload(command)))
}

#[derive(Debug, Clone, PartialEq)]
pub struct UiThemeSetSceneCommandPluginPayload(pub UiThemeSetSceneCommand);

impl PluginSceneCommandPayload for UiThemeSetSceneCommandPluginPayload {
    fn command_type(&self) -> &'static str {
        UI_THEME_SET_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<UiThemeSetSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }
}

pub fn ui_theme_set_plugin_scene_command(command: UiThemeSetSceneCommand) -> PluginSceneCommand {
    PluginSceneCommand::new(std::sync::Arc::new(UiThemeSetSceneCommandPluginPayload(
        command,
    )))
}

fn push_ui_node_font_dependencies(
    dependencies: &mut Vec<SceneAssetDependency>,
    source_mod: &str,
    node: &SceneUiNode,
) {
    if let Some(font) = ui_node_font(&node.kind) {
        dependencies.push(SceneAssetDependency::new(
            source_mod.to_owned(),
            font.clone(),
            "fonts",
            "font-2d",
        ));
    }
    for child in &node.children {
        push_ui_node_font_dependencies(dependencies, source_mod, child);
    }
}

fn ui_node_font(kind: &SceneUiNodeKind) -> Option<&AssetKey> {
    match kind {
        SceneUiNodeKind::GroupBox { font, .. }
        | SceneUiNodeKind::Text { font, .. }
        | SceneUiNodeKind::Button { font, .. }
        | SceneUiNodeKind::Toggle { font, .. }
        | SceneUiNodeKind::OptionSet { font, .. }
        | SceneUiNodeKind::Dropdown { font, .. }
        | SceneUiNodeKind::TabView { font, .. } => font.as_ref(),
        _ => None,
    }
}
