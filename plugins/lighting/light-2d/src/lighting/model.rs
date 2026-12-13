use amigo_camera::CameraOpticalResponse2d;
use amigo_math::ColorRgba;
use amigo_render_api::RenderContributionSet;

pub const LIGHTING_2D_CAPABILITY: &str = "lighting_2d";
pub const LIGHTING_2D_PLUGIN_LABEL: &str = "amigo-light-2d-plugin";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightMap2dSourceKind {
    LayeredImage2d,
}

impl From<crate::scene::LightMap2dSourceKindSceneCommand> for LightMap2dSourceKind {
    fn from(value: crate::scene::LightMap2dSourceKindSceneCommand) -> Self {
        match value {
            crate::scene::LightMap2dSourceKindSceneCommand::LayeredImage2d => Self::LayeredImage2d,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightMap2dSourceRef {
    pub kind: LightMap2dSourceKind,
    pub entity_name: String,
}

impl From<&crate::scene::LightMap2dSourceRefSceneCommand> for LightMap2dSourceRef {
    fn from(value: &crate::scene::LightMap2dSourceRefSceneCommand) -> Self {
        Self {
            kind: value.kind.into(),
            entity_name: value.entity_name.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightMap2dChannel {
    pub id: String,
    pub layers: Vec<String>,
}

impl From<&crate::scene::LightMap2dChannelSceneCommand> for LightMap2dChannel {
    fn from(value: &crate::scene::LightMap2dChannelSceneCommand) -> Self {
        Self {
            id: value.id.clone(),
            layers: value.layers.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightMap2dSourceCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub id: String,
    pub source: LightMap2dSourceRef,
    pub channels: Vec<LightMap2dChannel>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GlobalLight2dCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub id: String,
    pub color: ColorRgba,
    pub intensity: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightGroup2dCommand {
    pub source_mod: String,
    pub id: String,
    pub label: Option<String>,
    pub color: ColorRgba,
    pub intensity: f32,
    pub render_contributions: RenderContributionSet,
    pub camera_response: CameraOpticalResponse2d,
    pub sources: Vec<LightGroup2dSourceCommand>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightGroup2dSourceCommand {
    pub kind: LightGroup2dSourceKind,
    pub response: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum LightGroup2dSourceKind {
    LightMapChannel { source: String, channel: String },
    GlobalLight { id: String },
}

impl From<crate::scene::LightGroup2dSourceSceneCommand> for LightGroup2dSourceCommand {
    fn from(value: crate::scene::LightGroup2dSourceSceneCommand) -> Self {
        let kind = match value.kind {
            crate::scene::LightGroup2dSourceKindSceneCommand::LightMapChannel {
                source,
                channel,
            } => LightGroup2dSourceKind::LightMapChannel { source, channel },
            crate::scene::LightGroup2dSourceKindSceneCommand::GlobalLight { id } => {
                LightGroup2dSourceKind::GlobalLight { id }
            }
        };
        Self {
            kind,
            response: value.response.max(0.0),
        }
    }
}
