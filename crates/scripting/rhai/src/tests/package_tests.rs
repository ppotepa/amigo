use super::*;

#[test]
fn script_can_use_input_actions() {
    let input = Arc::new(InputState::default());
    input.set_key(KeyCode::W, true);
    input.set_key(KeyCode::Space, true);

    let actions = Arc::new(InputActionService::default());
    actions.register_map(
        InputActionMap {
            id: "gameplay".to_owned(),
            actions: BTreeMap::from([
                (
                    InputActionId::new("actor.thrust"),
                    InputActionBinding::Axis {
                        positive: vec![KeyCode::W],
                        negative: vec![KeyCode::S],
                    },
                ),
                (
                    InputActionId::new("actor.fire"),
                    InputActionBinding::Button {
                        pressed: vec![KeyCode::Space],
                    },
                ),
            ]),
        },
        true,
    );

    let runtime = RhaiScriptRuntime::new_with_services_and_ui_theme_and_particle_presets(
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        Some(input),
        None,
        None,
        None,
        None,
        None,
        None,
        Some(actions),
        None,
    );

    runtime
        .execute(
            "actions-test",
            r#"
                    if world.actions.active_map() != "gameplay" {
                        throw("wrong active action map");
                    }
                    if world.actions.axis("actor.thrust") != 1.0 {
                        throw("wrong action axis");
                    }
                    if !world.actions.down("actor.fire") {
                        throw("fire should be down");
                    }
                    if !world.actions.pressed("actor.fire") {
                        throw("fire should be pressed");
                    }
                    if world.actions.axis("missing") != 0.0 {
                        throw("missing axis should be neutral");
                    }
                "#,
        )
        .expect("script should read input actions");
}
