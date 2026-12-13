use amigo_math::{Transform2, Vec2};
use amigo_runtime::ServiceRegistry;
use amigo_scene::SceneEntityId;
use amigo_scripting_rhai_api::RhaiDomainBindingsRegistry;
use amigo_vector_2d_plugin::scripting::rhai_api::Vector2dRhaiBindings;
use amigo_vector_2d_plugin::{
    VectorSceneService, VectorShape2d, VectorShape2dDrawCommand, VectorShapeKind2d, VectorStyle2d,
    VectorViewportFit2d,
};

fn eval_with_world(services: &ServiceRegistry, script: &str) {
    let registry = services
        .required::<RhaiDomainBindingsRegistry>()
        .expect("vector plugin registers its rhai bindings");
    let mut engine = rhai::Engine::new();
    let mut scope = rhai::Scope::new();
    for bindings in registry.all() {
        bindings.register_api(&mut engine);
    }
    scope.push(
        "vector",
        registry.world_values(services).remove("vector").unwrap(),
    );
    engine
        .run_with_scope(&mut scope, script)
        .expect("script runs");
}

#[test]
fn vector_namespace_sets_polygon_points() {
    let vector_scene = VectorSceneService::default();
    vector_scene.queue(VectorShape2dDrawCommand {
        entity_id: SceneEntityId::new(9),
        entity_name: "test-polygon".to_owned(),
        render_layer: String::new(),
        shape: VectorShape2d {
            kind: VectorShapeKind2d::Polygon {
                points: vec![
                    Vec2::new(-10.0, -10.0),
                    Vec2::new(0.0, 10.0),
                    Vec2::new(10.0, -10.0),
                ],
            },
            style: VectorStyle2d::default(),
        },
        z_index: 0.0,
        transform: Transform2::default(),
        viewport_fit: VectorViewportFit2d::Fixed,
        viewport_canvas_size: None,
        material: None,
        render_contributions: amigo_render_api::RenderContributionSet::default(),
    });

    let mut services = ServiceRegistry::default();
    services.register(vector_scene).unwrap();
    amigo_scripting_rhai_api::register_rhai_domain_bindings(&mut services, Vector2dRhaiBindings)
        .unwrap();

    eval_with_world(
        &services,
        r#"
            if !vector.set_polygon("test-polygon", [[-12.0, -4.0], [0.0, 14.0], [12.0, -6.0], [2.0, -15.0]]) {
                throw("set_polygon should succeed");
            }
        "#,
    );

    let commands = services
        .required::<VectorSceneService>()
        .unwrap()
        .commands();
    assert_eq!(commands.len(), 1);
    match &commands[0].shape.kind {
        VectorShapeKind2d::Polygon { points } => {
            assert_eq!(points.len(), 4);
            assert_eq!(points[0], Vec2::new(-12.0, -4.0));
        }
        other => panic!("expected polygon shape, got {other:?}"),
    }
}
