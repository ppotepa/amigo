use amigo_behavior::{BehaviorKindSceneCommand, BehaviorSceneComponentSpec};
use amigo_math::Curve1d;
use amigo_runtime::ServiceRegistry;
use amigo_scene::{
    ComponentGraphProviderRegistry, ComponentHydratorRegistry, ComponentMetadataProviderRegistry,
    ComponentSchemaRegistry, SceneCommand, SceneDocument, SceneDocumentResult,
    build_scene_hydration_plan_with_registries,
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
    register_scene_component_plugin_spec::<BehaviorSceneComponentSpec>(&mut registry).unwrap();
    registry
}

fn load_scene_document_from_str(yaml: &str) -> SceneDocumentResult<SceneDocument> {
    let registry = registry();
    let schemas = registry.required::<ComponentSchemaRegistry>().unwrap();
    load_scene_document_from_str_with_component_schemas(yaml, Some(schemas.as_ref()))
}

struct Plan {
    commands: Vec<SceneCommand>,
}

fn build_scene_hydration_plan(
    source_mod: &str,
    document: &SceneDocument,
) -> SceneDocumentResult<Plan> {
    let registry = registry();
    let schemas = registry.required::<ComponentSchemaRegistry>().unwrap();
    let hydrators = registry.required::<ComponentHydratorRegistry>().unwrap();
    build_scene_hydration_plan_with_registries(
        source_mod,
        document,
        Some(hydrators.as_ref()),
        Some(schemas.as_ref()),
        None,
    )
    .map(|plan| Plan {
        commands: plan.commands,
    })
}

fn plugin_payload<T: 'static>(command: &SceneCommand) -> Option<&T> {
    match command {
        SceneCommand::Plugin { command } => command.payload_as::<T>(),
        _ => None,
    }
}
#[test]
fn hydrates_menu_navigation_controller_behavior_command() {
    let document = load_scene_document_from_str(
        r#####"
version: 1
scene:
  id: behavior-scene
entities:
  - id: menu-controller
    name: menu-controller
    components:
      - type: Behavior
        kind: menu_navigation_controller
        index_state: menu_index
        item_count: 4
        item_count_state: menu_count
        up_action: menu.up
        down_action: menu.down
        confirm_action: menu.confirm
        move_audio: menu-move
        confirm_audio: menu-select
        selected_color_prefix: menu_color
        selected_color: "#FFFFFFFF"
        unselected_color: "#9A9A9AFF"
        confirm_events:
          - menu.start
          - menu.options
          - menu.highscores
          - menu.quit
"#####,
    )
    .expect("behavior scene should parse");

    let plan = build_scene_hydration_plan("test-mod", &document)
        .expect("behavior scene hydration should build");

    assert!(plan.commands.iter().any(|command| {
        plugin_payload::<amigo_behavior::BehaviorSceneCommand>(command).is_some_and(|command| {
            command.entity_name == "menu-controller"
                && matches!(
                    &command.behavior,
                    BehaviorKindSceneCommand::MenuNavigationController {
                        index_state,
                        item_count,
                        item_count_state,
                        up_action,
                        down_action,
                        confirm_action,
                        move_audio,
                        confirm_audio,
                        confirm_events,
                        selected_color_prefix,
                        selected_color,
                        unselected_color,
                        wrap,
                    } if index_state == "menu_index"
                        && *item_count == 4
                        && item_count_state.as_deref() == Some("menu_count")
                        && up_action == "menu.up"
                        && down_action == "menu.down"
                        && confirm_action.as_deref() == Some("menu.confirm")
                        && move_audio.as_deref() == Some("menu-move")
                        && confirm_audio.as_deref() == Some("menu-select")
                        && confirm_events.len() == 4
                        && selected_color_prefix.as_deref() == Some("menu_color")
                        && selected_color == "#FFFFFFFF"
                        && unselected_color == "#9A9A9AFF"
                        && *wrap
                )
        })
    }));
}

#[test]
fn hydrates_state_action_controller_behavior_commands() {
    let document = load_scene_document_from_str(
        r#####"
version: 1
scene:
  id: behavior-scene
entities:
  - id: state-controllers
    name: state-controllers
    components:
      - type: Behavior
        enabled_when:
          state: game_mode
          not_equals: playing
        kind: set_state_on_action_controller
        action: ui.open
        key: panel
        value: settings
        audio: click
      - type: Behavior
        kind: toggle_state_controller
        action: debug.toggle
        key: debug_visible
        default: false
"#####,
    )
    .expect("behavior scene should parse");

    let plan = build_scene_hydration_plan("test-mod", &document)
        .expect("behavior scene hydration should build");

    assert!(plan.commands.iter().any(|command| {
        plugin_payload::<amigo_behavior::BehaviorSceneCommand>(command).is_some_and(|command| {
            command.entity_name == "state-controllers"
                && command.condition.as_ref().is_some_and(|condition| {
                    condition.state_key == "game_mode"
                        && condition.not_equals.as_deref() == Some("playing")
                })
                && matches!(
                    &command.behavior,
                    BehaviorKindSceneCommand::SetStateOnActionController {
                        action,
                        key,
                        value,
                        audio,
                    } if action == "ui.open"
                        && key == "panel"
                        && value == "settings"
                        && audio.as_deref() == Some("click")
                )
        })
    }));
    assert!(plan.commands.iter().any(|command| {
        plugin_payload::<amigo_behavior::BehaviorSceneCommand>(command).is_some_and(|command| {
            command.entity_name == "state-controllers"
                && matches!(
                    &command.behavior,
                    BehaviorKindSceneCommand::ToggleStateController {
                        action,
                        key,
                        default,
                        audio,
                    } if action == "debug.toggle"
                        && key == "debug_visible"
                        && !*default
                        && audio.is_none()
                )
        })
    }));
}

#[test]
fn hydrates_behavior_condition_numeric_and_bool_checks() {
    let document = load_scene_document_from_str(
        r#####"
version: 1
scene:
  id: behavior-scene
entities:
  - id: conditional-controller
    name: conditional-controller
    components:
      - type: Behavior
        enabled_when:
          state: charge
          greater_or_equal: 0.5
          less_than: 1.0
        kind: set_state_on_action_controller
        action: ui.open
        key: panel
        value: settings
      - type: Behavior
        enabled_when:
          state: debug_visible
          is_true: true
        kind: toggle_state_controller
        action: debug.toggle
        key: debug_visible
"#####,
    )
    .expect("behavior scene should parse");

    let plan = build_scene_hydration_plan("test-mod", &document)
        .expect("behavior scene hydration should build");

    assert!(plan.commands.iter().any(|command| {
        plugin_payload::<amigo_behavior::BehaviorSceneCommand>(command).is_some_and(|command| {
            command.entity_name == "conditional-controller"
                && command.condition.as_ref().is_some_and(|condition| {
                    condition.state_key == "charge"
                        && condition.greater_or_equal == Some(0.5)
                        && condition.less_than == Some(1.0)
                })
        })
    }));

    assert!(plan.commands.iter().any(|command| {
        plugin_payload::<amigo_behavior::BehaviorSceneCommand>(command).is_some_and(|command| {
            command.entity_name == "conditional-controller"
                && command.condition.as_ref().is_some_and(|condition| {
                    condition.state_key == "debug_visible" && condition.is_true
                })
        })
    }));
}

#[test]
fn hydrates_particle_profile_controller_behavior_command() {
    let document = load_scene_document_from_str(
        r#####"
version: 1
scene:
  id: particle-profile-scene
entities:
  - id: profile
    name: intensity-profile
    components:
      - type: Behavior
        kind: particle_profile_controller
        emitter: main-emitter
        action: actor.accelerate
        max_hold_seconds: 5.0
        phases:
          - id: ignition
            start_seconds: 0.0
            end_seconds: 0.5
            velocity_mode: source_inertial
            clear_forces: true
            color_ramp:
              stops:
                - { t: 0.0, color: "#FFFFFFFF" }
                - { t: 1.0, color: "#0033FF00" }
            spawn_rate:
              from: 20.0
              to: 80.0
              curve: { kind: ease_out }
              intensity_scale: 10.0
              noise_scale: 5.0
            shape_line:
              from: 4.0
              to: 48.0
            alpha_curve:
              point0: { from: 1.0, to: 1.0 }
              point1: { from: 0.8, to: 0.8 }
              point2: { from: 0.4, to: 0.4 }
              point3: { from: 0.0, to: 0.0 }
"#####,
    )
    .expect("particle profile scene should parse");

    let plan = build_scene_hydration_plan("test-mod", &document)
        .expect("particle profile scene hydration should build");

    assert!(plan.commands.iter().any(|command| {
        plugin_payload::<amigo_behavior::BehaviorSceneCommand>(command).is_some_and(|command| {
            command.entity_name == "intensity-profile"
                && matches!(
                    &command.behavior,
                    BehaviorKindSceneCommand::ParticleProfileController {
                        emitter,
                        action,
                        max_hold_seconds,
                        phases,
                    } if emitter == "main-emitter"
                        && action == "actor.accelerate"
                        && (max_hold_seconds - 5.0).abs() < f32::EPSILON
                        && phases.len() == 1
                        && phases[0].velocity_mode
                            == Some(amigo_behavior::ParticleProfileVelocityModeSceneCommand::SourceInertial)
                        && phases[0].color_ramp.is_some()
                        && phases[0]
                            .spawn_rate
                            .as_ref()
                            .is_some_and(|scalar| scalar.curve == Curve1d::EaseOut
                                && (scalar.noise_scale - 5.0).abs() < f32::EPSILON)
                        && phases[0].alpha_curve.is_some()
                )
        })
    }));
}

#[test]
fn hydrates_projectile_fire_controller_behavior_command() {
    let document = load_scene_document_from_str(
        r#####"
version: 1
scene:
  id: behavior-scene
entities:
  - id: fire-controller
    name: ship-fire-controller
    components:
      - type: Behavior
        enabled_when:
          state: game_mode
          equals: playing
        kind: projectile_fire_controller
        emitter: ship-gun
        source: ship
        action: ship.fire
        cooldown: 0.16
        cooldown_id: ship.fire.cooldown
        audio: shot
"#####,
    )
    .expect("behavior scene should parse");

    let plan = build_scene_hydration_plan("test-mod", &document)
        .expect("behavior scene hydration should build");

    assert!(plan.commands.iter().any(|command| {
        plugin_payload::<amigo_behavior::BehaviorSceneCommand>(command).is_some_and(|command| {
            command.entity_name == "ship-fire-controller"
                && matches!(
                    &command.behavior,
                    BehaviorKindSceneCommand::ProjectileFireController {
                        emitter,
                        source,
                        action,
                        cooldown_seconds,
                        cooldown_id,
                        audio,
                    } if emitter == "ship-gun"
                        && source.as_deref() == Some("ship")
                        && action == "ship.fire"
                        && (cooldown_seconds - 0.16).abs() < f32::EPSILON
                        && cooldown_id.as_deref() == Some("ship.fire.cooldown")
                        && audio.as_deref() == Some("shot")
                )
        })
    }));
}

#[test]
fn hydrates_camera_follow_mode_controller_behavior_command() {
    let document = load_scene_document_from_str(
        r#####"
version: 1
scene:
  id: behavior-scene
entities:
  - id: camera-mode
    name: camera-mode
    components:
      - type: Behavior
        kind: camera_follow_mode_controller
        camera: camera
        action: camera.fast
        target: ship
        lerp: 0.12
        lookahead_velocity_scale: 0.35
        lookahead_max_distance: 180.0
        sway_amount: 18.0
        sway_frequency: 1.4
"#####,
    )
    .expect("behavior scene should parse");

    let plan = build_scene_hydration_plan("test-mod", &document)
        .expect("behavior scene hydration should build");

    assert!(plan.commands.iter().any(|command| {
            plugin_payload::<amigo_behavior::BehaviorSceneCommand>(command).is_some_and(|command| {
                command.entity_name == "camera-mode"
                    && matches!(
                        &command.behavior,
                        BehaviorKindSceneCommand::CameraFollowModeController {
                            camera,
                            action,
                            target,
                            lerp,
                            lookahead_velocity_scale,
                            lookahead_max_distance,
                            sway_amount,
                            sway_frequency,
                        } if camera == "camera"
                            && action == "camera.fast"
                            && target.as_deref() == Some("ship")
                            && lerp.is_some_and(|value| (value - 0.12).abs() < f32::EPSILON)
                            && lookahead_velocity_scale.is_some_and(|value| (value - 0.35).abs() < f32::EPSILON)
                            && lookahead_max_distance.is_some_and(|value| (value - 180.0).abs() < f32::EPSILON)
                            && sway_amount.is_some_and(|value| (value - 18.0).abs() < f32::EPSILON)
                            && sway_frequency.is_some_and(|value| (value - 1.4).abs() < f32::EPSILON)
                    )
            })
        }));
}

#[test]
fn hydrates_scene_back_controller_behavior_command() {
    let document = load_scene_document_from_str(
        r#####"
version: 1
scene:
  id: behavior-scene
entities:
  - id: back-controller
    name: back-controller
    components:
      - type: Behavior
        kind: scene_back_controller
        action: ui.back
        scene: menu
"#####,
    )
    .expect("behavior scene should parse");

    let plan = build_scene_hydration_plan("test-mod", &document)
        .expect("behavior scene hydration should build");

    assert!(plan.commands.iter().any(|command| {
        plugin_payload::<amigo_behavior::BehaviorSceneCommand>(command).is_some_and(|command| {
            command.entity_name == "back-controller"
                && matches!(
                    &command.behavior,
                    BehaviorKindSceneCommand::SceneTransitionController { action, scene }
                        if action == "ui.back" && scene == "menu"
                )
        })
    }));
}

#[test]
fn hydrates_scene_auto_transition_controller_behavior_command() {
    let document = load_scene_document_from_str(
        r#####"
version: 1
scene:
  id: behavior-scene
entities:
  - id: alias-controller
    name: alias-controller
    components:
      - type: Behavior
        kind: scene_auto_transition_controller
        scene: main-menu
"#####,
    )
    .expect("behavior scene should parse");

    let plan = build_scene_hydration_plan("test-mod", &document)
        .expect("behavior scene hydration should build");

    assert!(plan.commands.iter().any(|command| {
        plugin_payload::<amigo_behavior::BehaviorSceneCommand>(command).is_some_and(|command| {
            command.entity_name == "alias-controller"
                && matches!(
                    &command.behavior,
                    BehaviorKindSceneCommand::SceneAutoTransitionController { scene }
                        if scene == "main-menu"
                )
        })
    }));
}

#[test]
fn hydrates_generic_ui_theme_switcher_behavior_command() {
    let document = load_scene_document_from_str(
        r#####"
version: 1
scene:
  id: behavior-scene
entities:
  - id: theme-switcher
    name: theme-switcher
    components:
      - type: Behavior
        kind: ui_theme_switcher
        bindings:
          ui.theme.space_dark: space_dark
          ui.theme.clean_dev: clean_dev
        cycle: ui.theme.cycle
"#####,
    )
    .expect("behavior scene should parse");

    let plan = build_scene_hydration_plan("test-mod", &document)
        .expect("behavior scene hydration should build");

    assert!(plan.commands.iter().any(|command| {
            plugin_payload::<amigo_behavior::BehaviorSceneCommand>(command).is_some_and(|command| {
                command.entity_name == "theme-switcher"
                    && matches!(
                        &command.behavior,
                        BehaviorKindSceneCommand::UiThemeSwitcher {
                            bindings,
                            cycle_action
                        } if bindings.get("ui.theme.space_dark").map(String::as_str) == Some("space_dark")
                            && cycle_action.as_deref() == Some("ui.theme.cycle")
                    )
            })
        }));
}

#[test]
fn hydrates_freeflight_input_controller_behavior_command() {
    let document = load_scene_document_from_str(
        r#####"
version: 1
scene:
  id: behavior-scene
entities:
  - id: controller
    name: ship-controller
    components:
      - type: Behavior
        enabled_when:
          state: game_mode
          equals: playing
        kind: freeflight_input_controller
        target: ship
        input:
          thrust: ship.accelerate
          turn: ship.turn
"#####,
    )
    .expect("behavior scene should parse");

    let plan = build_scene_hydration_plan("test-mod", &document)
        .expect("behavior scene hydration should build");

    assert!(plan.commands.iter().any(|command| {
        plugin_payload::<amigo_behavior::BehaviorSceneCommand>(command).is_some_and(|command| {
            command.entity_name == "ship-controller"
                && command.condition.as_ref().is_some_and(|condition| {
                    condition.state_key == "game_mode"
                        && condition.equals.as_deref() == Some("playing")
                })
                && matches!(
                    &command.behavior,
                    BehaviorKindSceneCommand::FreeflightInputController {
                        target_entity,
                        thrust_action,
                        turn_action,
                        ..
                    } if target_entity == "ship"
                        && thrust_action == "ship.accelerate"
                        && turn_action == "ship.turn"
                )
        })
    }));
}
