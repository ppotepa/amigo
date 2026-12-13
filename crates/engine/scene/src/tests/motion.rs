use crate::SceneEvent;

#[test]
fn motion_controller_events_use_canonical_lookup() {
    let motion_event = SceneEvent::motion_controller_queued(7, "player");

    assert_eq!(motion_event.motion_controller_entity_name(), Some("player"));
}
