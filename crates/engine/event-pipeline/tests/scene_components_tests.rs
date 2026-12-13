use amigo_event_pipeline::{
    EventPipelineSceneCommand, EventPipelineSceneComponentSpec, EventPipelineStepSceneCommand,
};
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
    register_scene_component_plugin_spec::<EventPipelineSceneComponentSpec>(&mut registry).unwrap();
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
fn hydrates_event_pipeline_command() {
    let commands = hydrate(
        r#####"
version: 1
scene:
  id: event-pipeline-scene
entities:
  - id: pipeline
    name: collision-pipeline
    components:
      - type: EventPipeline
        id: asteroid-hit
        topic: collision.asteroid_hit
        steps:
          - kind: play_audio
            clip: explosion
          - kind: increment_state
            key: score
            by: 100.0
          - kind: show_ui
            path: hud.root.toast
          - kind: transition_scene
            scene: game-over
          - kind: emit_event
            topic: asteroid.custom
            payload: [hit]
          - kind: script
            function: on_asteroid_hit_pipeline
"#####,
    );

    assert!(commands.iter().any(|command| {
        plugin_payload::<EventPipelineSceneCommand>(command).is_some_and(|command| {
            command.id == "asteroid-hit"
                && command.topic == "collision.asteroid_hit"
                && command.steps.len() == 6
                && command.steps.iter().any(|step| {
                    matches!(
                        step,
                        EventPipelineStepSceneCommand::Script { function }
                            if function == "on_asteroid_hit_pipeline"
                    )
                })
        })
    }));
}
