use amigo_assets::AssetKey;
use amigo_math::ColorRgba;
use amigo_scene::{PluginSceneCommand, PluginSceneCommandPayload, SceneAssetDependency};

pub const MATERIAL_3D_PLUGIN_SCENE_COMMAND_TYPE: &str =
    "amigo.rendering.3d.scene-command.Material3d";

#[derive(Debug, Clone, PartialEq)]
pub struct Material3dSceneCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub label: String,
    pub albedo: ColorRgba,
    pub source: Option<AssetKey>,
    pub render_order: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Material3dPluginSceneCommandPayload(pub Material3dSceneCommand);

impl PluginSceneCommandPayload for Material3dPluginSceneCommandPayload {
    fn command_type(&self) -> &'static str {
        MATERIAL_3D_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<Material3dSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }

    fn asset_dependencies(&self) -> Vec<SceneAssetDependency> {
        let command = &self.0;
        command
            .source
            .as_ref()
            .map(|source| {
                vec![SceneAssetDependency::new(
                    command.source_mod.clone(),
                    source.clone(),
                    "materials",
                    "material-3d",
                )]
            })
            .unwrap_or_default()
    }
}

pub fn material_3d_plugin_scene_command(command: Material3dSceneCommand) -> PluginSceneCommand {
    PluginSceneCommand::new(std::sync::Arc::new(Material3dPluginSceneCommandPayload(
        command,
    )))
}

impl Material3dSceneCommand {
    pub fn new(
        source_mod: impl Into<String>,
        entity_name: impl Into<String>,
        label: impl Into<String>,
        source: Option<AssetKey>,
    ) -> Self {
        Self {
            source_mod: source_mod.into(),
            entity_name: entity_name.into(),
            label: label.into(),
            albedo: ColorRgba::WHITE,
            source,
            render_order: 0,
        }
    }
}
