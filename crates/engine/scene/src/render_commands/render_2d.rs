use std::sync::Arc;

use amigo_camera::CameraOpticalResponse2dSceneCommand;

use crate::{PluginSceneCommand, PluginSceneCommandPayload};

pub const VISUAL2D_SPATIAL_PLUGIN_SCENE_COMMAND_TYPE: &str =
    "amigo.rendering.composition-2d.scene-command.Visual2dSpatial";
pub const RENDER_LAYER_2D_PLUGIN_SCENE_COMMAND_TYPE: &str =
    "amigo.rendering.composition-2d.scene-command.RenderLayer2d";
pub const LIGHT_ROUTE_2D_PLUGIN_SCENE_COMMAND_TYPE: &str =
    "amigo.rendering.composition-2d.scene-command.LightRoute2d";
pub const GLOBAL_LIGHT_2D_PLUGIN_SCENE_COMMAND_TYPE: &str =
    "amigo.lighting.light-2d.scene-command.GlobalLight2d";
pub const LIGHTMAP_2D_SOURCE_PLUGIN_SCENE_COMMAND_TYPE: &str =
    "amigo.lighting.light-2d.scene-command.LightMap2dSource";
pub const LIGHT_GROUP_2D_PLUGIN_SCENE_COMMAND_TYPE: &str =
    "amigo.lighting.light-2d.scene-command.LightGroup2d";

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DepthSpace2dSceneCommand {
    pub near_m: f32,
    pub far_m: f32,
    pub curve: DepthCurve2dSceneCommand,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepthCurve2dSceneCommand {
    Linear,
    Logarithmic,
}

impl DepthSpace2dSceneCommand {
    pub fn to_runtime(self) -> amigo_2d_spatial::DepthSpace2d {
        amigo_2d_spatial::DepthSpace2d {
            near_m: self.near_m,
            far_m: self.far_m,
            curve: match self.curve {
                DepthCurve2dSceneCommand::Linear => amigo_2d_spatial::DepthCurve2d::Linear,
                DepthCurve2dSceneCommand::Logarithmic => {
                    amigo_2d_spatial::DepthCurve2d::Logarithmic
                }
            },
        }
        .normalized()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Visual2dSpatialPluginSceneCommandPayload(pub DepthSpace2dSceneCommand);

impl PluginSceneCommandPayload for Visual2dSpatialPluginSceneCommandPayload {
    fn command_type(&self) -> &'static str {
        VISUAL2D_SPATIAL_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<DepthSpace2dSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }
}

pub fn visual2d_spatial_plugin_scene_command(
    depth_space: DepthSpace2dSceneCommand,
) -> PluginSceneCommand {
    PluginSceneCommand::new(Arc::new(Visual2dSpatialPluginSceneCommandPayload(
        depth_space,
    )))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightMap2dSourceKindSceneCommand {
    LayeredImage2d,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightMap2dSourceRefSceneCommand {
    pub kind: LightMap2dSourceKindSceneCommand,
    pub entity_name: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightMap2dChannelSceneCommand {
    pub id: String,
    pub layers: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightMap2dSourceSceneCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub id: String,
    pub source: LightMap2dSourceRefSceneCommand,
    pub channels: Vec<LightMap2dChannelSceneCommand>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GlobalLight2dSceneCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub id: String,
    pub color: ColorRgba,
    pub intensity: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GlobalLight2dPluginSceneCommandPayload(pub GlobalLight2dSceneCommand);

impl PluginSceneCommandPayload for GlobalLight2dPluginSceneCommandPayload {
    fn command_type(&self) -> &'static str {
        GLOBAL_LIGHT_2D_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<GlobalLight2dSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }
}

pub fn global_light_2d_plugin_scene_command(
    command: GlobalLight2dSceneCommand,
) -> PluginSceneCommand {
    PluginSceneCommand::new(Arc::new(GlobalLight2dPluginSceneCommandPayload(command)))
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightMap2dSourcePluginSceneCommandPayload(pub LightMap2dSourceSceneCommand);

impl PluginSceneCommandPayload for LightMap2dSourcePluginSceneCommandPayload {
    fn command_type(&self) -> &'static str {
        LIGHTMAP_2D_SOURCE_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<LightMap2dSourceSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }
}

pub fn lightmap_2d_source_plugin_scene_command(
    command: LightMap2dSourceSceneCommand,
) -> PluginSceneCommand {
    PluginSceneCommand::new(Arc::new(LightMap2dSourcePluginSceneCommandPayload(command)))
}


#[derive(Debug, Clone, PartialEq)]
pub struct RenderLayer2dSceneCommand {
    pub source_mod: String,
    pub id: String,
    pub label: Option<String>,
    pub order: f32,
    pub visible: bool,
    pub opacity: f32,
    pub depth: RenderDepth2dSceneCommand,
    pub optical_role: OpticalLayerRole2dSceneCommand,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RenderLayer2dPluginSceneCommandPayload(pub RenderLayer2dSceneCommand);

impl PluginSceneCommandPayload for RenderLayer2dPluginSceneCommandPayload {
    fn command_type(&self) -> &'static str {
        RENDER_LAYER_2D_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<RenderLayer2dSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }
}

pub fn render_layer_2d_plugin_scene_command(
    command: RenderLayer2dSceneCommand,
) -> PluginSceneCommand {
    PluginSceneCommand::new(Arc::new(RenderLayer2dPluginSceneCommandPayload(command)))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpticalLayerRole2dSceneCommand {
    WorldSurface,
    SceneMedium,
    ForegroundMedium,
    LensSurface,
    Overlay,
    Debug,
}

impl OpticalLayerRole2dSceneCommand {
    pub fn to_runtime(self) -> amigo_2d_spatial::OpticalLayerRole2d {
        match self {
            Self::WorldSurface => amigo_2d_spatial::OpticalLayerRole2d::WorldSurface,
            Self::SceneMedium => amigo_2d_spatial::OpticalLayerRole2d::SceneMedium,
            Self::ForegroundMedium => amigo_2d_spatial::OpticalLayerRole2d::ForegroundMedium,
            Self::LensSurface => amigo_2d_spatial::OpticalLayerRole2d::LensSurface,
            Self::Overlay => amigo_2d_spatial::OpticalLayerRole2d::Overlay,
            Self::Debug => amigo_2d_spatial::OpticalLayerRole2d::Debug,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightRoute2dSceneCommand {
    pub source_mod: String,
    pub receiver_layer: String,
    pub groups: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightRoute2dPluginSceneCommandPayload(pub LightRoute2dSceneCommand);

impl PluginSceneCommandPayload for LightRoute2dPluginSceneCommandPayload {
    fn command_type(&self) -> &'static str {
        LIGHT_ROUTE_2D_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<LightRoute2dSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }
}

pub fn light_route_2d_plugin_scene_command(
    command: LightRoute2dSceneCommand,
) -> PluginSceneCommand {
    PluginSceneCommand::new(Arc::new(LightRoute2dPluginSceneCommandPayload(command)))
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightGroup2dSceneCommand {
    pub source_mod: String,
    pub id: String,
    pub label: Option<String>,
    pub color: ColorRgba,
    pub intensity: f32,
    pub render_contributions: RenderContributions2dSceneCommand,
    pub camera_response: CameraOpticalResponse2dSceneCommand,
    pub sources: Vec<LightGroup2dSourceSceneCommand>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightGroup2dPluginSceneCommandPayload(pub LightGroup2dSceneCommand);

impl PluginSceneCommandPayload for LightGroup2dPluginSceneCommandPayload {
    fn command_type(&self) -> &'static str {
        LIGHT_GROUP_2D_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<LightGroup2dSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }
}

pub fn light_group_2d_plugin_scene_command(
    command: LightGroup2dSceneCommand,
) -> PluginSceneCommand {
    PluginSceneCommand::new(Arc::new(LightGroup2dPluginSceneCommandPayload(command)))
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightGroup2dSourceSceneCommand {
    pub kind: LightGroup2dSourceKindSceneCommand,
    pub response: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum LightGroup2dSourceKindSceneCommand {
    LightMapChannel { source: String, channel: String },
    GlobalLight { id: String },
}
