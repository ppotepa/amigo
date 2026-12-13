use amigo_assets::AssetKey;
use amigo_camera::CameraOpticalResponse2dSceneCommand;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct VisualMaps2dSceneCommand {
    pub normal: Option<AssetKey>,
    pub wetness: Option<AssetKey>,
    pub emissive: Option<AssetKey>,
    pub highlight: Option<AssetKey>,
    pub roughness: Option<f32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightSampleStrategy2dSceneCommand {
    Point,
    Line,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightReceiverDarkPolicy2dSceneCommand {
    Transparent,
    BaseColor,
    ShadowTint,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightReceiverGlobalLight2dSceneCommand {
    pub id: String,
    pub response: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightReceiver2dBindingSceneCommand {
    pub groups: Vec<String>,
    pub source: String,
    pub channel: String,
    pub sample_strategy: LightSampleStrategy2dSceneCommand,
    pub sample_points: u32,
    pub radius_px: f32,
    pub exposure: f32,
    pub dark_policy: LightReceiverDarkPolicy2dSceneCommand,
    pub global_lights: Vec<LightReceiverGlobalLight2dSceneCommand>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Material2dOpticalModeSceneCommand {
    Opaque,
    Transmissive,
    Refractive,
    Emissive,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Material2dOpticalSceneCommand {
    pub mode: Material2dOpticalModeSceneCommand,
    pub transmission: f32,
    pub refraction_px: f32,
    pub distortion: f32,
    pub dispersion: f32,
    pub roughness: f32,
    pub edge_boost: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Material2dLightingSceneCommand {
    pub receives_light: bool,
    pub response: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Material2dSceneCommand {
    pub optical: Material2dOpticalSceneCommand,
    pub lighting: Material2dLightingSceneCommand,
    pub camera_response: CameraOpticalResponse2dSceneCommand,
}
