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

impl VisualMaps2dSceneCommand {
    /// Present map assets in fixed order: normal, wetness, emissive, highlight.
    pub fn map_assets(&self) -> impl Iterator<Item = &AssetKey> {
        [
            self.normal.as_ref(),
            self.wetness.as_ref(),
            self.emissive.as_ref(),
            self.highlight.as_ref(),
        ]
        .into_iter()
        .flatten()
    }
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

#[cfg(test)]
mod visual_maps_tests {
    use super::*;

    #[test]
    fn map_assets_yield_present_maps_in_fixed_order() {
        let maps = VisualMaps2dSceneCommand {
            normal: Some(AssetKey::new("m/normal")),
            wetness: None,
            emissive: Some(AssetKey::new("m/emissive")),
            highlight: Some(AssetKey::new("m/highlight")),
            roughness: None,
        };
        let keys: Vec<&str> = maps.map_assets().map(AssetKey::as_str).collect();
        assert_eq!(keys, vec!["m/normal", "m/emissive", "m/highlight"]);
        assert_eq!(VisualMaps2dSceneCommand::default().map_assets().count(), 0);
    }
}
