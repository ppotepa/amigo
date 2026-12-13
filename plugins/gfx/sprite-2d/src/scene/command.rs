use amigo_assets::AssetKey;
use amigo_camera::RenderContributions2dSceneCommand;
use amigo_material_api::{Material2dSceneCommand, VisualMaps2dSceneCommand};
use amigo_math::{Transform2, Vec2};

pub const SPRITE_2D_PLUGIN_SCENE_COMMAND_TYPE: &str = "amigo.gfx.sprite-2d.scene-command.Sprite2D";

#[derive(Debug, Clone, PartialEq)]
pub struct SpriteSheet2dSceneCommand {
    pub columns: u32,
    pub rows: u32,
    pub frame_count: u32,
    pub frame_size: Vec2,
    pub fps: f32,
    pub looping: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SpriteAnimation2dSceneOverride {
    pub fps: Option<f32>,
    pub looping: Option<bool>,
    pub start_frame: Option<u32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sprite2dSceneCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub render_layer: String,
    pub texture: AssetKey,
    pub size: Vec2,
    pub sheet: Option<SpriteSheet2dSceneCommand>,
    pub animation: Option<SpriteAnimation2dSceneOverride>,
    pub visual_maps: Option<VisualMaps2dSceneCommand>,
    pub render_contributions: RenderContributions2dSceneCommand,
    pub material: Option<Material2dSceneCommand>,
    pub z_index: f32,
    pub transform: Transform2,
}

impl Sprite2dSceneCommand {
    pub fn new(
        source_mod: impl Into<String>,
        entity_name: impl Into<String>,
        texture: AssetKey,
        size: Vec2,
    ) -> Self {
        Self {
            source_mod: source_mod.into(),
            entity_name: entity_name.into(),
            render_layer: "default".to_owned(),
            texture,
            size,
            sheet: None,
            animation: None,
            visual_maps: None,
            render_contributions: RenderContributions2dSceneCommand::default(),
            material: None,
            z_index: 0.0,
            transform: Transform2::default(),
        }
    }
}
