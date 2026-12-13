use amigo_scene::{EntitySelector, PluginSceneCommand, PluginSceneCommandPayload};

pub const COLLISION_EVENT_RULE_2D_PLUGIN_SCENE_COMMAND_TYPE: &str =
    "amigo.physics.2d.scene-command.CollisionEventRule2d";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollisionEventRule2dSceneCommand {
    pub source_mod: String,
    pub id: String,
    pub source: EntitySelector,
    pub target: EntitySelector,
    pub event: String,
    pub once_per_overlap: bool,
}

impl CollisionEventRule2dSceneCommand {
    pub fn new(
        source_mod: impl Into<String>,
        id: impl Into<String>,
        source: EntitySelector,
        target: EntitySelector,
        event: impl Into<String>,
        once_per_overlap: bool,
    ) -> Self {
        Self {
            source_mod: source_mod.into(),
            id: id.into(),
            source,
            target,
            event: event.into(),
            once_per_overlap,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CollisionEventRule2dPluginSceneCommandPayload(pub CollisionEventRule2dSceneCommand);

impl PluginSceneCommandPayload for CollisionEventRule2dPluginSceneCommandPayload {
    fn command_type(&self) -> &'static str {
        COLLISION_EVENT_RULE_2D_PLUGIN_SCENE_COMMAND_TYPE
    }

    fn command_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }

    fn eq_payload(&self, other: &dyn PluginSceneCommandPayload) -> bool {
        other
            .command_as_any()
            .downcast_ref::<CollisionEventRule2dSceneCommand>()
            .is_some_and(|command| command == &self.0)
    }
}

pub fn collision_event_rule_2d_plugin_scene_command(
    command: CollisionEventRule2dSceneCommand,
) -> PluginSceneCommand {
    PluginSceneCommand::new(std::sync::Arc::new(
        CollisionEventRule2dPluginSceneCommandPayload(command),
    ))
}
