use amigo_assets::AssetKey;
use amigo_math::Transform3;
use amigo_scene::{PluginSceneCommand, PluginSceneCommandPayload, SceneAssetDependency};

pub const TEXT_3D_PLUGIN_SCENE_COMMAND_TYPE: &str = "amigo.rendering.3d.scene-command.Text3d";

#[derive(Debug, Clone, PartialEq)]
pub struct Text3dSceneCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub content: String,
    pub font: AssetKey,
    pub size: f32,
    pub transform: Transform3,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Text3dPluginSceneCommandPayload(pub Text3dSceneCommand);

impl PluginSceneCommandPayload for Text3dPluginSceneCommandPayload {
    fn command_type(&self) -> &'static str {
        TEXT_3D_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<Text3dSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }

    fn asset_dependencies(&self) -> Vec<SceneAssetDependency> {
        let command = &self.0;
        vec![SceneAssetDependency::new(
            command.source_mod.clone(),
            command.font.clone(),
            "fonts",
            "font-3d",
        )]
    }
}

pub fn text_3d_plugin_scene_command(command: Text3dSceneCommand) -> PluginSceneCommand {
    PluginSceneCommand::new(std::sync::Arc::new(Text3dPluginSceneCommandPayload(
        command,
    )))
}

impl Text3dSceneCommand {
    pub fn new(
        source_mod: impl Into<String>,
        entity_name: impl Into<String>,
        content: impl Into<String>,
        font: AssetKey,
        size: f32,
    ) -> Self {
        Self {
            source_mod: source_mod.into(),
            entity_name: entity_name.into(),
            content: content.into(),
            font,
            size,
            transform: Transform3::default(),
        }
    }
}
