use std::sync::Arc;

use amigo_assets::AssetKey;
use amigo_math::{Transform2, Vec2};
use amigo_scene::{PluginSceneCommand, PluginSceneCommandPayload, SceneAssetDependency};

pub const DEPTH_MAP_2D_PLUGIN_SCENE_COMMAND_TYPE: &str =
    "amigo.camera.focus-depth.scene-command.DepthMap2d";
pub const DEPTH_AUX_MAP_2D_PLUGIN_SCENE_COMMAND_TYPE: &str =
    "amigo.camera.focus-depth.scene-command.DepthAuxMap2d";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepthMapViewportFit2dSceneCommand {
    Fixed,
    Stretch,
    Contain,
    Cover,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DepthMap2dSceneCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub id: String,
    pub asset: AssetKey,
    pub size: Vec2,
    pub viewport_fit: DepthMapViewportFit2dSceneCommand,
    pub white_is_near: bool,
    pub z_index: f32,
    pub transform: Transform2,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DepthMap2dPluginSceneCommandPayload(pub DepthMap2dSceneCommand);

impl PluginSceneCommandPayload for DepthMap2dPluginSceneCommandPayload {
    fn command_type(&self) -> &'static str {
        DEPTH_MAP_2D_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<DepthMap2dSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }

    fn asset_dependencies(&self) -> Vec<SceneAssetDependency> {
        let command = &self.0;
        vec![SceneAssetDependency::new(
            command.source_mod.clone(),
            command.asset.clone(),
            "depth-maps",
            "depth-map-2d",
        )]
    }
}

pub fn depth_map_2d_plugin_scene_command(command: DepthMap2dSceneCommand) -> PluginSceneCommand {
    PluginSceneCommand::new(Arc::new(DepthMap2dPluginSceneCommandPayload(command)))
}

#[derive(Debug, Clone, PartialEq)]
pub struct DepthAuxMap2dChannelsSceneCommand {
    pub r: String,
    pub g: String,
    pub b: String,
    pub a: String,
}

impl Default for DepthAuxMap2dChannelsSceneCommand {
    fn default() -> Self {
        Self {
            r: "auxiliary_depth".to_owned(),
            g: "local_height".to_owned(),
            b: "occluder_strength".to_owned(),
            a: "valid_mask".to_owned(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DepthAuxMap2dSceneCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub id: String,
    pub asset: AssetKey,
    pub surface_asset: Option<AssetKey>,
    pub size: Vec2,
    pub viewport_fit: DepthMapViewportFit2dSceneCommand,
    pub channels: DepthAuxMap2dChannelsSceneCommand,
    pub z_index: f32,
    pub transform: Transform2,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DepthAuxMap2dPluginSceneCommandPayload(pub DepthAuxMap2dSceneCommand);

impl PluginSceneCommandPayload for DepthAuxMap2dPluginSceneCommandPayload {
    fn command_type(&self) -> &'static str {
        DEPTH_AUX_MAP_2D_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<DepthAuxMap2dSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }

    fn asset_dependencies(&self) -> Vec<SceneAssetDependency> {
        let command = &self.0;
        let mut dependencies = vec![SceneAssetDependency::new(
            command.source_mod.clone(),
            command.asset.clone(),
            "depth-maps",
            "depth-aux-map-2d",
        )];
        if let Some(surface_asset) = &command.surface_asset {
            dependencies.push(SceneAssetDependency::new(
                command.source_mod.clone(),
                surface_asset.clone(),
                "visual-maps",
                "image-2d",
            ));
        }
        dependencies
    }
}

pub fn depth_aux_map_2d_plugin_scene_command(
    command: DepthAuxMap2dSceneCommand,
) -> PluginSceneCommand {
    PluginSceneCommand::new(Arc::new(DepthAuxMap2dPluginSceneCommandPayload(command)))
}
