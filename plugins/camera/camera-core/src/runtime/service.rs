use std::collections::BTreeMap;
use std::sync::Mutex;

mod focus;
mod focus_transition;
mod frame_post_fx;
mod sway;
#[cfg(test)]
mod tests;

use amigo_assets::AssetCatalog;
use amigo_render_api::RainGlass2d;

use crate::runtime::rig::{
    apply_camera_depth_motion_to_rig, resolve_camera_rig_2d, ResolvedCameraRig2d,
};
use crate::runtime::sway::CameraSway2d;
use crate::{Camera, CameraFocusTransition2d};
use amigo_camera::CameraId;
use amigo_camera_optics_plugin::runtime::Camera2dRuntimeState;
use amigo_camera_profiles_plugin::api::CameraQualityProfile2d;

#[derive(Debug, Default)]
pub struct CameraService {
    cameras: Mutex<BTreeMap<CameraId, Camera>>,
    cameras_2d: Mutex<BTreeMap<CameraId, Camera2dRuntimeState>>,
    lens_rain_overrides: Mutex<BTreeMap<CameraId, RainGlass2d>>,
    quality_profiles_2d: Mutex<BTreeMap<CameraId, CameraQualityProfile2d>>,
    debug_views_2d: Mutex<BTreeMap<CameraId, amigo_render_api::CameraDebugView2d>>,
    focus_transitions_2d: Mutex<BTreeMap<CameraId, CameraFocusTransition2d>>,
    sway_2d: Mutex<BTreeMap<CameraId, CameraSway2d>>,
}

impl CameraService {
    pub fn upsert(&self, camera: Camera) {
        self.cameras
            .lock()
            .expect("camera service mutex should not be poisoned")
            .insert(camera.id.clone(), camera);
    }

    pub fn get(&self, id: &CameraId) -> Option<Camera> {
        self.cameras
            .lock()
            .expect("camera service mutex should not be poisoned")
            .get(id)
            .cloned()
    }

    pub fn upsert_2d(&self, camera: Camera2dRuntimeState) {
        self.cameras_2d
            .lock()
            .expect("camera 2d service mutex should not be poisoned")
            .insert(camera.id.clone(), camera);
    }

    pub fn get_2d(&self, id: &CameraId) -> Option<Camera2dRuntimeState> {
        self.cameras_2d
            .lock()
            .expect("camera 2d service mutex should not be poisoned")
            .get(id)
            .cloned()
    }

    pub fn set_quality_profile_2d(
        &self,
        camera_id: &CameraId,
        profile: CameraQualityProfile2d,
    ) -> bool {
        if self.get_2d(camera_id).is_none() {
            return false;
        }
        self.quality_profiles_2d
            .lock()
            .expect("camera quality profile mutex should not be poisoned")
            .insert(camera_id.clone(), profile);
        true
    }

    pub fn quality_profile_2d(&self, camera_id: &CameraId) -> CameraQualityProfile2d {
        self.quality_profiles_2d
            .lock()
            .expect("camera quality profile mutex should not be poisoned")
            .get(camera_id)
            .copied()
            .unwrap_or_default()
    }

    pub fn set_debug_view_2d(
        &self,
        camera_id: &CameraId,
        debug_view: amigo_render_api::CameraDebugView2d,
    ) -> bool {
        if self.get_2d(camera_id).is_none() {
            return false;
        }
        self.debug_views_2d
            .lock()
            .expect("camera debug view mutex should not be poisoned")
            .insert(camera_id.clone(), debug_view);
        true
    }

    pub fn debug_view_2d(&self, camera_id: &CameraId) -> amigo_render_api::CameraDebugView2d {
        self.debug_views_2d
            .lock()
            .expect("camera debug view mutex should not be poisoned")
            .get(camera_id)
            .cloned()
            .unwrap_or_default()
    }

    pub fn update_camera_2d<F>(&self, camera_id: &CameraId, update: F) -> bool
    where
        F: FnOnce(&mut Camera2dRuntimeState) -> bool,
    {
        let mut cameras = self
            .cameras_2d
            .lock()
            .expect("camera 2d service mutex should not be poisoned");
        let Some(camera) = cameras.get_mut(camera_id) else {
            return false;
        };
        if !update(camera) {
            return false;
        }
        let normalized = camera.clone().normalized();
        *camera = normalized;
        true
    }

    pub fn apply_builtin_preset_2d(&self, camera_id: &CameraId, preset_id: &str) -> bool {
        let Some(preset) =
            amigo_camera_profiles_plugin::runtime::camera_preset_2d(preset_id.trim())
        else {
            return false;
        };

        self.update_camera_2d(camera_id, |camera| {
            camera.mode = amigo_camera_optics_plugin::runtime::CameraExposureMode2d::Manual;
            camera.exposure.iso = preset.exposure_iso;
            camera.exposure.compensation = preset.exposure_compensation;
            camera.shutter.enabled = preset.shutter_enabled;
            camera.shutter.fps = preset.shutter_fps;
            camera.shutter.angle = preset.shutter_angle;
            camera.shutter.opacity = preset.shutter_opacity;

            camera.lens.profile = preset.lens_profile.to_owned();
            camera.lens.intensity = preset.lens_intensity;
            camera.lens.focal_length_mm = Some(preset.focal_length_mm);
            camera.lens.anamorphic_squeeze = None;

            camera.film.profile = preset.film_profile.to_owned();
            camera.film.intensity = preset.film_intensity;
            camera.film.seed = preset.film_seed;

            camera.look.profile = preset.look_profile.to_owned();
            camera.look.intensity = preset.look_intensity;
            camera.lens_surface.rain_profile = if preset.rain_profile.is_empty() {
                None
            } else {
                Some(preset.rain_profile.to_owned())
            };

            camera.aperture.enabled = true;
            camera.aperture.f_stop = preset.f_stop;
            camera.aperture.focus_distance_m = preset.focus_distance_m;
            camera.aperture.focus = amigo_camera_optics_plugin::runtime::CameraFocus2d::Distance {
                meters: preset.focus_distance_m,
            };
            camera.aperture.depth_of_field.max_blur_px = preset.max_blur_px;
            camera.aperture.depth_of_field.focus_width = preset.focus_width;
            camera.aperture.depth_of_field.foreground_blur_boost = preset.foreground_blur_boost;
            camera.aperture.depth_of_field.background_blur_boost = preset.background_blur_boost;
            camera.aperture.depth_of_field.aperture_blades = preset.aperture_blades;
            camera.aperture.depth_of_field.aperture_roundness = preset.aperture_roundness;
            camera.aperture.depth_of_field.aperture_rotation_degrees =
                preset.aperture_rotation_degrees;
            camera.aperture.depth_of_field.sample_count = preset.sample_count;
            camera.aperture.depth_of_field.highlight_threshold = preset.highlight_threshold;
            camera.aperture.depth_of_field.highlight_knee = preset.highlight_knee;
            camera.aperture.depth_of_field.highlight_gain = preset.highlight_gain;
            camera.aperture.depth_of_field.highlight_saturation = preset.highlight_saturation;
            true
        })
    }

    pub fn set_lens_rain_profile_2d(
        &self,
        camera_id: &CameraId,
        profile: impl Into<String>,
    ) -> bool {
        let mut cameras = self
            .cameras_2d
            .lock()
            .expect("camera2d registry mutex should not be poisoned");

        let Some(camera) = cameras.get_mut(camera_id) else {
            return false;
        };

        camera.lens_surface.rain_profile = Some(profile.into());

        self.lens_rain_overrides
            .lock()
            .expect("camera lens rain override mutex should not be poisoned")
            .remove(camera_id);

        true
    }

    pub fn clear_lens_rain_override_2d(&self, camera_id: &CameraId) -> bool {
        self.lens_rain_overrides
            .lock()
            .expect("camera lens rain override mutex should not be poisoned")
            .remove(camera_id)
            .is_some()
    }

    pub fn update_lens_rain_2d<F>(
        &self,
        camera_id: &CameraId,
        assets: Option<&AssetCatalog>,
        update: F,
    ) -> bool
    where
        F: FnOnce(&mut RainGlass2d),
    {
        let Some(camera) = self.get_2d(camera_id) else {
            return false;
        };

        let mut overrides = self
            .lens_rain_overrides
            .lock()
            .expect("camera lens rain override mutex should not be poisoned");

        let mut rain = overrides
            .get(camera_id)
            .copied()
            .or_else(|| camera.resolved_rain_profile(assets))
            .unwrap_or_default();

        update(&mut rain);
        overrides.insert(camera_id.clone(), rain.normalized());
        true
    }

    pub fn resolved_lens_rain_2d(
        &self,
        camera: &Camera2dRuntimeState,
        assets: Option<&AssetCatalog>,
    ) -> Option<RainGlass2d> {
        self.lens_rain_overrides
            .lock()
            .ok()
            .and_then(|overrides| overrides.get(&camera.id).copied())
            .or_else(|| camera.resolved_rain_profile(assets))
            .map(RainGlass2d::normalized)
    }

    pub fn main_camera_id(&self) -> Option<CameraId> {
        let id = CameraId::new("main");
        self.get(&id).map(|camera| camera.id)
    }

    pub fn camera(&self, id: &CameraId) -> Option<Camera> {
        self.get(id)
    }

    pub fn main_camera2d_id(&self) -> Option<CameraId> {
        let cameras = self
            .cameras_2d
            .lock()
            .expect("camera 2d service mutex should not be poisoned");
        if cameras.contains_key(&CameraId::main()) {
            return Some(CameraId::main());
        }
        cameras.keys().next().cloned()
    }

    pub fn main_camera2d(&self) -> Option<Camera2dRuntimeState> {
        let id = self.main_camera2d_id()?;
        self.get_2d(&id)
    }

    pub fn cameras_2d(&self) -> Vec<Camera2dRuntimeState> {
        self.cameras_2d
            .lock()
            .expect("camera 2d service mutex should not be poisoned")
            .values()
            .cloned()
            .collect()
    }

    pub fn camera_by_binding(&self, binding: &amigo_render_api::CameraBinding) -> Option<Camera> {
        let id = CameraId::new(binding.camera_id.clone());
        self.camera(&id).or_else(|| match binding.recovery {
            amigo_render_api::CameraRecovery::Main => {
                self.main_camera_id().and_then(|main| self.camera(&main))
            }
            amigo_render_api::CameraRecovery::None => None,
        })
    }

    pub fn cameras(&self) -> Vec<Camera> {
        self.cameras
            .lock()
            .expect("camera service mutex should not be poisoned")
            .values()
            .cloned()
            .collect()
    }

    pub fn resolved_camera_rig_2d(
        &self,
        camera_id: &CameraId,
        assets: Option<&AssetCatalog>,
        depth_space: amigo_2d_spatial::DepthSpace2d,
    ) -> Option<ResolvedCameraRig2d> {
        self.get_2d(camera_id).map(|camera| {
            let quality = self.quality_profile_2d(camera_id);
            let mut rig = resolve_camera_rig_2d(&camera, assets, depth_space, quality);
            apply_camera_depth_motion_to_rig(&mut rig, self.camera_depth_motion_2d(camera_id));
            rig
        })
    }

    pub fn main_resolved_camera_rig_2d(
        &self,
        assets: Option<&AssetCatalog>,
        depth_space: amigo_2d_spatial::DepthSpace2d,
    ) -> Option<ResolvedCameraRig2d> {
        let camera_id = self.main_camera2d_id()?;
        self.resolved_camera_rig_2d(&camera_id, assets, depth_space)
    }
}
