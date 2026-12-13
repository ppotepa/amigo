use amigo_runtime::ServiceRegistry;
use amigo_scene::{
    ComponentGraphProviderRegistry, ComponentHydratorRegistry, ComponentMetadataProviderRegistry,
    ComponentSchemaRegistry, SceneCommand, build_scene_hydration_plan_with_registries,
    load_scene_document_from_str_with_component_schemas, register_scene_component_plugin_spec,
};
use amigo_scripting_rhai::{ScriptComponentSceneCommand, ScriptComponentSceneComponentSpec};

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
    register_scene_component_plugin_spec::<ScriptComponentSceneComponentSpec>(&mut registry)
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
fn hydrates_script_component_command() {
    let commands = hydrate(
        r#####"
version: 1
scene:
  id: script-component-scene
entities:
  - id: actor
    name: script-actor
    components:
      - type: ScriptComponent
        script: scripts/components/bob_motion.rhai
        params:
          amplitude: 12.0
          speed: 2
          enabled: true
          label: bob
"#####,
    );

    assert!(commands.iter().any(|command| {
        plugin_payload::<ScriptComponentSceneCommand>(command).is_some_and(|command| {
            command.entity_name == "script-actor"
                && command.script == std::path::PathBuf::from("scripts/components/bob_motion.rhai")
                && command.params.len() == 4
        })
    }));
}
