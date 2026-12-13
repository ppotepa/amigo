use std::collections::BTreeMap;

use amigo_camera_core_plugin::scene::{
    CameraFollow2dDocument, CameraFollow2dPluginGraphProvider, CameraFollow2dSceneCommand,
    CameraFollow2dSceneComponentSpec, Parallax2dDocument, Parallax2dPluginGraphProvider,
    Parallax2dSceneCommand, Parallax2dSceneComponentSpec,
};
use amigo_math::Vec2;
use amigo_runtime::ServiceRegistry;
use amigo_scene::{
    build_scene_hydration_plan_with_registries,
    load_scene_document_from_str_with_component_schemas, register_scene_component_plugin_spec,
    ComponentGraphProviderRegistry, ComponentHydratorRegistry, ComponentMetadataProviderRegistry,
    ComponentSchemaRegistry, PluginComponentGraphContext, PluginComponentGraphProvider,
    SceneCommand, SceneGraphNodeId, SceneReferenceKind, SemanticSceneGraph,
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
    register_scene_component_plugin_spec::<CameraFollow2dSceneComponentSpec>(&mut registry)
        .unwrap();
    register_scene_component_plugin_spec::<Parallax2dSceneComponentSpec>(&mut registry).unwrap();
    registry
}

fn plugin_payload<T: 'static + Clone>(command: &SceneCommand) -> Option<T> {
    command
        .plugin_command()
        .and_then(|command| command.payload_as::<T>())
        .cloned()
}

#[test]
fn hydrates_follow_and_parallax_written_with_legacy_type_names() {
    let registry = registry();
    let schemas = registry.required::<ComponentSchemaRegistry>().unwrap();
    let hydrators = registry.required::<ComponentHydratorRegistry>().unwrap();
    let document = load_scene_document_from_str_with_component_schemas(
        r#####"
version: 1
scene:
  id: follow
entities:
  - id: cam
    name: follow-camera
    components:
      - type: CameraFollow2D
        target: follow-ship
        offset: { x: 1.0, y: 2.0 }
        lerp: 0.25
        lookahead_velocity_scale: 0.5
        lookahead_max_distance: 8.0
        sway_amount: 3.0
        sway_frequency: 0.75
  - id: backdrop
    name: follow-backdrop
    transform2:
      translation: { x: 5.0, y: 6.0 }
    components:
      - type: Parallax2D
        camera: follow-camera
        factor: { x: 0.5, y: 0.25 }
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

    let follow = plan
        .commands
        .iter()
        .find_map(plugin_payload::<CameraFollow2dSceneCommand>)
        .expect("follow command");
    assert_eq!(follow.entity_name, "follow-camera");
    assert_eq!(follow.target, "follow-ship");
    assert_eq!(follow.offset, Vec2::new(1.0, 2.0));
    assert_eq!(follow.lerp, 0.25);
    assert_eq!(follow.lookahead_velocity_scale, 0.5);
    assert_eq!(follow.lookahead_max_distance, 8.0);
    assert_eq!(follow.sway_amount, 3.0);
    assert_eq!(follow.sway_frequency, 0.75);

    let parallax = plan
        .commands
        .iter()
        .find_map(plugin_payload::<Parallax2dSceneCommand>)
        .expect("parallax command");
    assert_eq!(parallax.camera, "follow-camera");
    assert_eq!(parallax.factor, Vec2::new(0.5, 0.25));
    assert_eq!(parallax.anchor, Vec2::new(5.0, 6.0));
}

#[test]
fn follow_defaults_match_the_former_builtin_document() {
    let document: CameraFollow2dDocument =
        serde_yaml::from_str("target: ship").expect("follow document");
    assert_eq!(document.lerp, 1.0);
    assert_eq!(document.sway_amount, 0.0);
}

fn graph_with_scene_object(name: &str) -> (SemanticSceneGraph, BTreeMap<String, SceneGraphNodeId>) {
    let graph = SemanticSceneGraph::new("test");
    let node = SceneGraphNodeId::new(format!("object:{name}"));
    let mut objects = BTreeMap::new();
    objects.insert(name.to_owned(), node);
    (graph, objects)
}

#[test]
fn graph_providers_add_scene_object_references() {
    let draw_layers = BTreeMap::new();

    let (mut graph, objects) = graph_with_scene_object("ship");
    let follow: CameraFollow2dDocument = serde_yaml::from_str("target: ship").unwrap();
    CameraFollow2dPluginGraphProvider.add_references(&mut PluginComponentGraphContext {
        payload: &follow,
        component_node: SceneGraphNodeId::new("component:follow"),
        graph: &mut graph,
        draw_layers: &draw_layers,
        scene_objects: &objects,
    });
    assert!(graph.references.iter().any(|edge| {
        edge.kind == SceneReferenceKind::FollowsSceneObject
            && edge.raw_target == "ship"
            && edge.resolved.is_some()
    }));
    assert!(!graph.has_errors());

    let (mut graph, objects) = graph_with_scene_object("cam");
    let parallax: Parallax2dDocument =
        serde_yaml::from_str("camera: missing\nfactor: { x: 1.0, y: 1.0 }").unwrap();
    Parallax2dPluginGraphProvider.add_references(&mut PluginComponentGraphContext {
        payload: &parallax,
        component_node: SceneGraphNodeId::new("component:parallax"),
        graph: &mut graph,
        draw_layers: &draw_layers,
        scene_objects: &objects,
    });
    assert!(graph.references.iter().any(|edge| {
        edge.kind == SceneReferenceKind::UsesCameraObject && edge.resolved.is_none()
    }));
    assert!(graph.has_errors());
}
