use std::sync::Arc;

use amigo_input_actions::InputActionService;
use amigo_input_api::InputState;
use amigo_runtime::ServiceRegistry;
use amigo_scripting_rhai_api::RhaiDomainBindings;
use amigo_shutter_motion_plugin::{FreeflightMotionIntent2d, Motion2dSceneService};
use rhai::Dynamic;

use amigo_particles_2d_plugin::Particle2dSceneService;

/// Installs `world.arcade`, which composes shutter-motion and particle emitters.
pub struct ArcadeRhaiBindings;

impl RhaiDomainBindings for ArcadeRhaiBindings {
    fn namespace(&self) -> &'static str {
        "arcade"
    }

    fn register_api(&self, engine: &mut rhai::Engine) {
        register_api(engine);
    }

    fn world_value(&self, services: &ServiceRegistry) -> Option<Dynamic> {
        Some(Dynamic::from(ArcadeApi {
            actions: services.resolve::<InputActionService>(),
            input_state: services.resolve::<InputState>(),
            motion: services.resolve::<Motion2dSceneService>(),
            particles: services.resolve::<Particle2dSceneService>(),
        }))
    }
}

#[derive(Clone)]
pub struct ArcadeApi {
    pub(crate) actions: Option<Arc<InputActionService>>,
    pub(crate) input_state: Option<Arc<InputState>>,
    pub(crate) motion: Option<Arc<Motion2dSceneService>>,
    pub(crate) particles: Option<Arc<Particle2dSceneService>>,
}

impl ArcadeApi {
    pub fn drive_freeflight(
        &mut self,
        entity_name: &str,
        thrust_action: &str,
        turn_action: &str,
    ) -> bool {
        self.drive_freeflight_internal(entity_name, thrust_action, turn_action, None)
            .0
    }

    pub fn drive_freeflight_with_emitter(
        &mut self,
        entity_name: &str,
        emitter_name: &str,
        thrust_action: &str,
        turn_action: &str,
    ) -> bool {
        let (motion_ok, particles_ok) = self.drive_freeflight_internal(
            entity_name,
            thrust_action,
            turn_action,
            Some(emitter_name),
        );
        motion_ok && particles_ok
    }

    fn drive_freeflight_internal(
        &self,
        entity_name: &str,
        thrust_action: &str,
        turn_action: &str,
        emitter_name: Option<&str>,
    ) -> (bool, bool) {
        let (Some(actions), Some(input_state), Some(motion)) = (
            self.actions.as_ref(),
            self.input_state.as_ref(),
            self.motion.as_ref(),
        ) else {
            return (false, emitter_name.is_none());
        };

        let thrust = actions.axis(input_state, thrust_action);
        let turn = actions.axis(input_state, turn_action);
        let motion_ok = motion.drive_freeflight(
            entity_name,
            FreeflightMotionIntent2d {
                thrust,
                strafe: 0.0,
                turn,
            },
        );

        let Some(emitter_name) = emitter_name else {
            return (motion_ok, true);
        };
        let Some(particles) = self.particles.as_ref() else {
            return (motion_ok, false);
        };

        let intensity = thrust.abs().clamp(0.0, 1.0);
        let active_ok = particles.set_active(emitter_name, intensity > 0.01);
        let intensity_ok = particles.set_intensity(emitter_name, intensity);
        (motion_ok, active_ok && intensity_ok)
    }
}

pub(crate) fn register_api(engine: &mut rhai::Engine) {
    engine
        .register_type_with_name::<ArcadeApi>("WorldArcade")
        .register_fn("drive_freeflight", ArcadeApi::drive_freeflight)
        .register_fn(
            "drive_freeflight_with_emitter",
            ArcadeApi::drive_freeflight_with_emitter,
        );
}
