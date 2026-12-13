use amigo_assets::AssetKey;
use amigo_camera::RenderContributions2dSceneCommand;
use amigo_material_api::Material2dSceneCommand;
use amigo_math::{ColorRgba, Transform2, Vec2};

pub const TEXT_2D_PLUGIN_SCENE_COMMAND_TYPE: &str = "amigo.gfx.text-2d.scene-command.Text2D";

#[derive(Debug, Clone, PartialEq)]
pub struct Text2dSceneCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub render_layer: String,
    pub content: String,
    pub font: AssetKey,
    pub bounds: Vec2,
    pub style: Text2dStyleSceneCommand,
    pub render_contributions: RenderContributions2dSceneCommand,
    pub post_fx_host_id: Option<amigo_render_api::PostFxHost2dId>,
    pub z_index: f32,
    pub material: Option<Material2dSceneCommand>,
    pub transform: Transform2,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Text2dStyleSceneCommand {
    pub color: ColorRgba,
    pub opacity: f32,
    pub font_size: Option<f32>,
    pub align: Text2dAlignSceneCommand,
    pub blend: Text2dBlendModeSceneCommand,
    pub shadow: Option<Text2dShadowSceneCommand>,
    pub outline: Option<Text2dOutlineSceneCommand>,
    pub glow: Option<Text2dGlowSceneCommand>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Text2dAlignSceneCommand {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Text2dBlendModeSceneCommand {
    Alpha,
    Additive,
    Multiply,
    Screen,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Text2dShadowSceneCommand {
    pub color: ColorRgba,
    pub offset: Vec2,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Text2dOutlineSceneCommand {
    pub color: ColorRgba,
    pub width: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Text2dGlowSceneCommand {
    pub color: ColorRgba,
    pub radius: f32,
    pub intensity: f32,
    pub passes: u8,
}

impl Default for Text2dStyleSceneCommand {
    fn default() -> Self {
        Self {
            color: ColorRgba::new(1.0, 0.96, 0.82, 1.0),
            opacity: 1.0,
            font_size: None,
            align: Text2dAlignSceneCommand::Left,
            blend: Text2dBlendModeSceneCommand::Alpha,
            shadow: None,
            outline: None,
            glow: None,
        }
    }
}

impl Text2dSceneCommand {
    pub fn new(
        source_mod: impl Into<String>,
        entity_name: impl Into<String>,
        content: impl Into<String>,
        font: AssetKey,
        bounds: Vec2,
    ) -> Self {
        Self {
            source_mod: source_mod.into(),
            entity_name: entity_name.into(),
            render_layer: "default".to_owned(),
            content: content.into(),
            font,
            bounds,
            style: Text2dStyleSceneCommand::default(),
            render_contributions: RenderContributions2dSceneCommand::default(),
            post_fx_host_id: None,
            z_index: 0.0,
            material: None,
            transform: Transform2::default(),
        }
    }
}
