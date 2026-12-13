use amigo_assets::AssetKey;
use amigo_math::Transform3;
use amigo_scene::{PluginSceneCommand, PluginSceneCommandPayload, SceneAssetDependency};

pub const MESH_3D_PLUGIN_SCENE_COMMAND_TYPE: &str = "amigo.rendering.3d.scene-command.Mesh3d";
pub const MESH_ANIMATION_3D_PLUGIN_SCENE_COMMAND_TYPE: &str =
    "amigo.rendering.3d.scene-command.MeshAnimation3d";

#[derive(Debug, Clone, PartialEq)]
pub struct Mesh3dSceneCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub mesh_asset: AssetKey,
    pub transform: Transform3,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Mesh3dPluginSceneCommandPayload(pub Mesh3dSceneCommand);

impl PluginSceneCommandPayload for Mesh3dPluginSceneCommandPayload {
    fn command_type(&self) -> &'static str {
        MESH_3D_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<Mesh3dSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }

    fn asset_dependencies(&self) -> Vec<SceneAssetDependency> {
        let command = &self.0;
        vec![SceneAssetDependency::new(
            command.source_mod.clone(),
            command.mesh_asset.clone(),
            "meshes",
            "mesh-3d",
        )]
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MeshAnimation3dSceneCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub clip: String,
    pub speed: f32,
    pub looped: bool,
    pub sample_fps: Option<f32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MeshAnimation3dPluginSceneCommandPayload(pub MeshAnimation3dSceneCommand);

impl PluginSceneCommandPayload for MeshAnimation3dPluginSceneCommandPayload {
    fn command_type(&self) -> &'static str {
        MESH_ANIMATION_3D_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<MeshAnimation3dSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }

    fn asset_dependencies(&self) -> Vec<SceneAssetDependency> {
        Vec::new()
    }
}

pub fn mesh_animation_3d_plugin_scene_command(
    command: MeshAnimation3dSceneCommand,
) -> PluginSceneCommand {
    PluginSceneCommand::new(std::sync::Arc::new(
        MeshAnimation3dPluginSceneCommandPayload(command),
    ))
}

pub fn mesh_3d_plugin_scene_command(command: Mesh3dSceneCommand) -> PluginSceneCommand {
    PluginSceneCommand::new(std::sync::Arc::new(Mesh3dPluginSceneCommandPayload(
        command,
    )))
}

impl Mesh3dSceneCommand {
    pub fn new(
        source_mod: impl Into<String>,
        entity_name: impl Into<String>,
        mesh_asset: AssetKey,
    ) -> Self {
        Self {
            source_mod: source_mod.into(),
            entity_name: entity_name.into(),
            mesh_asset,
            transform: Transform3::default(),
        }
    }
}
