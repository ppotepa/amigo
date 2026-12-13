use super::focus_transition::{
    apply_focus_transition_target, focus_transition_start_for, lerp_focus_transition_target,
    transition_target_for_depth,
};
use crate::{CameraFocusTarget2dService, CameraFocusTransition2d};
use amigo_camera::CameraId;

use super::CameraService;

impl CameraService {
    pub fn focus_2d_on_target(
        &self,
        camera_id: &CameraId,
        selector: &str,
        targets: &CameraFocusTarget2dService,
        duration_seconds: f32,
    ) -> bool {
        let Some(resolved) = targets.resolve(selector) else {
            return false;
        };
        let Some(camera) = self.get_2d(camera_id) else {
            return false;
        };
        let end = transition_target_for_depth(&resolved.target.depth);

        if duration_seconds <= 0.0 {
            self.focus_transitions_2d
                .lock()
                .expect("camera focus transition mutex should not be poisoned")
                .remove(camera_id);
            return self.update_camera_2d(camera_id, |camera| {
                camera.aperture.enabled = true;
                apply_focus_transition_target(&mut camera.aperture, &end);
                true
            });
        }

        let start = focus_transition_start_for(&camera, &end);
        self.focus_transitions_2d
            .lock()
            .expect("camera focus transition mutex should not be poisoned")
            .insert(
                camera_id.clone(),
                CameraFocusTransition2d {
                    selector: resolved.selector,
                    elapsed_seconds: 0.0,
                    duration_seconds: duration_seconds.max(0.001),
                    start,
                    end,
                },
            );
        self.update_camera_2d(camera_id, |camera| {
            camera.aperture.enabled = true;
            true
        })
    }

    pub fn tick_focus_transitions_2d(&self, delta_seconds: f32) {
        let delta_seconds = if delta_seconds.is_finite() {
            delta_seconds.max(0.0)
        } else {
            0.0
        };
        let transitions = self
            .focus_transitions_2d
            .lock()
            .expect("camera focus transition mutex should not be poisoned")
            .clone();
        let mut finished = Vec::new();

        for (camera_id, mut transition) in transitions {
            transition.elapsed_seconds += delta_seconds;
            let t = (transition.elapsed_seconds / transition.duration_seconds.max(0.001))
                .clamp(0.0, 1.0);
            let eased = t * t * (3.0 - 2.0 * t);
            let target = lerp_focus_transition_target(&transition.start, &transition.end, eased);
            let _ = self.update_camera_2d(&camera_id, |camera| {
                camera.aperture.enabled = true;
                apply_focus_transition_target(&mut camera.aperture, &target);
                true
            });

            if t >= 1.0 {
                finished.push(camera_id);
            } else {
                self.focus_transitions_2d
                    .lock()
                    .expect("camera focus transition mutex should not be poisoned")
                    .insert(camera_id, transition);
            }
        }

        if !finished.is_empty() {
            let mut active = self
                .focus_transitions_2d
                .lock()
                .expect("camera focus transition mutex should not be poisoned");
            for camera_id in finished {
                active.remove(&camera_id);
            }
        }
    }

    pub fn active_focus_transition_2d(
        &self,
        camera_id: &CameraId,
    ) -> Option<CameraFocusTransition2d> {
        self.focus_transitions_2d
            .lock()
            .expect("camera focus transition mutex should not be poisoned")
            .get(camera_id)
            .cloned()
    }
}
