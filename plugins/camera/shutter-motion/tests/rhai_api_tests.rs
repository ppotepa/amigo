use std::sync::Arc;

use amigo_math::{Transform3, Vec2, Vec3};
use amigo_runtime::ServiceRegistry;
use amigo_scene::{
    EntityPoolSceneCommand, EntityPoolSceneService, LifetimeSceneService, SceneEntityId,
    SceneService,
};
use amigo_scripting_rhai_api::RhaiDomainBindingsRegistry;
use amigo_shutter_motion_plugin::scripting::rhai_api::{
    MotionRhaiBindings, ProjectilesRhaiBindings,
};
use amigo_shutter_motion_plugin::{
    Facing2d, Motion2dSceneService, MotionAnimationState, MotionController2d,
    MotionController2dCommand, MotionIntent2d, MotionProfile2d, MotionState2d, ProjectileEmitter2d,
    ProjectileEmitter2dCommand,
};

fn services_with_bindings() -> ServiceRegistry {
    let mut services = ServiceRegistry::default();
    amigo_scripting_rhai_api::register_rhai_domain_bindings(&mut services, MotionRhaiBindings)
        .unwrap();
    amigo_scripting_rhai_api::register_rhai_domain_bindings(&mut services, ProjectilesRhaiBindings)
        .unwrap();
    services
}

fn eval_with_world(services: &ServiceRegistry, script: &str) {
    let registry = services
        .required::<RhaiDomainBindingsRegistry>()
        .expect("shutter-motion registers its rhai bindings");
    let mut engine = rhai::Engine::new();
    let mut scope = rhai::Scope::new();
    for bindings in registry.all() {
        bindings.register_api(&mut engine);
    }
    for (namespace, value) in registry.world_values(services) {
        scope.push(namespace, value);
    }
    engine
        .run_with_scope(&mut scope, script)
        .expect("script runs");
}

fn motion_scene_with_player(services: &mut ServiceRegistry) -> Arc<Motion2dSceneService> {
    services.register(Motion2dSceneService::default()).unwrap();
    let motion_scene = services.required::<Motion2dSceneService>().unwrap();
    motion_scene.queue_motion_controller(MotionController2dCommand {
        entity_id: SceneEntityId::new(1),
        entity_name: "playground-sidescroller-player".to_owned(),
        controller: MotionController2d {
            params: MotionProfile2d {
                max_speed: 180.0,
                acceleration: 900.0,
                deceleration: 1200.0,
                air_acceleration: 500.0,
                gravity: 900.0,
                jump_velocity: -360.0,
                terminal_velocity: 720.0,
            },
        },
    });
    assert!(motion_scene.sync_motion_state(
        "playground-sidescroller-player",
        MotionState2d {
            grounded: true,
            facing: Facing2d::Right,
            animation: MotionAnimationState::Run,
            velocity: Vec2::new(12.0, -4.0),
        }
    ));
    motion_scene
}

#[test]
fn motion_namespace_drives_controller_and_reads_state() {
    let mut services = services_with_bindings();
    let motion_scene = motion_scene_with_player(&mut services);

    eval_with_world(
        &services,
        r#"
            let state = motion.state("playground-sidescroller-player");
            if !state.grounded { throw("state should expose grounded"); }
            if state.facing != "right" { throw("state should expose facing"); }
            if state.animation != "run" { throw("state should expose animation"); }
            if state.velocity_x < 10.0 { throw("state should expose velocity_x"); }
            if !motion.drive("playground-sidescroller-player", -1.0, true, false, 0.016) {
                throw("drive should succeed");
            }
        "#,
    );

    assert_eq!(
        motion_scene.motion_intent("playground-sidescroller-player"),
        Some(MotionIntent2d {
            move_x: -1.0,
            jump_pressed: true,
            jump_held: false,
        })
    );
}

#[test]
fn projectiles_fire_from_activates_pooled_projectile() {
    let mut services = services_with_bindings();
    services.register(SceneService::default()).unwrap();
    services.register(Motion2dSceneService::default()).unwrap();
    services
        .register(EntityPoolSceneService::default())
        .unwrap();
    services.register(LifetimeSceneService::default()).unwrap();
    let scene = services.required::<SceneService>().unwrap();
    let motion_scene = services.required::<Motion2dSceneService>().unwrap();
    let pool_scene = services.required::<EntityPoolSceneService>().unwrap();

    scene.spawn_with_transform(
        "player",
        Transform3 {
            translation: Vec3::new(10.0, 20.0, 0.0),
            rotation_euler: Vec3::new(0.0, 0.0, 0.0),
            ..Transform3::default()
        },
    );
    scene.spawn_with_transform(
        "bullet-a",
        Transform3 {
            translation: Vec3::new(-100.0, -100.0, 0.0),
            ..Transform3::default()
        },
    );
    let _ = scene.set_visible("bullet-a", false);
    let _ = scene.set_simulation_enabled("bullet-a", false);
    let _ = scene.set_collision_enabled("bullet-a", false);

    pool_scene.queue(EntityPoolSceneCommand::new(
        "test",
        "bullets",
        vec!["bullet-a".to_owned()],
    ));
    motion_scene.queue_projectile_emitter(ProjectileEmitter2dCommand {
        entity_id: SceneEntityId::new(3),
        entity_name: "player-gun".to_owned(),
        emitter: ProjectileEmitter2d {
            pool: "bullets".to_owned(),
            speed: 100.0,
            spawn_offset: Vec2::new(5.0, 0.0),
            inherit_velocity_scale: 0.0,
        },
    });

    eval_with_world(
        &services,
        r#"
            if !projectiles.fire_from("player-gun", "player") {
                throw("fire_from should activate projectile");
            }
        "#,
    );

    assert!(scene.is_visible("bullet-a"));
    assert!(scene.is_simulation_enabled("bullet-a"));
    assert!(scene.is_collision_enabled("bullet-a"));
    assert_eq!(
        pool_scene.active_members("bullets"),
        vec!["bullet-a".to_owned()]
    );
    let bullet_transform = scene
        .transform_of("bullet-a")
        .expect("projectile should have a transform");
    assert_eq!(bullet_transform.translation, Vec3::new(15.0, 20.0, 0.0));
}

#[test]
fn projectiles_release_returns_pooled_projectile_without_teleporting() {
    let mut services = services_with_bindings();
    services.register(SceneService::default()).unwrap();
    services
        .register(EntityPoolSceneService::default())
        .unwrap();
    let scene = services.required::<SceneService>().unwrap();
    let pool_scene = services.required::<EntityPoolSceneService>().unwrap();
    let projectile_transform = Transform3 {
        translation: Vec3::new(42.0, -7.0, 0.0),
        ..Transform3::default()
    };
    scene.spawn_with_transform("bullet-a", projectile_transform);
    pool_scene.queue(EntityPoolSceneCommand::new(
        "test",
        "bullets",
        vec!["bullet-a".to_owned()],
    ));
    assert_eq!(
        pool_scene.acquire(&scene, "bullets"),
        Some("bullet-a".to_owned())
    );

    eval_with_world(
        &services,
        r#"
            if !projectiles.release("bullets", "bullet-a") {
                throw("release should return active projectile");
            }
        "#,
    );

    assert!(!scene.is_visible("bullet-a"));
    assert!(!scene.is_simulation_enabled("bullet-a"));
    assert!(!scene.is_collision_enabled("bullet-a"));
    assert_eq!(scene.transform_of("bullet-a"), Some(projectile_transform));
    assert!(pool_scene.active_members("bullets").is_empty());
    assert_eq!(
        pool_scene.acquire(&scene, "bullets"),
        Some("bullet-a".to_owned())
    );
}
