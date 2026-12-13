use std::sync::Arc;

use amigo_assets::AssetKey;
use amigo_math::Vec2;
use amigo_scene::{PluginSceneCommand, PluginSceneCommandPayload, SceneAssetDependency};

pub const TILEMAP_2D_PLUGIN_SCENE_COMMAND_TYPE: &str =
    "amigo.gfx.tilemap-2d.scene-command.TileMap2d";

#[derive(Debug, Clone, PartialEq)]
pub struct TileMap2dSceneCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub render_layer: String,
    pub tileset: AssetKey,
    pub ruleset: Option<AssetKey>,
    pub tile_size: Vec2,
    pub grid: Vec<String>,
    pub depth_fill_rows: usize,
    pub z_index: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TileMap2dPluginSceneCommandPayload(pub TileMap2dSceneCommand);

impl PluginSceneCommandPayload for TileMap2dPluginSceneCommandPayload {
    fn command_type(&self) -> &'static str {
        TILEMAP_2D_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<TileMap2dSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }

    fn asset_dependencies(&self) -> Vec<SceneAssetDependency> {
        let command = &self.0;
        let mut dependencies = vec![SceneAssetDependency::new(
            command.source_mod.clone(),
            command.tileset.clone(),
            "tilemaps",
            "tilemap-2d",
        )];
        if let Some(ruleset) = &command.ruleset {
            dependencies.push(SceneAssetDependency::new(
                command.source_mod.clone(),
                ruleset.clone(),
                "tilemaps",
                "tile-ruleset-2d",
            ));
        }
        if let Some(sprite_sheet) = command
            .tileset
            .as_str()
            .split_once("/tilesets/")
            .map(|(sprite_sheet, _)| AssetKey::new(sprite_sheet.to_owned()))
        {
            dependencies.push(SceneAssetDependency::new(
                command.source_mod.clone(),
                sprite_sheet,
                "spritesheets",
                "sprite-sheet-2d",
            ));
        }
        dependencies
    }
}

pub fn tilemap_2d_plugin_scene_command(command: TileMap2dSceneCommand) -> PluginSceneCommand {
    PluginSceneCommand::new(Arc::new(TileMap2dPluginSceneCommandPayload(command)))
}

impl TileMap2dSceneCommand {
    pub fn new(
        source_mod: impl Into<String>,
        entity_name: impl Into<String>,
        tileset: AssetKey,
        tile_size: Vec2,
        grid: Vec<String>,
    ) -> Self {
        Self {
            source_mod: source_mod.into(),
            entity_name: entity_name.into(),
            render_layer: "default".to_owned(),
            tileset,
            ruleset: None,
            tile_size,
            grid,
            depth_fill_rows: 0,
            z_index: 0.0,
        }
    }
}
