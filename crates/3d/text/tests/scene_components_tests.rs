use amigo_3d_text::{Text3dSceneCommand, Text3dSceneComponentSpec};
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
    register_scene_component_plugin_spec::<Text3dSceneComponentSpec>(&mut registry).unwrap();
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
      - type: Text3D
        content: HELLO
        font: test/fonts/ui
        size: 0.5
"#####,
    );

    let command = commands
        .iter()
        .find_map(|command| command.plugin_command()?.payload_as::<Text3dSceneCommand>())
        .expect("plugin command");
    assert_eq!(command.entity_name, "probe-entity");
    assert_eq!(command.content, "HELLO");
    assert_eq!(command.font.as_str(), "test/fonts/ui");
    assert_eq!(command.size, 0.5);
    assert_eq!(command.transform.translation.z, 3.0);
}
