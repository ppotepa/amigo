use amigo_2d_physics::{
    AabbCollider2dDocument, AabbCollider2dSceneCommand, AabbCollider2dSceneComponentSpec,
    CircleCollider2dSceneCommand, CircleCollider2dSceneComponentSpec, KinematicBody2dDocument,
    KinematicBody2dSceneCommand, KinematicBody2dSceneComponentSpec, StaticCollider2dSceneCommand,
    StaticCollider2dSceneComponentSpec, Trigger2dSceneCommand, Trigger2dSceneComponentSpec,
};
use amigo_math::Vec2;
use amigo_runtime::ServiceRegistry;
use amigo_scene::{
    ComponentGraphProviderRegistry, ComponentHydratorRegistry, ComponentMetadataProviderRegistry,
    ComponentSchemaRegistry, SceneCommand, build_scene_hydration_plan_with_registries,
    load_scene_document_from_str_with_component_schemas, register_scene_component_plugin_spec,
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
    register_scene_component_plugin_spec::<KinematicBody2dSceneComponentSpec>(&mut registry)
        .unwrap();
    register_scene_component_plugin_spec::<AabbCollider2dSceneComponentSpec>(&mut registry)
        .unwrap();
    register_scene_component_plugin_spec::<StaticCollider2dSceneComponentSpec>(&mut registry)
        .unwrap();
    register_scene_component_plugin_spec::<CircleCollider2dSceneComponentSpec>(&mut registry)
        .unwrap();
    register_scene_component_plugin_spec::<Trigger2dSceneComponentSpec>(&mut registry).unwrap();
    registry
}

fn plugin_payload<T: 'static + Clone>(command: &SceneCommand) -> Option<T> {
    command
        .plugin_command()
        .and_then(|command| command.payload_as::<T>())
        .cloned()
}

#[test]
fn hydrates_physics_components_written_with_legacy_type_names() {
    let registry = registry();
    let schemas = registry.required::<ComponentSchemaRegistry>().unwrap();
    let hydrators = registry.required::<ComponentHydratorRegistry>().unwrap();
    let document = load_scene_document_from_str_with_component_schemas(
        r#####"
version: 1
scene:
  id: physics
entities:
  - id: player
    name: physics-player
    components:
      - type: KinematicBody2D
        velocity: { x: 1.0, y: 2.0 }
        terminal_velocity: 720.0
      - type: AabbCollider2D
        size: { x: 20.0, y: 30.0 }
        offset: { x: 0.0, y: 1.0 }
        layer: player
        mask: [world, trigger]
      - type: CircleCollider2D
        radius: -4.0
        offset: { x: 0.0, y: 2.0 }
  - id: wall
    name: physics-wall
    transform2:
      translation: { x: 5.0, y: 6.0 }
    components:
      - type: StaticCollider2D
        size: { x: 8.0, y: 8.0 }
        offset: { x: 1.0, y: 2.0 }
        layer: world
  - id: coin
    name: physics-coin
    components:
      - type: Trigger2D
        size: { x: 16.0, y: 16.0 }
        layer: trigger
        mask: [player]
        event: coin.collected
"#####,
        Some(schemas.as_ref()),
    )
    .expect("scene should parse through legacy aliases");

    let plan = build_scene_hydration_plan_with_registries(
        "test-mod",
        &document,
        Some(hydrators.as_ref()),
        Some(schemas.as_ref()),
        None,
    )
    .expect("hydration plan should build");

    let body = plan
        .commands
        .iter()
        .find_map(plugin_payload::<KinematicBody2dSceneCommand>)
        .expect("kinematic body command");
    assert_eq!(body.entity_name, "physics-player");
    assert_eq!(body.velocity, Vec2::new(1.0, 2.0));
    assert_eq!(body.gravity_scale, 1.0);
    assert_eq!(body.terminal_velocity, 720.0);

    let aabb = plan
        .commands
        .iter()
        .find_map(plugin_payload::<AabbCollider2dSceneCommand>)
        .expect("aabb command");
    assert_eq!(aabb.size, Vec2::new(20.0, 30.0));
    assert_eq!(aabb.offset, Vec2::new(0.0, 1.0));
    assert_eq!(aabb.layer, "player");
    assert_eq!(aabb.mask, vec!["world".to_owned(), "trigger".to_owned()]);

    let circle = plan
        .commands
        .iter()
        .find_map(plugin_payload::<CircleCollider2dSceneCommand>)
        .expect("circle command");
    assert_eq!(circle.radius, 0.0);
    assert_eq!(circle.offset, Vec2::new(0.0, 2.0));

    let wall = plan
        .commands
        .iter()
        .find_map(plugin_payload::<StaticCollider2dSceneCommand>)
        .expect("static collider command");
    assert_eq!(wall.entity_name, "physics-wall");
    assert_eq!(wall.offset, Vec2::new(6.0, 8.0));
    assert_eq!(wall.layer, "world");

    let trigger = plan
        .commands
        .iter()
        .find_map(plugin_payload::<Trigger2dSceneCommand>)
        .expect("trigger command");
    assert_eq!(trigger.entity_name, "physics-coin");
    assert_eq!(trigger.event.as_deref(), Some("coin.collected"));
    assert_eq!(trigger.mask, vec!["player".to_owned()]);
}

#[test]
fn document_defaults_match_the_former_builtin_documents() {
    let body: KinematicBody2dDocument = serde_yaml::from_str("{}").expect("body document");
    assert_eq!(body.gravity_scale, 1.0);
    assert_eq!(body.terminal_velocity, 0.0);

    let aabb: AabbCollider2dDocument =
        serde_yaml::from_str("size: { x: 1.0, y: 1.0 }\nlayer: a").expect("aabb document");
    assert!(aabb.mask.is_empty());
    assert_eq!(aabb.offset.x, 0.0);
}
