use std::path::PathBuf;

use amigo_3d_physics::{
    BoxCollider3dDocument, BoxCollider3dSceneCommand, BoxCollider3dSceneComponentSpec,
    PhysicsSpawner3dSceneCommand, PhysicsSpawner3dSceneComponentSpec, PhysicsWorld3dDocument,
    PhysicsWorld3dSceneCommand, PhysicsWorld3dSceneComponentSpec, RigidBody3dSceneCommand,
    RigidBody3dSceneComponentSpec, StaticBoxCollider3dSceneCommand,
    StaticBoxCollider3dSceneComponentSpec,
};
use amigo_math::Vec3;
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
    register_scene_component_plugin_spec::<PhysicsWorld3dSceneComponentSpec>(&mut registry)
        .unwrap();
    register_scene_component_plugin_spec::<RigidBody3dSceneComponentSpec>(&mut registry).unwrap();
    register_scene_component_plugin_spec::<BoxCollider3dSceneComponentSpec>(&mut registry).unwrap();
    register_scene_component_plugin_spec::<StaticBoxCollider3dSceneComponentSpec>(&mut registry)
        .unwrap();
    register_scene_component_plugin_spec::<PhysicsSpawner3dSceneComponentSpec>(&mut registry)
        .unwrap();
    registry
}

fn plugin_payload<T: 'static + Clone>(command: &SceneCommand) -> Option<T> {
    command
        .plugin_command()
        .and_then(|command| command.payload_as::<T>())
        .cloned()
}

fn hydrate(yaml: &str) -> Vec<SceneCommand> {
    let registry = registry();
    let schemas = registry.required::<ComponentSchemaRegistry>().unwrap();
    let hydrators = registry.required::<ComponentHydratorRegistry>().unwrap();
    let document =
        load_scene_document_from_str_with_component_schemas(yaml, Some(schemas.as_ref()))
            .expect("scene should parse through legacy aliases");
    build_scene_hydration_plan_with_registries(
        "test-mod",
        &document,
        Some(hydrators.as_ref()),
        Some(schemas.as_ref()),
        None,
    )
    .expect("hydration plan should build")
    .commands
}

#[test]
fn hydrates_physics_components_written_with_legacy_type_names() {
    let commands = hydrate(
        r#####"
version: 1
scene:
  id: physics
entities:
  - id: world
    name: physics-world
    components:
      - type: PhysicsWorld3D
        substeps: 2
  - id: cube
    name: physics-cube
    components:
      - type: RigidBody3D
        velocity: { x: 1.0, y: 2.0, z: 3.0 }
        restitution: 0.5
        ccd: true
      - type: BoxCollider3D
        size: { x: 1.0, y: 2.0, z: 3.0 }
        offset: { x: 0.0, y: 1.0, z: 0.0 }
  - id: ground
    name: physics-ground
    transform3:
      translation: { x: 1.0, y: -0.5, z: 2.0 }
    components:
      - type: StaticBoxCollider3D
        size: { x: 12.0, y: 1.0, z: 12.0 }
        offset: { x: 0.5, y: 0.0, z: 0.0 }
        restitution: 0.1
  - id: spawner
    name: physics-spawner
    components:
      - type: PhysicsSpawner3D
        entity_prefix: physics-cube
        mesh: test/meshes/cube
        material: test/materials/cube
        max_alive: 8
"#####,
    );

    let world = commands
        .iter()
        .find_map(plugin_payload::<PhysicsWorld3dSceneCommand>)
        .expect("world command");
    assert_eq!(world.gravity, Vec3::new(0.0, -9.81, 0.0));
    assert_eq!(world.substeps, 2);
    assert_eq!(world.solver_iterations, 4);
    assert_eq!(world.ccd_substeps, 1);

    let body = commands
        .iter()
        .find_map(plugin_payload::<RigidBody3dSceneCommand>)
        .expect("rigid body command");
    assert_eq!(body.entity_name, "physics-cube");
    assert_eq!(body.velocity, Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(body.restitution, 0.5);
    assert_eq!(body.mass, 1.0);
    assert_eq!(body.friction, 0.8);
    assert!(body.ccd);

    let collider = commands
        .iter()
        .find_map(plugin_payload::<BoxCollider3dSceneCommand>)
        .expect("box collider command");
    assert_eq!(collider.size, Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(collider.offset, Vec3::new(0.0, 1.0, 0.0));

    let ground = commands
        .iter()
        .find_map(plugin_payload::<StaticBoxCollider3dSceneCommand>)
        .expect("static box collider command");
    assert_eq!(ground.entity_name, "physics-ground");
    assert_eq!(ground.offset, Vec3::new(1.5, -0.5, 2.0));
    assert_eq!(ground.friction, 0.8);
    assert_eq!(ground.restitution, 0.1);

    let spawner = commands
        .iter()
        .find_map(plugin_payload::<PhysicsSpawner3dSceneCommand>)
        .expect("spawner command");
    assert_eq!(spawner.entity_prefix, "physics-cube");
    assert_eq!(spawner.material_label, "cube-material");
    assert_eq!(spawner.collider_size, Vec3::ONE);
    assert_eq!(spawner.counter_prefix, "CUBES: ");
    assert_eq!(spawner.max_alive, 8);
}

#[test]
fn hydrates_the_playground_3d_physics_scene() {
    let workspace_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|path| path.parent())
        .and_then(|path| path.parent())
        .expect("workspace root should exist")
        .to_path_buf();
    let yaml = std::fs::read_to_string(
        workspace_root.join("mods/playground-3d/scenes/physics-cubes/scene.yml"),
    )
    .expect("physics scene should be readable");

    let commands = hydrate(&yaml);

    assert!(commands.iter().any(|command| {
        plugin_payload::<PhysicsWorld3dSceneCommand>(command)
            .is_some_and(|command| command.entity_name == "playground-3d-physics-world")
    }));
    assert!(commands.iter().any(|command| {
        plugin_payload::<StaticBoxCollider3dSceneCommand>(command)
            .is_some_and(|command| command.entity_name == "playground-3d-ground")
    }));
    assert!(commands.iter().any(|command| {
        plugin_payload::<PhysicsSpawner3dSceneCommand>(command).is_some_and(|command| {
            command.entity_name == "playground-3d-cube-spawner"
                && command.entity_prefix == "playground-3d-cube"
        })
    }));
}

#[test]
fn document_defaults_match_the_former_builtin_documents() {
    let world: PhysicsWorld3dDocument = serde_yaml::from_str("{}").expect("world document");
    assert_eq!(world.substeps, 1);
    assert_eq!(world.solver_iterations, 4);
    assert_eq!(world.ccd_substeps, 1);

    let collider: BoxCollider3dDocument =
        serde_yaml::from_str("size: { x: 1.0, y: 1.0, z: 1.0 }").expect("collider document");
    assert_eq!(collider.offset.x, 0.0);
}
