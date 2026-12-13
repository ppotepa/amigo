use amigo_math::Vec2;
use amigo_scene::{
    PluginComponentHydrationContext, PluginComponentHydrator, SceneCommand, SceneDocumentResult,
};

use super::support::{PHYSICS_2D_PLUGIN_ID, wrong_payload};
use super::{
    AABB_COLLIDER_2D_COMPONENT_TYPE, AabbCollider2dDocument, AabbCollider2dSceneCommand,
    CIRCLE_COLLIDER_2D_COMPONENT_TYPE, CircleCollider2dDocument, CircleCollider2dSceneCommand,
    KINEMATIC_BODY_2D_COMPONENT_TYPE, KinematicBody2dDocument, KinematicBody2dSceneCommand,
    STATIC_COLLIDER_2D_COMPONENT_TYPE, StaticCollider2dDocument, StaticCollider2dSceneCommand,
    TRIGGER_2D_COMPONENT_TYPE, Trigger2dDocument, Trigger2dSceneCommand,
    aabb_collider_2d_plugin_scene_command, circle_collider_2d_plugin_scene_command,
    kinematic_body_2d_plugin_scene_command, static_collider_2d_plugin_scene_command,
    trigger_2d_plugin_scene_command,
};
use amigo_scene::hydration_support::vec2_from_document;
#[derive(Default)]
pub struct KinematicBody2dPluginComponentHydrator;

impl PluginComponentHydrator for KinematicBody2dPluginComponentHydrator {
    fn provider_id(&self) -> &'static str {
        PHYSICS_2D_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        KINEMATIC_BODY_2D_COMPONENT_TYPE
    }

    fn hydrate_plugin_payload(
        &self,
        ctx: PluginComponentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let Some(document) = ctx
            .payload
            .as_any()
            .downcast_ref::<KinematicBody2dDocument>()
        else {
            return Err(wrong_payload(&ctx, "KinematicBody2D"));
        };

        ctx.commands.push(SceneCommand::Plugin {
            command: kinematic_body_2d_plugin_scene_command(KinematicBody2dSceneCommand::new(
                ctx.source_mod.to_owned(),
                ctx.entity_name.to_owned(),
                vec2_from_document(document.velocity),
                document.gravity_scale,
                document.terminal_velocity,
            )),
        });
        Ok(())
    }
}
#[derive(Default)]
pub struct AabbCollider2dPluginComponentHydrator;

impl PluginComponentHydrator for AabbCollider2dPluginComponentHydrator {
    fn provider_id(&self) -> &'static str {
        PHYSICS_2D_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        AABB_COLLIDER_2D_COMPONENT_TYPE
    }

    fn hydrate_plugin_payload(
        &self,
        ctx: PluginComponentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let Some(document) = ctx
            .payload
            .as_any()
            .downcast_ref::<AabbCollider2dDocument>()
        else {
            return Err(wrong_payload(&ctx, "AabbCollider2D"));
        };

        ctx.commands.push(SceneCommand::Plugin {
            command: aabb_collider_2d_plugin_scene_command(AabbCollider2dSceneCommand::new(
                ctx.source_mod.to_owned(),
                ctx.entity_name.to_owned(),
                vec2_from_document(document.size),
                vec2_from_document(document.offset),
                document.layer.clone(),
                document.mask.clone(),
            )),
        });
        Ok(())
    }
}
#[derive(Default)]
pub struct StaticCollider2dPluginComponentHydrator;

impl PluginComponentHydrator for StaticCollider2dPluginComponentHydrator {
    fn provider_id(&self) -> &'static str {
        PHYSICS_2D_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        STATIC_COLLIDER_2D_COMPONENT_TYPE
    }

    fn hydrate_plugin_payload(
        &self,
        ctx: PluginComponentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let Some(document) = ctx
            .payload
            .as_any()
            .downcast_ref::<StaticCollider2dDocument>()
        else {
            return Err(wrong_payload(&ctx, "StaticCollider2D"));
        };
        let anchor = anchor_for_entity(ctx.entity);
        let offset = vec2_from_document(document.offset);
        ctx.commands.push(SceneCommand::Plugin {
            command: static_collider_2d_plugin_scene_command(StaticCollider2dSceneCommand::new(
                ctx.source_mod.to_owned(),
                ctx.entity_name.to_owned(),
                vec2_from_document(document.size),
                Vec2::new(anchor.x + offset.x, anchor.y + offset.y),
                document.layer.clone(),
            )),
        });
        Ok(())
    }
}
#[derive(Default)]
pub struct CircleCollider2dPluginComponentHydrator;

impl PluginComponentHydrator for CircleCollider2dPluginComponentHydrator {
    fn provider_id(&self) -> &'static str {
        PHYSICS_2D_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        CIRCLE_COLLIDER_2D_COMPONENT_TYPE
    }

    fn hydrate_plugin_payload(
        &self,
        ctx: PluginComponentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let Some(document) = ctx
            .payload
            .as_any()
            .downcast_ref::<CircleCollider2dDocument>()
        else {
            return Err(wrong_payload(&ctx, "CircleCollider2D"));
        };

        ctx.commands.push(SceneCommand::Plugin {
            command: circle_collider_2d_plugin_scene_command(CircleCollider2dSceneCommand::new(
                ctx.source_mod.to_owned(),
                ctx.entity_name.to_owned(),
                document.radius.max(0.0),
                vec2_from_document(document.offset),
            )),
        });
        Ok(())
    }
}
#[derive(Default)]
pub struct Trigger2dPluginComponentHydrator;

impl PluginComponentHydrator for Trigger2dPluginComponentHydrator {
    fn provider_id(&self) -> &'static str {
        PHYSICS_2D_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        TRIGGER_2D_COMPONENT_TYPE
    }

    fn hydrate_plugin_payload(
        &self,
        ctx: PluginComponentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let Some(document) = ctx.payload.as_any().downcast_ref::<Trigger2dDocument>() else {
            return Err(wrong_payload(&ctx, "Trigger2D"));
        };

        ctx.commands.push(SceneCommand::Plugin {
            command: trigger_2d_plugin_scene_command(Trigger2dSceneCommand::new(
                ctx.source_mod.to_owned(),
                ctx.entity_name.to_owned(),
                vec2_from_document(document.size),
                vec2_from_document(document.offset),
                document.layer.clone(),
                document.mask.clone(),
                document.event.clone(),
            )),
        });
        Ok(())
    }
}
/// Entity translation used as the static collider anchor: the 2D transform
/// when authored, otherwise the XY of the 3D transform, otherwise the origin.
fn anchor_for_entity(entity: &amigo_scene::SceneEntityDocument) -> Vec2 {
    entity
        .transform2
        .map(|transform| Vec2::new(transform.translation.x, transform.translation.y))
        .or_else(|| {
            entity
                .transform3
                .map(|transform| Vec2::new(transform.translation.x, transform.translation.y))
        })
        .unwrap_or(Vec2::new(0.0, 0.0))
}
