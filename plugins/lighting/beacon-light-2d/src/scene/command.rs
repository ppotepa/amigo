use std::sync::Arc;

use amigo_2d_spatial::{LayeredImageViewportFit2dSceneCommand, RenderDepth2dSceneCommand};
use amigo_camera::{CameraOpticalResponse2dSceneCommand, RenderContributions2dSceneCommand};
use amigo_math::{ColorRgba, Transform2, Vec2};
use amigo_scene::{PluginSceneCommand, PluginSceneCommandPayload};

pub const BEACON_LIGHT_2D_PLUGIN_SCENE_COMMAND_TYPE: &str =
    "amigo.lighting.beacon-light-2d.scene-command.BeaconLight2d";

#[derive(Debug, Clone, PartialEq)]
pub struct BeaconLight2dSceneCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub id: String,
    pub render_layer: String,
    pub color: ColorRgba,
    pub base_intensity: f32,
    pub frequency_hz: f32,
    pub duty_cycle: f32,
    pub rise_seconds: f32,
    pub fall_seconds: f32,
    pub phase_offset: f32,
    pub sync_group: Option<String>,
    pub jitter_amount: f32,
    pub jitter_hz: f32,
    pub core_radius_px: f32,
    pub halo_radius_px: f32,
    pub glow_strength: f32,
    pub beam_enabled: bool,
    pub beam_length_px: f32,
    pub beam_width_degrees: f32,
    pub beam_strength: f32,
    pub aberration_px: f32,
    pub bloom: f32,
    pub camera_response: CameraOpticalResponse2dSceneCommand,
    pub depth: Option<RenderDepth2dSceneCommand>,
    pub z_depth: Option<f32>,
    pub z_index: f32,
    pub render_contributions: RenderContributions2dSceneCommand,
    pub enabled: bool,
    pub transform: Transform2,
    pub viewport_fit: LayeredImageViewportFit2dSceneCommand,
    pub viewport_canvas_size: Option<Vec2>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BeaconLight2dPluginSceneCommandPayload(pub BeaconLight2dSceneCommand);

impl PluginSceneCommandPayload for BeaconLight2dPluginSceneCommandPayload {
    fn command_type(&self) -> &'static str {
        BEACON_LIGHT_2D_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<BeaconLight2dSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }
}

pub fn beacon_light_2d_plugin_scene_command(
    command: BeaconLight2dSceneCommand,
) -> PluginSceneCommand {
    PluginSceneCommand::new(Arc::new(BeaconLight2dPluginSceneCommandPayload(command)))
}
