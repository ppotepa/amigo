use std::sync::Arc;

use amigo_2d_spatial::LayeredImageViewportFit2dSceneCommand;
use amigo_assets::AssetKey;
use amigo_material_api::VisualMaps2dSceneCommand;
use amigo_math::{Transform2, Vec2};
use amigo_scene::{PluginSceneCommand, PluginSceneCommandPayload, SceneAssetDependency};

pub const LAYERED_IMAGE_2D_PLUGIN_SCENE_COMMAND_TYPE: &str =
    "amigo.gfx.layered-image-2d.scene-command.LayeredImage2d";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayeredImageBlendMode2dSceneCommand {
    Alpha,
    Additive,
    Screen,
    Multiply,
    Lighten,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayeredImageLayerOverrideSceneCommand {
    pub id: String,
    pub opacity: Option<f32>,
    pub enabled: Option<bool>,
    pub blend_mode: Option<LayeredImageBlendMode2dSceneCommand>,
    pub visual_maps: Option<VisualMaps2dSceneCommand>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayeredImage2dSceneCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub render_layer: String,
    pub asset: AssetKey,
    pub size: Vec2,
    pub base_opacity: f32,
    pub viewport_fit: LayeredImageViewportFit2dSceneCommand,
    pub visual_maps: Option<VisualMaps2dSceneCommand>,
    pub z_index: f32,
    pub transform: Transform2,
    pub layer_overrides: Vec<LayeredImageLayerOverrideSceneCommand>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayeredImage2dPluginSceneCommandPayload(pub LayeredImage2dSceneCommand);

impl PluginSceneCommandPayload for LayeredImage2dPluginSceneCommandPayload {
    fn command_type(&self) -> &'static str {
        LAYERED_IMAGE_2D_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<LayeredImage2dSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }

    fn asset_dependencies(&self) -> Vec<SceneAssetDependency> {
        let command = &self.0;
        let mut dependencies = vec![SceneAssetDependency::new(
            command.source_mod.clone(),
            command.asset.clone(),
            "layered-images",
            "layered-image-2d",
        )];
        let visual_maps = command.visual_maps.iter().chain(
            command
                .layer_overrides
                .iter()
                .filter_map(|override_| override_.visual_maps.as_ref()),
        );
        for maps in visual_maps {
            for asset in maps.map_assets() {
                dependencies.push(SceneAssetDependency::new(
                    command.source_mod.clone(),
                    asset.clone(),
                    "visual-maps",
                    "image-2d",
                ));
            }
        }
        dependencies
    }
}

pub fn layered_image_2d_plugin_scene_command(
    command: LayeredImage2dSceneCommand,
) -> PluginSceneCommand {
    PluginSceneCommand::new(Arc::new(LayeredImage2dPluginSceneCommandPayload(command)))
}

impl LayeredImage2dSceneCommand {
    pub fn new(
        source_mod: impl Into<String>,
        entity_name: impl Into<String>,
        asset: AssetKey,
        size: Vec2,
    ) -> Self {
        Self {
            source_mod: source_mod.into(),
            entity_name: entity_name.into(),
            render_layer: "default".to_owned(),
            asset,
            size,
            base_opacity: 1.0,
            viewport_fit: LayeredImageViewportFit2dSceneCommand::Fixed,
            visual_maps: None,
            z_index: 0.0,
            transform: Transform2::default(),
            layer_overrides: Vec::new(),
        }
    }
}
