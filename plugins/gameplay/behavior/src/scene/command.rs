use std::collections::BTreeMap;

use amigo_fx::ColorRamp;
use amigo_math::Curve1d;
use amigo_scene::{PluginSceneCommand, PluginSceneCommandPayload};

pub const BEHAVIOR_PLUGIN_SCENE_COMMAND_TYPE: &str = "amigo.behavior.scene-command.Behavior";
#[derive(Debug, Clone, PartialEq)]
pub struct BehaviorSceneCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub condition: Option<BehaviorConditionSceneCommand>,
    pub behavior: BehaviorKindSceneCommand,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BehaviorSceneCommandPluginPayload(pub BehaviorSceneCommand);

impl PluginSceneCommandPayload for BehaviorSceneCommandPluginPayload {
    fn command_type(&self) -> &'static str {
        BEHAVIOR_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<BehaviorSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }
}

pub fn behavior_plugin_scene_command(command: BehaviorSceneCommand) -> PluginSceneCommand {
    PluginSceneCommand::new(std::sync::Arc::new(BehaviorSceneCommandPluginPayload(
        command,
    )))
}

#[derive(Debug, Clone, PartialEq)]
pub struct BehaviorConditionSceneCommand {
    pub state_key: String,
    pub equals: Option<String>,
    pub not_equals: Option<String>,
    pub greater_than: Option<f64>,
    pub greater_or_equal: Option<f64>,
    pub less_than: Option<f64>,
    pub less_or_equal: Option<f64>,
    pub is_true: bool,
    pub is_false: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BehaviorKindSceneCommand {
    FreeflightInputController {
        target_entity: String,
        thrust_action: String,
        turn_action: String,
        strafe_action: Option<String>,
    },
    ParticleIntensityController {
        emitter: String,
        action: String,
    },
    ParticleProfileController {
        emitter: String,
        action: String,
        max_hold_seconds: f32,
        phases: Vec<ParticleProfilePhaseSceneCommand>,
    },
    CameraFollowModeController {
        camera: String,
        action: String,
        target: Option<String>,
        lerp: Option<f32>,
        lookahead_velocity_scale: Option<f32>,
        lookahead_max_distance: Option<f32>,
        sway_amount: Option<f32>,
        sway_frequency: Option<f32>,
    },
    ProjectileFireController {
        emitter: String,
        source: Option<String>,
        action: String,
        cooldown_seconds: f32,
        cooldown_id: Option<String>,
        audio: Option<String>,
    },
    MenuNavigationController {
        index_state: String,
        item_count: i64,
        item_count_state: Option<String>,
        up_action: String,
        down_action: String,
        confirm_action: Option<String>,
        wrap: bool,
        move_audio: Option<String>,
        confirm_audio: Option<String>,
        confirm_events: Vec<String>,
        selected_color_prefix: Option<String>,
        selected_color: String,
        unselected_color: String,
    },
    SceneTransitionController {
        action: String,
        scene: String,
    },
    SceneAutoTransitionController {
        scene: String,
    },
    SetStateOnActionController {
        action: String,
        key: String,
        value: String,
        audio: Option<String>,
    },
    ToggleStateController {
        action: String,
        key: String,
        default: bool,
        audio: Option<String>,
    },
    UiThemeSwitcher {
        bindings: BTreeMap<String, String>,
        cycle_action: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParticleProfilePhaseSceneCommand {
    pub id: String,
    pub start_seconds: f32,
    pub end_seconds: f32,
    pub velocity_mode: Option<ParticleProfileVelocityModeSceneCommand>,
    pub color_ramp: Option<ColorRamp>,
    pub spawn_rate: Option<ParticleProfileScalarSceneCommand>,
    pub lifetime: Option<ParticleProfileScalarSceneCommand>,
    pub lifetime_jitter: Option<ParticleProfileScalarSceneCommand>,
    pub speed: Option<ParticleProfileScalarSceneCommand>,
    pub speed_jitter: Option<ParticleProfileScalarSceneCommand>,
    pub spread_degrees: Option<ParticleProfileScalarSceneCommand>,
    pub initial_size: Option<ParticleProfileScalarSceneCommand>,
    pub final_size: Option<ParticleProfileScalarSceneCommand>,
    pub spawn_area_line: Option<ParticleProfileScalarSceneCommand>,
    pub shape_line: Option<ParticleProfileScalarSceneCommand>,
    pub shape_circle_weight: Option<ParticleProfileScalarSceneCommand>,
    pub shape_line_weight: Option<ParticleProfileScalarSceneCommand>,
    pub shape_quad_weight: Option<ParticleProfileScalarSceneCommand>,
    pub size_curve: Option<ParticleProfileCurve4SceneCommand>,
    pub speed_curve: Option<ParticleProfileCurve4SceneCommand>,
    pub alpha_curve: Option<ParticleProfileCurve4SceneCommand>,
    pub burst: Option<ParticleProfileBurstSceneCommand>,
    pub clear_forces: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticleProfileVelocityModeSceneCommand {
    Free,
    SourceInertial,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParticleProfileScalarSceneCommand {
    pub from: f32,
    pub to: f32,
    pub curve: Curve1d,
    pub intensity_scale: f32,
    pub noise_scale: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParticleProfileCurve4SceneCommand {
    pub point0: ParticleProfileScalarSceneCommand,
    pub point1: ParticleProfileScalarSceneCommand,
    pub point2: ParticleProfileScalarSceneCommand,
    pub point3: ParticleProfileScalarSceneCommand,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParticleProfileBurstSceneCommand {
    pub rate_hz: f32,
    pub min_count: usize,
    pub max_count: usize,
    pub threshold: f32,
}
