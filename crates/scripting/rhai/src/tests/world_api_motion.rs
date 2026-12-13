use super::*;

#[test]
fn update_function_can_rotate_scene_entities() {
    let scene = Arc::new(SceneService::default());
    scene.spawn("playground-2d-square");
    scene.spawn("playground-3d-cube");
    let input = Arc::new(InputState::default());
    input.set_key(KeyCode::Left, true);
    let runtime = RhaiScriptRuntime::new(
        Some(scene.clone()),
        None,
        Some(input),
        None,
        None,
        None,
        None,
        None,
        None,
    );

    runtime
        .execute(
            "rotate-test",
            r#"
                    fn update(dt) {
                        let square = world.entities.named("playground-2d-square");
                        let cube = world.entities.named("playground-3d-cube");

                        if world.input.down("ArrowLeft") {
                            let square_rotated = square.rotate_2d(dt);
                            let cube_rotated = cube.rotate_3d(dt, dt * 2.0, 0.0);
                        }
                    }
                "#,
        )
        .expect("script execution should succeed");
    runtime
        .call_update("rotate-test", 1.0)
        .expect("update function should succeed");

    assert_eq!(
        scene
            .transform_of("playground-2d-square")
            .expect("2d entity should exist")
            .rotation_euler
            .z,
        1.0
    );
    let cube = scene
        .transform_of("playground-3d-cube")
        .expect("3d entity should exist");
    assert_eq!(cube.rotation_euler.x, 1.0);
    assert_eq!(cube.rotation_euler.y, 2.0);
}

#[test]
fn update_function_can_use_world_input_and_entity_refs() {
    let scene = Arc::new(SceneService::default());
    scene.spawn("playground-2d-square");
    let input = Arc::new(InputState::default());
    input.set_key(KeyCode::Right, true);
    let runtime = RhaiScriptRuntime::new(
        Some(scene.clone()),
        None,
        Some(input),
        None,
        None,
        None,
        None,
        None,
        None,
    );

    runtime
        .execute(
            "world-update-test",
            r#"
                    fn update(dt) {
                        let square = world.entities.named("playground-2d-square");

                        if world.input.down("ArrowRight") {
                            let applied = square.rotate_2d(dt);
                        }
                    }
                "#,
        )
        .expect("script execution should succeed");
    runtime
        .call_update("world-update-test", 0.5)
        .expect("update function should succeed");

    assert_eq!(
        scene
            .transform_of("playground-2d-square")
            .expect("2d entity should exist")
            .rotation_euler
            .z,
        0.5
    );
}

#[test]
fn npr_city_choreography_compiles_against_the_public_world_api() {
    let scene = Arc::new(SceneService::default());
    for entity in [
        "city-camera",
        "hero-officer",
        "support-officer",
        "civilian-01",
        "police-car",
        "taxi-01",
        "sedan-wipe",
    ] {
        scene.spawn(entity);
    }
    let runtime =
        RhaiScriptRuntime::new(Some(scene), None, None, None, None, None, None, None, None);

    runtime
        .execute(
            "npr-city-choreography",
            include_str!("../../../../../mods/npr-city/scenes/city/scene.rhai"),
        )
        .expect("npr-city choreography must compile with the public world API");
    runtime
        .call_on_enter("npr-city-choreography")
        .expect("npr-city choreography must enter");
    runtime
        .call_update("npr-city-choreography", 1.0 / 60.0)
        .expect("npr-city choreography must evaluate");
}
