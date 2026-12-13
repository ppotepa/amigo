use std::collections::BTreeMap;
use std::sync::Arc;

use amigo_behavior::scripting::rhai_api::ArcadeRhaiBindings;
use amigo_input_actions::{InputActionBinding, InputActionId, InputActionMap, InputActionService};
use amigo_input_api::{InputState, KeyCode};
use amigo_light_2d_plugin::Material2dLightingMode;
use amigo_math::{ColorRgba, Vec2};
use amigo_particles_2d_plugin::{
    Particle2dSceneService, ParticleAlignMode2d, ParticleBlendMode2d, ParticleEmitter2d,
    ParticleEmitter2dCommand, ParticleLineAnchor2d, ParticleMaterial2d, ParticleShape2d,
    ParticleSimulationSpace2d, ParticleSpawnArea2d, ParticleVelocityMode2d,
};
use amigo_runtime::ServiceRegistry;
use amigo_scene::SceneEntityId;
use amigo_scripting_rhai_api::RhaiDomainBindingsRegistry;
use amigo_shutter_motion_plugin::{
    FreeflightMotion2dCommand, FreeflightMotionProfile2d, FreeflightMotionState2d,
    Motion2dSceneService,
};

fn services_with_bindings() -> ServiceRegistry {
    let mut services = ServiceRegistry::default();
    amigo_scripting_rhai_api::register_rhai_domain_bindings(&mut services, ArcadeRhaiBindings)
        .unwrap();
    services
}

fn register_input(services: &mut ServiceRegistry) -> Arc<InputState> {
    services.register(InputState::default()).unwrap();
    services.required::<InputState>().unwrap()
}

fn register_actions(services: &mut ServiceRegistry) -> Arc<InputActionService> {
    services.register(InputActionService::default()).unwrap();
    services.required::<InputActionService>().unwrap()
}

fn register_motion(services: &mut ServiceRegistry) -> Arc<Motion2dSceneService> {
    services.register(Motion2dSceneService::default()).unwrap();
    services.required::<Motion2dSceneService>().unwrap()
}

fn register_particles(services: &mut ServiceRegistry) -> Arc<Particle2dSceneService> {
    services
        .register(Particle2dSceneService::default())
        .unwrap();
    services.required::<Particle2dSceneService>().unwrap()
}

fn eval_with_world(services: &ServiceRegistry, script: &str) {
    let registry = services
        .required::<RhaiDomainBindingsRegistry>()
        .expect("particles registers its rhai bindings");
    let mut engine = rhai::Engine::new();
    let mut scope = rhai::Scope::new();
    let mut world = rhai::Map::new();
    for bindings in registry.all() {
        bindings.register_api(&mut engine);
    }
    for (namespace, value) in registry.world_values(services) {
        world.insert(namespace.into(), value);
    }
    scope.push("world", world);
    engine
        .run_with_scope(&mut scope, script)
        .expect("script runs");
}
fn test_freeflight_profile() -> FreeflightMotionProfile2d {
    FreeflightMotionProfile2d {
        thrust_acceleration: 1.0,
        reverse_acceleration: 1.0,
        strafe_acceleration: 0.0,
        turn_acceleration: 1.0,
        linear_damping: 0.0,
        turn_damping: 0.0,
        max_speed: 10.0,
        max_angular_speed: 10.0,
        thrust_response_curve: amigo_math::Curve1d::Linear,
        reverse_response_curve: amigo_math::Curve1d::Linear,
        strafe_response_curve: amigo_math::Curve1d::Linear,
        turn_response_curve: amigo_math::Curve1d::Linear,
    }
}

fn test_particle_emitter() -> ParticleEmitter2d {
    ParticleEmitter2d {
        attached_to: None,
        local_offset: Vec2::ZERO,
        local_direction_radians: 0.0,
        spawn_area: ParticleSpawnArea2d::Point,
        active: false,
        spawn_rate: 10.0,
        max_particles: 16,
        particle_lifetime: 1.0,
        lifetime_jitter: 0.0,
        initial_speed: 0.0,
        speed_jitter: 0.0,
        spread_radians: 0.0,
        inherit_parent_velocity: 0.0,
        velocity_mode: ParticleVelocityMode2d::Free,
        simulation_space: ParticleSimulationSpace2d::World,
        initial_size: 1.0,
        final_size: 1.0,
        size_jitter: 0.0,
        color: ColorRgba::WHITE,
        color_ramp: None,
        render_layer: String::new(),
        z_index: 1.0,
        shape: ParticleShape2d::Circle { segments: 8 },
        shape_choices: Vec::new(),
        shape_over_lifetime: Vec::new(),
        line_anchor: ParticleLineAnchor2d::Center,
        align: ParticleAlignMode2d::Velocity,
        blend_mode: ParticleBlendMode2d::Alpha,
        motion_stretch: None,
        material: ParticleMaterial2d {
            lighting_mode: Material2dLightingMode::Unlit,
            receives_light: false,
            light_response: 1.0,
            light_receiver: None,
        },
        light: None,
        emission_rate_curve: amigo_math::Curve1d::Constant(1.0),
        size_curve: amigo_math::Curve1d::Constant(1.0),
        alpha_curve: amigo_math::Curve1d::Constant(1.0),
        speed_curve: amigo_math::Curve1d::Constant(1.0),
        forces: Vec::new(),
    }
}

#[test]
fn script_can_drive_freeflight_with_arcade_actions() {
    let mut services = services_with_bindings();
    let input = register_input(&mut services);
    input.set_key(KeyCode::W, true);
    input.set_key(KeyCode::D, true);

    let actions = register_actions(&mut services);
    actions.register_map(
        InputActionMap {
            id: "gameplay".to_owned(),
            actions: BTreeMap::from([
                (
                    InputActionId::new("actor.thrust"),
                    InputActionBinding::Axis {
                        positive: vec![KeyCode::W],
                        negative: vec![KeyCode::S],
                    },
                ),
                (
                    InputActionId::new("actor.turn"),
                    InputActionBinding::Axis {
                        positive: vec![KeyCode::A],
                        negative: vec![KeyCode::D],
                    },
                ),
            ]),
        },
        true,
    );

    let motion = register_motion(&mut services);
    motion.queue_freeflight(FreeflightMotion2dCommand {
        entity_id: SceneEntityId::new(7),
        entity_name: "actor".to_owned(),
        profile: test_freeflight_profile(),
        initial_state: FreeflightMotionState2d::default(),
    });

    eval_with_world(
        &services,
        r#"
            if !world.arcade.drive_freeflight("actor", "actor.thrust", "actor.turn") {
            throw("arcade drive should succeed");
            }
        "#,
    );

    let intent = motion
        .freeflight_intent("actor")
        .expect("actor should have freeflight intent");
    assert_eq!(intent.thrust, 1.0);
    assert_eq!(intent.turn, -1.0);
}

#[test]
fn script_can_drive_freeflight_with_arcade_emitter() {
    let mut services = services_with_bindings();
    let input = register_input(&mut services);
    input.set_key(KeyCode::W, true);

    let actions = register_actions(&mut services);
    actions.register_map(
        InputActionMap {
            id: "gameplay".to_owned(),
            actions: BTreeMap::from([
                (
                    InputActionId::new("actor.thrust"),
                    InputActionBinding::Axis {
                        positive: vec![KeyCode::W],
                        negative: vec![KeyCode::S],
                    },
                ),
                (
                    InputActionId::new("actor.turn"),
                    InputActionBinding::Axis {
                        positive: vec![KeyCode::A],
                        negative: vec![KeyCode::D],
                    },
                ),
            ]),
        },
        true,
    );

    let motion = register_motion(&mut services);
    motion.queue_freeflight(FreeflightMotion2dCommand {
        entity_id: SceneEntityId::new(8),
        entity_name: "actor".to_owned(),
        profile: test_freeflight_profile(),
        initial_state: FreeflightMotionState2d::default(),
    });

    let particles = register_particles(&mut services);
    particles.queue_emitter(ParticleEmitter2dCommand {
        entity_id: SceneEntityId::new(45),
        entity_name: "emitter".to_owned(),
        emitter: test_particle_emitter(),
    });

    eval_with_world(
        &services,
        r#"

            if !world.arcade.drive_freeflight_with_emitter("actor", "emitter", "actor.thrust", "actor.turn") {
            throw("arcade drive with emitter should succeed");
            }
        "#,
    );

    let intent = motion
        .freeflight_intent("actor")
        .expect("actor should have freeflight intent");
    assert_eq!(intent.thrust, 1.0);
    assert!(particles.is_active("emitter"));
    assert_eq!(particles.intensity("emitter"), 1.0);
}
