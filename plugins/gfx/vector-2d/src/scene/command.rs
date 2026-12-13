use amigo_camera::RenderContributions2dSceneCommand;
use amigo_material_api::Material2dSceneCommand;
use amigo_math::{ColorRgba, Transform2, Vec2};

pub const VECTOR_SHAPE_2D_PLUGIN_SCENE_COMMAND_TYPE: &str =
    "amigo.gfx.vector-2d.scene-command.VectorShape2D";

#[derive(Debug, Clone, PartialEq)]
pub enum VectorShapeKind2dSceneCommand {
    Polyline { points: Vec<Vec2>, closed: bool },
    Polygon { points: Vec<Vec2> },
    Circle { radius: f32, segments: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VectorStyle2dSceneCommand {
    pub stroke_color: ColorRgba,
    pub stroke_width: f32,
    pub fill_color: Option<ColorRgba>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct VectorShape2dSceneCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub render_layer: String,
    pub kind: VectorShapeKind2dSceneCommand,
    pub style: VectorStyle2dSceneCommand,
    pub render_contributions: RenderContributions2dSceneCommand,
    pub material: Option<Material2dSceneCommand>,
    pub z_index: f32,
    pub transform: Transform2,
}

impl VectorShape2dSceneCommand {
    pub fn new(
        source_mod: impl Into<String>,
        entity_name: impl Into<String>,
        kind: VectorShapeKind2dSceneCommand,
        style: VectorStyle2dSceneCommand,
    ) -> Self {
        Self {
            source_mod: source_mod.into(),
            entity_name: entity_name.into(),
            render_layer: "default".to_owned(),
            kind,
            style,
            render_contributions: RenderContributions2dSceneCommand::default(),
            material: None,
            z_index: 0.0,
            transform: Transform2::default(),
        }
    }
}
