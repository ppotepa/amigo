use amigo_math::{Curve1d, Vec2};
use amigo_runtime::ServiceRegistry;
use amigo_scene::{
    build_scene_hydration_plan_with_registries, format_scene_command,
    load_scene_document_from_str_with_component_schemas, register_scene_component_plugin_spec,
    ComponentGraphProviderRegistry, ComponentHydratorRegistry, ComponentMetadataProviderRegistry,
    ComponentSchemaRegistry, SceneCommand,
};
use amigo_shutter_motion_plugin::scene::{
    motion_controller_2d_plugin_scene_command, Bounds2dSceneCommand, Bounds2dSceneComponentSpec,
    BoundsBehavior2dSceneCommand, FreeflightMotion2dSceneCommand,
    FreeflightMotion2dSceneComponentSpec, MotionController2dSceneCommand,
    MotionController2dSceneComponentSpec, ProjectileEmitter2dSceneCommand,
    ProjectileEmitter2dSceneComponentSpec, Velocity2dSceneCommand, Velocity2dSceneComponentSpec,
};

fn registry() -> ServiceRegistry {
    let mut registry = ServiceRegistry::default();
    registry
        .register(ComponentSchemaRegistry::default())
        .unwrap();
    registry
        .register(ComponentHydratorRegistry::default())
        .unwrap();
    registry
        .register(ComponentGraphProviderRegistry::default())
        .unwrap();
    registry
        .register(ComponentMetadataProviderRegistry::default())
        .unwrap();
    register_scene_component_plugin_spec::<Velocity2dSceneComponentSpec>(&mut registry).unwrap();
    register_scene_component_plugin_spec::<Bounds2dSceneComponentSpec>(&mut registry).unwrap();
    register_scene_component_plugin_spec::<FreeflightMotion2dSceneComponentSpec>(&mut registry)
        .unwrap();
    register_scene_component_plugin_spec::<MotionController2dSceneComponentSpec>(&mut registry)
        .unwrap();
    register_scene_component_plugin_spec::<ProjectileEmitter2dSceneComponentSpec>(&mut registry)
        .unwrap();
    registry
}

fn plugin_payload<T: 'static + Clone>(command: &SceneCommand) -> Option<T> {
    command
        .plugin_command()
        .and_then(|command| command.payload_as::<T>())
        .cloned()
}

#[test]
fn hydrates_motion_components_written_with_legacy_type_names() {
    let registry = registry();
    let schemas = registry.required::<ComponentSchemaRegistry>().unwrap();
    let hydrators = registry.required::<ComponentHydratorRegistry>().unwrap();
    let document = load_scene_document_from_str_with_component_schemas(
        r#####"
version: 1
scene:
  id: motion
entities:
  - id: ship
    name: motion-ship
    components:
      - type: Velocity2D
        velocity: { x: 3.0, y: 4.0 }
      - type: Bounds2D
        min: { x: 0.0, y: 0.0 }
        max: { x: 10.0, y: 20.0 }
        behavior: bounce
        restitution: -2.0
      - type: MotionController2D
        max_speed: 180.0
        acceleration: 900.0
        deceleration: 1200.0
        air_acceleration: 500.0
        gravity: 900.0
        jump_velocity: -360.0
        terminal_velocity: 720.0
      - type: ProjectileEmitter2D
        pool: bullets
        speed: 500.0
        inherit_velocity_scale: 0.5
      - type: FreeflightMotion2D
        thrust_acceleration: 100.0
        reverse_acceleration: 50.0
        strafe_acceleration: 20.0
        turn_acceleration: 8.0
        linear_damping: 2.0
        turn_damping: 3.0
        max_speed: 300.0
        max_angular_speed: 4.0
        thrust_response_curve:
          kind: ease_out
        reverse_response_curve:
          kind: ease_in
        strafe_response_curve:
          kind: constant
          value: 0.5
        turn_response_curve:
          kind: smooth_step
"#####,
        Some(schemas.as_ref()),
    )
    .expect("motion scene should parse through legacy aliases");

    let plan = build_scene_hydration_plan_with_registries(
        "test-mod",
        &document,
        Some(hydrators.as_ref()),
        Some(schemas.as_ref()),
        None,
    )
    .expect("motion hydration plan should build");

    let velocity = plan
        .commands
        .iter()
        .find_map(plugin_payload::<Velocity2dSceneCommand>)
        .expect("velocity command");
    assert_eq!(velocity.entity_name, "motion-ship");
    assert_eq!(velocity.velocity, Vec2::new(3.0, 4.0));

    let bounds = plan
        .commands
        .iter()
        .find_map(plugin_payload::<Bounds2dSceneCommand>)
        .expect("bounds command");
    assert_eq!(bounds.max, Vec2::new(10.0, 20.0));
    assert_eq!(
        bounds.behavior,
        BoundsBehavior2dSceneCommand::Bounce { restitution: 0.0 }
    );

    let controller = plan
        .commands
        .iter()
        .find_map(plugin_payload::<MotionController2dSceneCommand>)
        .expect("controller command");
    assert_eq!(controller.max_speed, 180.0);
    assert_eq!(controller.terminal_velocity, 720.0);

    let projectile = plan
        .commands
        .iter()
        .find_map(plugin_payload::<ProjectileEmitter2dSceneCommand>)
        .expect("projectile command");
    assert_eq!(projectile.pool, "bullets");
    assert_eq!(projectile.spawn_offset, Vec2::ZERO);
    assert_eq!(projectile.inherit_velocity_scale, 0.5);

    let freeflight = plan
        .commands
        .iter()
        .find_map(plugin_payload::<FreeflightMotion2dSceneCommand>)
        .expect("freeflight command");
    assert_eq!(freeflight.thrust_response_curve, Curve1d::EaseOut);
    assert_eq!(freeflight.reverse_response_curve, Curve1d::EaseIn);
    assert_eq!(freeflight.strafe_response_curve, Curve1d::Constant(0.5));
    assert_eq!(freeflight.turn_response_curve, Curve1d::SmoothStep);
}

#[test]
fn motion_controller_commands_use_canonical_surface() {
    let command = MotionController2dSceneCommand::new(
        "playground-sidescroller",
        "playground-sidescroller-player",
        180.0,
        900.0,
        1200.0,
        500.0,
        900.0,
        -360.0,
        720.0,
    );

    let motion_command = SceneCommand::plugin(motion_controller_2d_plugin_scene_command(command));

    assert_eq!(
        plugin_payload::<MotionController2dSceneCommand>(&motion_command)
            .expect("motion command should be available")
            .entity_name,
        "playground-sidescroller-player"
    );
    assert_eq!(
        format_scene_command(&motion_command),
        "scene.plugin(amigo.camera.shutter-motion.scene-command.MotionController2d)"
    );
}
