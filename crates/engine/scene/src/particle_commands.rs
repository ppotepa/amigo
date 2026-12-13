use amigo_fx::ColorRamp;
use amigo_math::{ColorRgba, Curve1d, Vec2};

use amigo_material_api::LightReceiver2dBindingSceneCommand;

pub const PARTICLE_EMITTER_2D_PLUGIN_SCENE_COMMAND_TYPE: &str =
    "amigo.vfx.particles-2d.scene-command.ParticleEmitter2d";
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiModelBindingsSceneCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub bindings: Vec<UiModelBindingSceneCommand>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiModelBindingSceneCommand {
    pub path: String,
    pub state_key: String,
    pub kind: UiModelBindingKindSceneCommand,
    pub format: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiModelBindingKindSceneCommand {
    Text,
    Value,
    Height,
    Visible,
    Enabled,
    Selected,
    Options,
    Color,
    Background,
    Theme,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UiModelBindingsSceneCommandPluginPayload(pub UiModelBindingsSceneCommand);

impl crate::PluginSceneCommandPayload for UiModelBindingsSceneCommandPluginPayload {
    fn command_type(&self) -> &'static str {
        crate::UI_MODEL_BINDINGS_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn crate::PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<UiModelBindingsSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }
}

pub fn ui_model_bindings_plugin_scene_command(
    command: UiModelBindingsSceneCommand,
) -> crate::PluginSceneCommand {
    crate::PluginSceneCommand::new(std::sync::Arc::new(
        UiModelBindingsSceneCommandPluginPayload(command),
    ))
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParticleEmitter2dPluginSceneCommandPayload(pub ParticleEmitter2dSceneCommand);

impl crate::PluginSceneCommandPayload for ParticleEmitter2dPluginSceneCommandPayload {
    fn command_type(&self) -> &'static str {
        PARTICLE_EMITTER_2D_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn crate::PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<ParticleEmitter2dSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }
}

pub fn particle_emitter_2d_plugin_scene_command(
    command: ParticleEmitter2dSceneCommand,
) -> crate::PluginSceneCommand {
    crate::PluginSceneCommand::new(std::sync::Arc::new(
        ParticleEmitter2dPluginSceneCommandPayload(command),
    ))
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ParticleShape2dSceneCommand {
    Circle { segments: u32 },
    Quad,
    Line { length: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticleLineAnchor2dSceneCommand {
    Center,
    Start,
    End,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParticleShapeChoice2dSceneCommand {
    pub shape: ParticleShape2dSceneCommand,
    pub weight: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParticleShapeKeyframe2dSceneCommand {
    pub t: f32,
    pub shape: ParticleShape2dSceneCommand,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ParticleSpawnArea2dSceneCommand {
    Point,
    Line {
        length: f32,
    },
    Rect {
        size: Vec2,
    },
    Circle {
        radius: f32,
    },
    Ring {
        inner_radius: f32,
        outer_radius: f32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ParticleForce2dSceneCommand {
    Gravity { acceleration: Vec2 },
    ConstantAcceleration { acceleration: Vec2 },
    Drag { coefficient: f32 },
    Wind { velocity: Vec2, strength: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticleVelocityMode2dSceneCommand {
    Free,
    SourceInertial,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticleSimulationSpace2dSceneCommand {
    World,
    Source,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticleAlignMode2dSceneCommand {
    None,
    Velocity,
    Emitter,
    Random,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticleBlendMode2dSceneCommand {
    Alpha,
    Additive,
    Multiply,
    Screen,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParticleMotionStretch2dSceneCommand {
    pub enabled: bool,
    pub velocity_scale: f32,
    pub max_length: f32,
    pub shutter_seconds: f32,
    pub tail_alpha: f32,
    pub head_alpha: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParticleMaterial2dSceneCommand {
    pub lighting_mode: Material2dLightingModeSceneCommand,
    pub receives_light: bool,
    pub light_response: f32,
    pub light_receiver: Option<LightReceiver2dBindingSceneCommand>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Material2dLightingModeSceneCommand {
    Unlit,
    DynamicLights,
    LightMapSampled,
    LightGroupSampled,
}

impl From<Material2dLightingModeSceneCommand> for amigo_material_api::Material2dLightingMode {
    fn from(value: Material2dLightingModeSceneCommand) -> Self {
        match value {
            Material2dLightingModeSceneCommand::Unlit => Self::Unlit,
            Material2dLightingModeSceneCommand::DynamicLights => Self::DynamicLights,
            Material2dLightingModeSceneCommand::LightMapSampled => Self::LightMapSampled,
            Material2dLightingModeSceneCommand::LightGroupSampled => Self::LightGroupSampled,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParticleLight2dSceneCommand {
    pub radius: f32,
    pub intensity: f32,
    pub mode: ParticleLightMode2dSceneCommand,
    pub glow: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticleLightMode2dSceneCommand {
    Source,
    Particle,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParticleEmitter2dSceneCommand {
    pub source_mod: String,
    pub entity_name: String,
    pub render_layer: String,
    pub attached_to: Option<String>,
    pub local_offset: Vec2,
    pub local_direction_radians: f32,
    pub spawn_area: ParticleSpawnArea2dSceneCommand,
    pub active: bool,
    pub spawn_rate: f32,
    pub max_particles: usize,
    pub particle_lifetime: f32,
    pub lifetime_jitter: f32,
    pub initial_speed: f32,
    pub speed_jitter: f32,
    pub spread_radians: f32,
    pub inherit_parent_velocity: f32,
    pub velocity_mode: ParticleVelocityMode2dSceneCommand,
    pub simulation_space: ParticleSimulationSpace2dSceneCommand,
    pub initial_size: f32,
    pub final_size: f32,
    pub size_jitter: f32,
    pub color: ColorRgba,
    pub color_ramp: Option<ColorRamp>,
    pub z_index: f32,
    pub shape: ParticleShape2dSceneCommand,
    pub shape_choices: Vec<ParticleShapeChoice2dSceneCommand>,
    pub shape_over_lifetime: Vec<ParticleShapeKeyframe2dSceneCommand>,
    pub line_anchor: ParticleLineAnchor2dSceneCommand,
    pub align: ParticleAlignMode2dSceneCommand,
    pub blend_mode: ParticleBlendMode2dSceneCommand,
    pub motion_stretch: Option<ParticleMotionStretch2dSceneCommand>,
    pub material: ParticleMaterial2dSceneCommand,
    pub light: Option<ParticleLight2dSceneCommand>,
    pub emission_rate_curve: Curve1d,
    pub size_curve: Curve1d,
    pub alpha_curve: Curve1d,
    pub speed_curve: Curve1d,
    pub forces: Vec<ParticleForce2dSceneCommand>,
}
