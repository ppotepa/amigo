use std::sync::Arc;

use amigo_light_2d_plugin::Material2dLightingMode;
use amigo_math::{ColorRgba, Vec2};
use amigo_particles_2d_plugin::scripting::rhai_api::ParticlesRhaiBindings;
use amigo_particles_2d_plugin::{
    Particle2dSceneService, ParticleAlignMode2d, ParticleBlendMode2d, ParticleEmitter2d,
    ParticleEmitter2dCommand, ParticleLineAnchor2d, ParticleMaterial2d, ParticleShape2d,
    ParticleSimulationSpace2d, ParticleSpawnArea2d, ParticleVelocityMode2d,
};
use amigo_runtime::ServiceRegistry;
use amigo_scene::SceneEntityId;
use amigo_scripting_rhai_api::RhaiDomainBindingsRegistry;

fn services_with_bindings() -> ServiceRegistry {
    let mut services = ServiceRegistry::default();
    amigo_scripting_rhai_api::register_rhai_domain_bindings(&mut services, ParticlesRhaiBindings)
        .unwrap();
    services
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
fn script_can_control_particle_emitter() {
    let mut services = services_with_bindings();
    let particles = register_particles(&mut services);
    particles.queue_emitter(ParticleEmitter2dCommand {
        entity_id: SceneEntityId::new(44),
        entity_name: "emitter".to_owned(),
        emitter: test_particle_emitter(),
    });

    eval_with_world(
        &services,
        r#"
                        world.particles.copy_config("emitter", "emitter");
                        if !world.particles.set_active("emitter", true) {
                            throw("expected particle emitter to exist");
                        }
                        world.particles.set_intensity("emitter", 0.75);
                        world.particles.set_gravity("emitter", 0.0, -120.0);
                        world.particles.set_drag("emitter", 0.5);
                        world.particles.set_wind("emitter", 20.0, 0.0, 0.25);
                        world.particles.set_max_particles("emitter", 12);
                        world.particles.set_lifetime_jitter("emitter", 0.25);
                        world.particles.set_speed_jitter("emitter", 7.0);
                        world.particles.set_local_direction_degrees("emitter", 45.0);
                        world.particles.set_inherit_parent_velocity("emitter", 0.4);
                        world.particles.set_z_index("emitter", 9.0);
                        world.particles.set_spawn_area_rect("emitter", 20.0, 10.0);
                        world.particles.set_spawn_area_line("emitter", 18.0);
                        world.particles.set_spawn_area_ring("emitter", 4.0, 12.0);
                        world.particles.set_shape_line("emitter", 11.0);
                        world.particles.set_shape_mix("emitter", 2.0, 1.0, 1.0);
                        world.particles.set_align("emitter", "emitter");
                        world.particles.set_blend_mode("emitter", "additive");
                        world.particles.set_color_ramp4(
                            "emitter",
                            "linear_rgb",
                            0.0, "FFFFFFFF",
                            0.33, "39D7FFFF",
                            0.66, "246DFFFF",
                            1.0, "00000000"
                        );
                        world.particles.burst("emitter", 3);
                        world.particles.burst_at("emitter", 12.0, -8.0, 2);
                        let yaml = world.particles.export_yaml("emitter");
                        if !yaml.contains("type: ParticleEmitter2D") {
                            throw("expected exported particle yaml");
                        }
                
        "#,
    );

    assert!(particles.is_active("emitter"));
    assert_eq!(particles.intensity("emitter"), 0.75);
    assert_eq!(particles.particle_count("emitter"), 0);
    let emitter = particles.emitter("emitter").expect("emitter should exist");
    assert_eq!(emitter.emitter.max_particles, 12);
    assert_eq!(emitter.emitter.forces.len(), 3);
    assert_eq!(
        emitter.emitter.shape_choices[1].shape,
        ParticleShape2d::Line { length: 14.0 }
    );
    assert_eq!(emitter.emitter.shape_choices.len(), 3);
    assert_eq!(emitter.emitter.align, ParticleAlignMode2d::Emitter);
    assert_eq!(emitter.emitter.blend_mode, ParticleBlendMode2d::Additive);
    assert_eq!(emitter.emitter.lifetime_jitter, 0.25);
    assert_eq!(emitter.emitter.speed_jitter, 7.0);
    assert_eq!(emitter.emitter.z_index, 9.0);
    assert!((emitter.emitter.local_direction_radians.to_degrees() - 45.0).abs() < 0.001);
    assert_eq!(emitter.emitter.inherit_parent_velocity, 0.4);
    assert!(emitter.emitter.color_ramp.is_some());
}
