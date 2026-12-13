use amigo_behavior::diagnostics::BEHAVIOR_DIAGNOSTICS_CHANNEL;
use amigo_behavior::{
    BehaviorCommand, BehaviorKind, BehaviorPlugin, BehaviorSceneService,
    ToggleStateControllerBehavior,
};
use amigo_runtime::RuntimePlugin;

#[test]
fn behavior_plugin_registration_identity_matches_manifest_diagnostics_channel() {
    assert_eq!(BehaviorPlugin.name(), "amigo-behavior");

    let manifest = include_str!("../plugin.toml");
    assert!(manifest.contains("id = \"amigo.gameplay.behavior\""));
    assert!(manifest.contains(&format!("channels = [\"{BEHAVIOR_DIAGNOSTICS_CHANNEL}\"]")));
}

#[test]
fn behavior_contribution_is_registered_and_reset_by_service() {
    let service = BehaviorSceneService::default();
    service.queue(BehaviorCommand {
        source_mod: "waterfall".to_owned(),
        entity_name: "toggle".to_owned(),
        condition: None,
        behavior: BehaviorKind::ToggleStateController(ToggleStateControllerBehavior {
            action: "ui.toggle".to_owned(),
            key: "flag".to_owned(),
            default: false,
            audio: None,
        }),
    });
    assert_eq!(service.behaviors().len(), 1);

    service.clear();
    assert!(service.behaviors().is_empty());
}
