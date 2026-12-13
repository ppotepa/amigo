use amigo_3d_material::{Material3dSceneCommand, Material3dSceneComponentSpec};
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
    register_scene_component_plugin_spec::<Material3dSceneComponentSpec>(&mut registry).unwrap();
    registry
}

fn hydrate(yaml: &str) -> Vec<SceneCommand> {
    let registry = registry();
    let schemas = registry.required::<ComponentSchemaRegistry>().unwrap();
    let hydrators = registry.required::<ComponentHydratorRegistry>().unwrap();
    let document =
        load_scene_document_from_str_with_component_schemas(yaml, Some(schemas.as_ref()))
            .expect("scene should parse through the short alias");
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
fn hydrates_component_written_with_the_short_alias() {
    let commands = hydrate(
        r#####"
version: 1
scene:
  id: probe
entities:
  - id: probe
    name: probe-entity
    transform3:
      translation: { x: 1.0, y: 2.0, z: 3.0 }
    components:
      - type: Material3D
        label: debug-surface
        albedo: '#FF000080'
        render_order: 2
"#####,
    );

    let command = commands
        .iter()
        .find_map(|command| {
            command
                .plugin_command()?
                .payload_as::<Material3dSceneCommand>()
        })
        .expect("plugin command");
    assert_eq!(command.entity_name, "probe-entity");
    assert_eq!(command.label, "debug-surface");
    assert_eq!(command.render_order, 2);
    assert!((command.albedo.r - 1.0).abs() < 1e-6);
    assert!((command.albedo.a - 128.0 / 255.0).abs() < 1e-6);
}
