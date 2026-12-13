use super::super::super::build_scene_hydration_plan;
use crate::{BehaviorKindSceneCommand, load_scene_document_from_str};

#[test]
fn hydrates_input_action_map_command() {
    let document = load_scene_document_from_str(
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
    )
    .expect("input action scene should parse");

    let plan = build_scene_hydration_plan("test-mod", &document)
        .expect("input action scene hydration should build");

    assert!(plan.commands.iter().any(|command| {
        super::plugin_payload::<crate::InputActionMapSceneCommand>(command).is_some_and(|command| {
            command.entity_name == "gameplay-controls"
                && command.id == "gameplay"
                && command.active
                && command.actions.len() == 2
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
        super::plugin_payload::<crate::BehaviorSceneCommand>(command).is_some_and(|command| {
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
