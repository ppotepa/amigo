use amigo_input_actions::{InputActionMapSceneCommand, InputActionMapSceneComponentSpec};
use amigo_runtime::ServiceRegistry;
use amigo_scene::{
    ComponentGraphProviderRegistry, ComponentHydratorRegistry, ComponentMetadataProviderRegistry,
    ComponentSchemaRegistry, SceneCommand, build_scene_hydration_plan_with_registries,
    load_scene_document_from_str_with_component_schemas, register_scene_component_plugin_spec,
};

fn hydrate(yaml: &str) -> Vec<SceneCommand> {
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
    register_scene_component_plugin_spec::<InputActionMapSceneComponentSpec>(&mut registry)
        .unwrap();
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

fn plugin_payload<T: 'static>(command: &SceneCommand) -> Option<&T> {
    match command {
        SceneCommand::Plugin { command } => command.payload_as::<T>(),
        _ => None,
    }
}
#[test]
fn hydrates_input_action_map_command() {
    let commands = hydrate(
        r#####"
version: 1
scene:
  id: input-actions-scene
entities:
  - id: controls
    name: gameplay-controls
    components:
      - type: InputActionMap
        id: gameplay
        active: true
        actions:
          actor.accelerate:
            kind: axis
            positive: [ArrowUp, KeyW]
            negative: [ArrowDown, KeyS]
          actor.primary:
            kind: button
            pressed: [Space]
"#####,
    );

    assert!(commands.iter().any(|command| {
        plugin_payload::<InputActionMapSceneCommand>(command).is_some_and(|command| {
            command.entity_name == "gameplay-controls"
                && command.id == "gameplay"
                && command.active
                && command.actions.len() == 2
        })
    }));
}
