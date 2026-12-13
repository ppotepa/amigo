use crate::api::CameraDepthMotion2d;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraSway2d {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub z_offset: f32,
    pub zoom: f32,
    pub rotation: f32,
    pub frequency: f32,
    pub phase_seconds: f32,
    pub affects_focus: bool,
    pub camera_z_m: f32,
    pub focus_residual_m: f32,
    pub dolly_signal: f32,
}

impl Default for CameraSway2d {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            z_offset: 0.0,
            zoom: 0.0,
            rotation: 0.0,
            frequency: 0.0,
            phase_seconds: 0.0,
            affects_focus: false,
            camera_z_m: 0.0,
            focus_residual_m: 0.0,
            dolly_signal: 0.0,
        }
    }
}

impl CameraSway2d {
    pub fn normalized(mut self) -> Self {
        self.x = finite_or_zero(self.x).clamp(-1.0, 1.0);
        self.y = finite_or_zero(self.y).clamp(-1.0, 1.0);
        self.z = finite_or_zero(self.z).clamp(-1.0, 1.0);
        self.z_offset = finite_or_zero(self.z_offset).clamp(-1.0, 1.0);
        self.zoom = finite_or_zero(self.zoom).clamp(-1.0, 1.0);
        self.rotation = finite_or_zero(self.rotation).clamp(-1.0, 1.0);
        self.frequency = finite_or_zero(self.frequency).clamp(0.0, 20.0);
        self.phase_seconds = finite_or_zero(self.phase_seconds).max(0.0);
        self.camera_z_m = finite_or_zero(self.camera_z_m).clamp(-50.0, 50.0);
        self.focus_residual_m = finite_or_zero(self.focus_residual_m).clamp(-5.0, 5.0);
        self.dolly_signal = finite_or_zero(self.dolly_signal).clamp(-1.0, 1.0);
        self
    }

    pub fn depth_motion(self) -> CameraDepthMotion2d {
        CameraDepthMotion2d {
            camera_z_m: self.camera_z_m,
            focus_residual_m: self.focus_residual_m,
            dolly_signal: self.dolly_signal,
        }
        .normalized()
    }

    pub fn focus_offset(self) -> f32 {
        if self.affects_focus {
            let periodic = if self.frequency > 0.0 && self.z.abs() > f32::EPSILON {
                (self.phase_seconds * self.frequency).sin() * self.z
            } else {
                0.0
            };
            (periodic + self.z_offset).clamp(-1.0, 1.0)
        } else {
            0.0
        }
    }
}

fn finite_or_zero(value: f32) -> f32 {
    if value.is_finite() {
        value
    } else {
        0.0
    }
}
