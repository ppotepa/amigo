use amigo_scene::{
    SceneCommand, SceneDocumentHydrationContext, SceneDocumentHydrator, SceneDocumentResult,
    entity_selector_from_document,
};

use super::collision_event_command::{
    CollisionEventRule2dSceneCommand, collision_event_rule_2d_plugin_scene_command,
};

pub const COLLISION_EVENT_RULE_2D_DOCUMENT_HYDRATOR_ID: &str = "physics-2d-collision-events";
pub const COLLISION_EVENT_RULE_2D_DOCUMENT_HYDRATOR_ORDER: i32 = 30;

/// Hydrates `document.collision_events` into collision event rules.
pub struct CollisionEventRule2dDocumentHydrator;

impl SceneDocumentHydrator for CollisionEventRule2dDocumentHydrator {
    fn id(&self) -> &'static str {
        COLLISION_EVENT_RULE_2D_DOCUMENT_HYDRATOR_ID
    }

    fn order(&self) -> i32 {
        COLLISION_EVENT_RULE_2D_DOCUMENT_HYDRATOR_ORDER
    }

    fn hydrate_document(
        &self,
        ctx: &mut SceneDocumentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        for rule in &ctx.document.collision_events {
            ctx.commands.push(SceneCommand::Plugin {
                command: collision_event_rule_2d_plugin_scene_command(
                    CollisionEventRule2dSceneCommand::new(
                        ctx.source_mod.to_owned(),
                        rule.id.clone(),
                        entity_selector_from_document(&rule.source),
                        entity_selector_from_document(&rule.target),
                        rule.event.clone(),
                        rule.once_per_overlap,
                    ),
                ),
            });
        }
        Ok(())
    }
}
