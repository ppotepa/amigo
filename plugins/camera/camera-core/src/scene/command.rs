use std::sync::Arc;

use amigo_assets::AssetKey;
use amigo_camera::RenderContributions2dSceneCommand;
use amigo_math::Vec2;
use amigo_scene::{PluginSceneCommand, PluginSceneCommandPayload, SceneAssetDependency};

pub const CAMERA_2D_PLUGIN_SCENE_COMMAND_TYPE: &str =
    "amigo.camera.camera-core.scene-command.Camera2d";

#[derive(Debug, Clone, PartialEq)]
pub struct Camera2dSceneCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub camera_id: String,
    pub mode: CameraExposureMode2dSceneCommand,
    pub render_contributions: RenderContributions2dSceneCommand,
    pub exposure: CameraExposure2dSceneCommand,
    pub shutter: CameraShutter2dSceneCommand,
    pub lens: CameraLens2dSceneCommand,
    pub lens_surface: CameraLensSurface2dSceneCommand,
    pub film: CameraFilm2dSceneCommand,
    pub look: CameraLook2dSceneCommand,
    pub aperture: CameraAperture2dSceneCommand,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Camera2dPluginSceneCommandPayload(pub Camera2dSceneCommand);

impl PluginSceneCommandPayload for Camera2dPluginSceneCommandPayload {
    fn command_type(&self) -> &'static str {
        CAMERA_2D_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<Camera2dSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }

    fn asset_dependencies(&self) -> Vec<SceneAssetDependency> {
        let command = &self.0;
        let mut dependencies = Vec::new();
        push_camera_profile_dependency(
            &mut dependencies,
            &command.source_mod,
            &command.lens.profile,
            "camera/lens",
            "camera-lens-profile-2d",
        );
        if let Some(rain_profile) = command.lens_surface.rain_profile.as_deref() {
            push_camera_profile_dependency(
                &mut dependencies,
                &command.source_mod,
                rain_profile,
                "camera/rain",
                "camera-rain-glass-profile-2d",
            );
        }
        push_camera_profile_dependency(
            &mut dependencies,
            &command.source_mod,
            &command.film.profile,
            "camera/film",
            "camera-film-stock-2d",
        );
        push_camera_profile_dependency(
            &mut dependencies,
            &command.source_mod,
            &command.look.profile,
            "camera/look",
            "camera-look-profile-2d",
        );
        dependencies
    }
}

pub fn camera_2d_plugin_scene_command(command: Camera2dSceneCommand) -> PluginSceneCommand {
    PluginSceneCommand::new(Arc::new(Camera2dPluginSceneCommandPayload(command)))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraExposureMode2dSceneCommand {
    Auto,
    Manual,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CameraExposure2dSceneCommand {
    pub iso: f32,
    pub compensation: f32,
    pub white_balance: f32,
    pub nd_stops: f32,
    pub auto: CameraAutoExposure2dSceneCommand,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CameraAutoExposure2dSceneCommand {
    pub target_luma: f32,
    pub adaptation_speed: f32,
    pub min_iso: f32,
    pub max_iso: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CameraShutter2dSceneCommand {
    pub enabled: bool,
    pub speed_s: Option<f32>,
    pub fps: f32,
    pub angle: f32,
    pub opacity: f32,
    pub history_mix: f32,
    pub history_mix_2: f32,
    pub edge_rejection: f32,
    pub luma_threshold: f32,
    pub frame_hold: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CameraLens2dSceneCommand {
    pub profile: String,
    pub intensity: f32,
    pub aberration_px: Option<f32>,
    pub distortion: Option<f32>,
    pub vignette: Option<f32>,
    pub edge_softness_px: Option<f32>,
    pub glare_strength: Option<f32>,
    pub dirt: Option<f32>,
    pub focal_length_mm: Option<f32>,
    pub lens_bloom: Option<f32>,
    pub flare_ghosts: Option<f32>,
    pub anamorphic_squeeze: Option<f32>,
    pub coma: Option<f32>,
    pub cat_eye_bokeh: Option<f32>,
    pub focus_breathing: Option<f32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CameraLensSurface2dSceneCommand {
    pub rain_profile: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CameraFilm2dSceneCommand {
    pub profile: String,
    pub intensity: f32,
    pub seed: u32,
    pub color_shift: Option<f32>,
    pub contrast: Option<f32>,
    pub saturation: Option<f32>,
    pub flicker: Option<f32>,
    pub vignette: Option<f32>,
    pub toe: Option<f32>,
    pub shoulder: Option<f32>,
    pub black_lift: Option<f32>,
    pub print_fade: Option<f32>,
    pub dust: Option<f32>,
    pub scratches: Option<f32>,
    pub push_pull: Option<f32>,
    pub gate_weave: Option<f32>,
    pub scan_softness: Option<f32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CameraLook2dSceneCommand {
    pub profile: String,
    pub intensity: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CameraAperture2dSceneCommand {
    pub enabled: bool,
    pub f_stop: f32,
    pub focus_distance_m: f32,
    pub focus: CameraFocus2dSceneCommand,
    pub depth_of_field: CameraDepthOfField2dSceneCommand,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CameraDepthOfField2dSceneCommand {
    pub depth_map: Option<String>,
    pub affected_layers: Vec<String>,
    pub max_blur_px: f32,
    pub depth_contrast: f32,
    pub focus_width: f32,
    pub foreground_blur_boost: f32,
    pub background_blur_boost: f32,
    pub edge_aware: bool,
    pub invert_depth: bool,
    pub debug_view: String,
    pub aperture_blades: u32,
    pub aperture_roundness: f32,
    pub aperture_rotation_degrees: f32,
    pub sample_count: u32,
    pub highlight_threshold: f32,
    pub highlight_knee: f32,
    pub highlight_gain: f32,
    pub highlight_saturation: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CameraFocus2dSceneCommand {
    None,
    RenderLayer { layer: String },
    SceneObject { object: String },
    Distance { distance_m: f32 },
    Depth { value: f32 },
}

fn push_camera_profile_dependency(
    dependencies: &mut Vec<SceneAssetDependency>,
    source_mod: &str,
    profile: &str,
    domain_scope: &'static str,
    domain_tag: &'static str,
) {
    let profile = profile.trim();
    if profile.is_empty() || !profile.contains('/') {
        return;
    }

    let (profile_source_mod, key) = if profile
        .split('/')
        .nth(1)
        .is_some_and(|part| part == "camera")
    {
        (
            profile.split('/').next().unwrap_or(source_mod).to_owned(),
            AssetKey::new(profile.to_owned()),
        )
    } else {
        (
            source_mod.to_owned(),
            AssetKey::new(format!("{source_mod}/{profile}")),
        )
    };

    dependencies.push(SceneAssetDependency::new(
        profile_source_mod,
        key,
        domain_scope,
        domain_tag,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dependency_tuples(
        dependencies: Vec<SceneAssetDependency>,
    ) -> Vec<(String, String, &'static str, &'static str)> {
        dependencies
            .into_iter()
            .map(|dependency| {
                (
                    dependency.source_mod,
                    dependency.key.as_str().to_owned(),
                    dependency.domain_scope,
                    dependency.domain_tag,
                )
            })
            .collect()
    }

    #[test]
    fn camera_asset_dependencies_normalize_profile_keys() {
        let command = Camera2dSceneCommand {
            source_mod: "test-mod".to_owned(),
            entity_name: "camera".to_owned(),
            camera_id: "main".to_owned(),
            mode: CameraExposureMode2dSceneCommand::Manual,
            render_contributions: RenderContributions2dSceneCommand::default(),
            exposure: CameraExposure2dSceneCommand {
                iso: 100.0,
                compensation: 0.0,
                white_balance: 6500.0,
                nd_stops: 0.0,
                auto: CameraAutoExposure2dSceneCommand {
                    target_luma: 0.5,
                    adaptation_speed: 1.0,
                    min_iso: 100.0,
                    max_iso: 800.0,
                },
            },
            shutter: CameraShutter2dSceneCommand {
                enabled: false,
                speed_s: None,
                fps: 60.0,
                angle: 180.0,
                opacity: 1.0,
                history_mix: 0.0,
                history_mix_2: 0.0,
                edge_rejection: 0.0,
                luma_threshold: 0.0,
                frame_hold: false,
            },
            lens: CameraLens2dSceneCommand {
                profile: "camera/lens/dirty".to_owned(),
                intensity: 1.0,
                aberration_px: None,
                distortion: None,
                vignette: None,
                edge_softness_px: None,
                glare_strength: None,
                dirt: None,
                focal_length_mm: None,
                lens_bloom: None,
                flare_ghosts: None,
                anamorphic_squeeze: None,
                coma: None,
                cat_eye_bokeh: None,
                focus_breathing: None,
            },
            lens_surface: CameraLensSurface2dSceneCommand {
                rain_profile: Some("shared/camera/rain/streaks".to_owned()),
            },
            film: CameraFilm2dSceneCommand {
                profile: "camera/film/print".to_owned(),
                intensity: 1.0,
                seed: 7,
                color_shift: None,
                contrast: None,
                saturation: None,
                flicker: None,
                vignette: None,
                toe: None,
                shoulder: None,
                black_lift: None,
                print_fade: None,
                dust: None,
                scratches: None,
                push_pull: None,
                gate_weave: None,
                scan_softness: None,
            },
            look: CameraLook2dSceneCommand {
                profile: "camera/look/neon".to_owned(),
                intensity: 1.0,
            },
            aperture: CameraAperture2dSceneCommand {
                enabled: false,
                f_stop: 4.0,
                focus_distance_m: 2.0,
                focus: CameraFocus2dSceneCommand::None,
                depth_of_field: CameraDepthOfField2dSceneCommand {
                    depth_map: None,
                    affected_layers: Vec::new(),
                    max_blur_px: 0.0,
                    depth_contrast: 1.0,
                    focus_width: 0.1,
                    foreground_blur_boost: 1.0,
                    background_blur_boost: 1.0,
                    edge_aware: false,
                    invert_depth: false,
                    debug_view: "none".to_owned(),
                    aperture_blades: 6,
                    aperture_roundness: 1.0,
                    aperture_rotation_degrees: 0.0,
                    sample_count: 8,
                    highlight_threshold: 1.0,
                    highlight_knee: 0.5,
                    highlight_gain: 1.0,
                    highlight_saturation: 1.0,
                },
            },
        };

        assert_eq!(
            dependency_tuples(Camera2dPluginSceneCommandPayload(command).asset_dependencies()),
            vec![
                (
                    "test-mod".to_owned(),
                    "test-mod/camera/lens/dirty".to_owned(),
                    "camera/lens",
                    "camera-lens-profile-2d",
                ),
                (
                    "shared".to_owned(),
                    "shared/camera/rain/streaks".to_owned(),
                    "camera/rain",
                    "camera-rain-glass-profile-2d",
                ),
                (
                    "test-mod".to_owned(),
                    "test-mod/camera/film/print".to_owned(),
                    "camera/film",
                    "camera-film-stock-2d",
                ),
                (
                    "test-mod".to_owned(),
                    "test-mod/camera/look/neon".to_owned(),
                    "camera/look",
                    "camera-look-profile-2d",
                ),
            ]
        );
    }
}

pub const CAMERA_FOLLOW_2D_PLUGIN_SCENE_COMMAND_TYPE: &str =
    "amigo.camera.camera-core.scene-command.CameraFollow2d";
pub const PARALLAX_2D_PLUGIN_SCENE_COMMAND_TYPE: &str =
    "amigo.camera.camera-core.scene-command.Parallax2d";
#[derive(Debug, Clone, PartialEq)]
pub struct CameraFollow2dSceneCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub target: String,
    pub offset: Vec2,
    pub lerp: f32,
    pub lookahead_velocity_scale: f32,
    pub lookahead_max_distance: f32,
    pub sway_amount: f32,
    pub sway_frequency: f32,
}

impl CameraFollow2dSceneCommand {
    pub fn new(
        source_mod: impl Into<String>,
        entity_name: impl Into<String>,
        target: impl Into<String>,
        offset: Vec2,
        lerp: f32,
    ) -> Self {
        Self {
            source_mod: source_mod.into(),
            entity_name: entity_name.into(),
            target: target.into(),
            offset,
            lerp,
            lookahead_velocity_scale: 0.0,
            lookahead_max_distance: 0.0,
            sway_amount: 0.0,
            sway_frequency: 0.0,
        }
    }

    pub fn with_lookahead(mut self, velocity_scale: f32, max_distance: f32) -> Self {
        self.lookahead_velocity_scale = velocity_scale;
        self.lookahead_max_distance = max_distance;
        self
    }

    pub fn with_sway(mut self, amount: f32, frequency: f32) -> Self {
        self.sway_amount = amount;
        self.sway_frequency = frequency;
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CameraFollow2dPluginSceneCommandPayload(pub CameraFollow2dSceneCommand);

impl PluginSceneCommandPayload for CameraFollow2dPluginSceneCommandPayload {
    fn command_type(&self) -> &'static str {
        CAMERA_FOLLOW_2D_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<CameraFollow2dSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }
}

pub fn camera_follow_2d_plugin_scene_command(
    command: CameraFollow2dSceneCommand,
) -> PluginSceneCommand {
    PluginSceneCommand::new(Arc::new(CameraFollow2dPluginSceneCommandPayload(command)))
}

#[derive(Debug, Clone, PartialEq)]
pub struct Parallax2dSceneCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub camera: String,
    pub factor: Vec2,
    pub anchor: Vec2,
    pub camera_origin: Option<Vec2>,
}

impl Parallax2dSceneCommand {
    pub fn new(
        source_mod: impl Into<String>,
        entity_name: impl Into<String>,
        camera: impl Into<String>,
        factor: Vec2,
        anchor: Vec2,
    ) -> Self {
        Self {
            source_mod: source_mod.into(),
            entity_name: entity_name.into(),
            camera: camera.into(),
            factor,
            anchor,
            camera_origin: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Parallax2dPluginSceneCommandPayload(pub Parallax2dSceneCommand);

impl PluginSceneCommandPayload for Parallax2dPluginSceneCommandPayload {
    fn command_type(&self) -> &'static str {
        PARALLAX_2D_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<Parallax2dSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }
}

pub fn parallax_2d_plugin_scene_command(command: Parallax2dSceneCommand) -> PluginSceneCommand {
    PluginSceneCommand::new(Arc::new(Parallax2dPluginSceneCommandPayload(command)))
}
