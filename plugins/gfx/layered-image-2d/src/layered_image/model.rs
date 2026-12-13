use amigo_assets::AssetKey;
use amigo_math::{Transform2, Vec2};
use amigo_render_api::LayeredImageBlendMode2d;
use amigo_scene::SceneEntityId;

pub fn parse_blend_mode_strict(value: &str) -> Option<LayeredImageBlendMode2d> {
    match value.trim().to_ascii_lowercase().as_str() {
        "alpha" => Some(LayeredImageBlendMode2d::Alpha),
        "add" | "additive" => Some(LayeredImageBlendMode2d::Additive),
        "screen" => Some(LayeredImageBlendMode2d::Screen),
        "multiply" => Some(LayeredImageBlendMode2d::Multiply),
        "lighten" => Some(LayeredImageBlendMode2d::Lighten),
        _ => None,
    }
}

pub fn blend_mode_name(mode: LayeredImageBlendMode2d) -> &'static str {
    match mode {
        LayeredImageBlendMode2d::Alpha => "alpha",
        LayeredImageBlendMode2d::Additive => "additive",
        LayeredImageBlendMode2d::Screen => "screen",
        LayeredImageBlendMode2d::Multiply => "multiply",
        LayeredImageBlendMode2d::Lighten => "lighten",
    }
}

impl From<crate::LayeredImageBlendMode2dSceneCommand> for LayeredImageBlendMode2d {
    fn from(value: crate::LayeredImageBlendMode2dSceneCommand) -> Self {
        match value {
            crate::LayeredImageBlendMode2dSceneCommand::Alpha => Self::Alpha,
            crate::LayeredImageBlendMode2dSceneCommand::Additive => Self::Additive,
            crate::LayeredImageBlendMode2dSceneCommand::Screen => Self::Screen,
            crate::LayeredImageBlendMode2dSceneCommand::Multiply => Self::Multiply,
            crate::LayeredImageBlendMode2dSceneCommand::Lighten => Self::Lighten,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayeredImageViewportFit2d {
    Fixed,
    Stretch,
    Contain,
    Cover,
}

impl From<amigo_2d_spatial::LayeredImageViewportFit2dSceneCommand> for LayeredImageViewportFit2d {
    fn from(value: amigo_2d_spatial::LayeredImageViewportFit2dSceneCommand) -> Self {
        match value {
            amigo_2d_spatial::LayeredImageViewportFit2dSceneCommand::Fixed => Self::Fixed,
            amigo_2d_spatial::LayeredImageViewportFit2dSceneCommand::Stretch => Self::Stretch,
            amigo_2d_spatial::LayeredImageViewportFit2dSceneCommand::Contain => Self::Contain,
            amigo_2d_spatial::LayeredImageViewportFit2dSceneCommand::Cover => Self::Cover,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayeredImageLayerOverride {
    pub id: String,
    pub opacity: Option<f32>,
    pub enabled: Option<bool>,
    pub blend_mode: Option<LayeredImageBlendMode2d>,
    pub visual_maps: Option<amigo_material_api::VisualMaps2dSceneCommand>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayeredImageInstance {
    pub asset: AssetKey,
    pub size: Vec2,
    pub base_opacity: f32,
    pub viewport_fit: LayeredImageViewportFit2d,
    pub visual_maps: Option<amigo_material_api::VisualMaps2dSceneCommand>,
    pub layer_overrides: Vec<LayeredImageLayerOverride>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayeredImageDrawCommand {
    pub entity_id: SceneEntityId,
    pub entity_name: String,
    pub render_layer: String,
    pub image: LayeredImageInstance,
    pub z_index: f32,
    pub transform: Transform2,
}
