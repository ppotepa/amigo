use crate::api::CameraDepthMotion2d;

use crate::runtime::sway::CameraSway2d;
use amigo_camera::CameraId;

use super::CameraService;

impl CameraService {
    pub fn set_sway_amounts_2d(
        &self,
        camera_id: &CameraId,
        x: f32,
        y: f32,
        z: f32,
        zoom: f32,
        rotation: f32,
    ) -> bool {
        if ![x, y, z, zoom, rotation]
            .iter()
            .all(|value| value.is_finite())
        {
            return false;
        }

        let mut sways = self
            .sway_2d
            .lock()
            .expect("camera sway mutex should not be poisoned");
        let mut sway = sways.get(camera_id).copied().unwrap_or_default();
        sway.x = x;
        sway.y = y;
        sway.z = z;
        sway.zoom = zoom;
        sway.rotation = rotation;
        sways.insert(camera_id.clone(), sway.normalized());
        true
    }

    pub fn set_sway_frequency_2d(&self, camera_id: &CameraId, frequency: f32) -> bool {
        if !frequency.is_finite() {
            return false;
        }

        let mut sways = self
            .sway_2d
            .lock()
            .expect("camera sway mutex should not be poisoned");
        let mut sway = sways.get(camera_id).copied().unwrap_or_default();
        sway.frequency = frequency;
        sways.insert(camera_id.clone(), sway.normalized());
        true
    }

    pub fn set_sway_z_offset_2d(&self, camera_id: &CameraId, z_offset: f32) -> bool {
        if !z_offset.is_finite() {
            return false;
        }

        let mut sways = self
            .sway_2d
            .lock()
            .expect("camera sway mutex should not be poisoned");
        let mut sway = sways.get(camera_id).copied().unwrap_or_default();
        sway.z_offset = z_offset;
        sways.insert(camera_id.clone(), sway.normalized());
        true
    }

    pub fn set_camera_z_m_2d(&self, camera_id: &CameraId, camera_z_m: f32) -> bool {
        if !camera_z_m.is_finite() {
            return false;
        }

        let mut sways = self
            .sway_2d
            .lock()
            .expect("camera sway mutex should not be poisoned");
        let mut sway = sways.get(camera_id).copied().unwrap_or_default();
        sway.camera_z_m = camera_z_m;
        sways.insert(camera_id.clone(), sway.normalized());
        true
    }

    pub fn set_focus_residual_m_2d(&self, camera_id: &CameraId, focus_residual_m: f32) -> bool {
        if !focus_residual_m.is_finite() {
            return false;
        }

        let mut sways = self
            .sway_2d
            .lock()
            .expect("camera sway mutex should not be poisoned");
        let mut sway = sways.get(camera_id).copied().unwrap_or_default();
        sway.focus_residual_m = focus_residual_m;
        sways.insert(camera_id.clone(), sway.normalized());
        true
    }

    pub fn set_dolly_signal_2d(&self, camera_id: &CameraId, dolly_signal: f32) -> bool {
        if !dolly_signal.is_finite() {
            return false;
        }

        let mut sways = self
            .sway_2d
            .lock()
            .expect("camera sway mutex should not be poisoned");
        let mut sway = sways.get(camera_id).copied().unwrap_or_default();
        sway.dolly_signal = dolly_signal;
        sways.insert(camera_id.clone(), sway.normalized());
        true
    }

    pub fn set_sway_affects_focus_2d(&self, camera_id: &CameraId, affects_focus: bool) -> bool {
        let mut sways = self
            .sway_2d
            .lock()
            .expect("camera sway mutex should not be poisoned");
        let mut sway = sways.get(camera_id).copied().unwrap_or_default();
        sway.affects_focus = affects_focus;
        sways.insert(camera_id.clone(), sway.normalized());
        true
    }

    pub fn clear_sway_2d(&self, camera_id: &CameraId) -> bool {
        self.sway_2d
            .lock()
            .expect("camera sway mutex should not be poisoned")
            .remove(camera_id)
            .is_some()
    }

    pub fn active_sway_2d(&self, camera_id: &CameraId) -> CameraSway2d {
        self.sway_2d
            .lock()
            .expect("camera sway mutex should not be poisoned")
            .get(camera_id)
            .copied()
            .unwrap_or_default()
    }

    pub fn camera_depth_motion_2d(&self, camera_id: &CameraId) -> CameraDepthMotion2d {
        self.active_sway_2d(camera_id).depth_motion()
    }

    pub fn main_camera_depth_motion_2d(&self) -> Option<CameraDepthMotion2d> {
        let camera_id = self.main_camera2d_id()?;
        Some(self.camera_depth_motion_2d(&camera_id))
    }

    pub fn tick_sway_2d(&self, delta_seconds: f32) {
        if !delta_seconds.is_finite() || delta_seconds <= 0.0 {
            return;
        }

        let mut sways = self
            .sway_2d
            .lock()
            .expect("camera sway mutex should not be poisoned");
        for sway in sways.values_mut() {
            sway.phase_seconds = (sway.phase_seconds + delta_seconds).rem_euclid(3600.0);
        }
    }
}
