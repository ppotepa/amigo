use amigo_assets::AssetKey;
use amigo_math::Vec3;
use amigo_scene::{
    PluginComponentHydrationContext, PluginComponentHydrator, SceneCommand, SceneDocumentResult,
};

use super::support::{PHYSICS_3D_PLUGIN_ID, wrong_payload};
use super::{
    BOX_COLLIDER_3D_COMPONENT_TYPE, BoxCollider3dDocument, BoxCollider3dSceneCommand,
    PHYSICS_SPAWNER_3D_COMPONENT_TYPE, PHYSICS_WORLD_3D_COMPONENT_TYPE, PhysicsSpawner3dDocument,
    PhysicsSpawner3dSceneCommand, PhysicsWorld3dDocument, PhysicsWorld3dSceneCommand,
    RIGID_BODY_3D_COMPONENT_TYPE, RigidBody3dDocument, RigidBody3dSceneCommand,
    STATIC_BOX_COLLIDER_3D_COMPONENT_TYPE, StaticBoxCollider3dDocument,
    StaticBoxCollider3dSceneCommand, box_collider_3d_plugin_scene_command,
    physics_spawner_3d_plugin_scene_command, physics_world_3d_plugin_scene_command,
    rigid_body_3d_plugin_scene_command, static_box_collider_3d_plugin_scene_command,
};
use amigo_scene::hydration_support::vec3_from_document;

#[derive(Default)]
pub struct PhysicsWorld3dPluginComponentHydrator;

impl PluginComponentHydrator for PhysicsWorld3dPluginComponentHydrator {
    fn provider_id(&self) -> &'static str {
        PHYSICS_3D_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        PHYSICS_WORLD_3D_COMPONENT_TYPE
    }

    fn hydrate_plugin_payload(
        &self,
        ctx: PluginComponentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let Some(document) = ctx
            .payload
            .as_any()
            .downcast_ref::<PhysicsWorld3dDocument>()
        else {
            return Err(wrong_payload(&ctx, "PhysicsWorld3D"));
        };

        ctx.commands.push(SceneCommand::Plugin {
            command: physics_world_3d_plugin_scene_command(PhysicsWorld3dSceneCommand {
                source_mod: ctx.source_mod.to_owned(),
                entity_name: ctx.entity_name.to_owned(),
                gravity: vec3_from_document(document.gravity),
                substeps: document.substeps,
                solver_iterations: document.solver_iterations,
                ccd_substeps: document.ccd_substeps,
            }),
        });
        Ok(())
    }
}

#[derive(Default)]
pub struct RigidBody3dPluginComponentHydrator;

impl PluginComponentHydrator for RigidBody3dPluginComponentHydrator {
    fn provider_id(&self) -> &'static str {
        PHYSICS_3D_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        RIGID_BODY_3D_COMPONENT_TYPE
    }

    fn hydrate_plugin_payload(
        &self,
        ctx: PluginComponentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let Some(document) = ctx.payload.as_any().downcast_ref::<RigidBody3dDocument>() else {
            return Err(wrong_payload(&ctx, "RigidBody3D"));
        };

        ctx.commands.push(SceneCommand::Plugin {
            command: rigid_body_3d_plugin_scene_command(
                RigidBody3dSceneCommand::new(
                    ctx.source_mod.to_owned(),
                    ctx.entity_name.to_owned(),
                    vec3_from_document(document.velocity),
                    document.gravity_scale,
                    document.restitution,
                )
                .with_angular(
                    vec3_from_document(document.angular_velocity),
                    document.angular_damping,
                )
                .with_physical_properties(
                    document.mass,
                    document.linear_damping,
                    document.friction,
                    document.ccd,
                ),
            ),
        });
        Ok(())
    }
}

#[derive(Default)]
pub struct BoxCollider3dPluginComponentHydrator;

impl PluginComponentHydrator for BoxCollider3dPluginComponentHydrator {
    fn provider_id(&self) -> &'static str {
        PHYSICS_3D_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        BOX_COLLIDER_3D_COMPONENT_TYPE
    }

    fn hydrate_plugin_payload(
        &self,
        ctx: PluginComponentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let Some(document) = ctx.payload.as_any().downcast_ref::<BoxCollider3dDocument>() else {
            return Err(wrong_payload(&ctx, "BoxCollider3D"));
        };

        ctx.commands.push(SceneCommand::Plugin {
            command: box_collider_3d_plugin_scene_command(BoxCollider3dSceneCommand::new(
                ctx.source_mod.to_owned(),
                ctx.entity_name.to_owned(),
                vec3_from_document(document.size),
                vec3_from_document(document.offset),
            )),
        });
        Ok(())
    }
}

#[derive(Default)]
pub struct StaticBoxCollider3dPluginComponentHydrator;

impl PluginComponentHydrator for StaticBoxCollider3dPluginComponentHydrator {
    fn provider_id(&self) -> &'static str {
        PHYSICS_3D_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        STATIC_BOX_COLLIDER_3D_COMPONENT_TYPE
    }

    fn hydrate_plugin_payload(
        &self,
        ctx: PluginComponentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let Some(document) = ctx
            .payload
            .as_any()
            .downcast_ref::<StaticBoxCollider3dDocument>()
        else {
            return Err(wrong_payload(&ctx, "StaticBoxCollider3D"));
        };
        let anchor = anchor_for_entity(ctx.entity);
        let offset = vec3_from_document(document.offset);

        ctx.commands.push(SceneCommand::Plugin {
            command: static_box_collider_3d_plugin_scene_command(
                StaticBoxCollider3dSceneCommand::new(
                    ctx.source_mod.to_owned(),
                    ctx.entity_name.to_owned(),
                    vec3_from_document(document.size),
                    Vec3::new(
                        anchor.x + offset.x,
                        anchor.y + offset.y,
                        anchor.z + offset.z,
                    ),
                )
                .with_surface(document.friction, document.restitution),
            ),
        });
        Ok(())
    }
}

#[derive(Default)]
pub struct PhysicsSpawner3dPluginComponentHydrator;

impl PluginComponentHydrator for PhysicsSpawner3dPluginComponentHydrator {
    fn provider_id(&self) -> &'static str {
        PHYSICS_3D_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        PHYSICS_SPAWNER_3D_COMPONENT_TYPE
    }

    fn hydrate_plugin_payload(
        &self,
        ctx: PluginComponentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let Some(document) = ctx
            .payload
            .as_any()
            .downcast_ref::<PhysicsSpawner3dDocument>()
        else {
            return Err(wrong_payload(&ctx, "PhysicsSpawner3D"));
        };

        ctx.commands.push(SceneCommand::Plugin {
            command: physics_spawner_3d_plugin_scene_command(PhysicsSpawner3dSceneCommand {
                source_mod: ctx.source_mod.to_owned(),
                entity_name: ctx.entity_name.to_owned(),
                entity_prefix: document.entity_prefix.clone(),
                mesh: AssetKey::new(document.mesh.clone()),
                material: AssetKey::new(document.material.clone()),
                material_label: document
                    .material_label
                    .clone()
                    .unwrap_or_else(|| "cube-material".to_owned()),
                interval_seconds: document.interval_seconds,
                origin: vec3_from_document(document.origin),
                spawn_scale: vec3_from_document(document.spawn_scale),
                grid_spacing: vec3_from_document(document.grid_spacing),
                initial_velocity: vec3_from_document(document.initial_velocity),
                angular_velocity: vec3_from_document(document.angular_velocity),
                spawn_position_jitter: vec3_from_document(document.spawn_position_jitter),
                spawn_rotation_jitter: vec3_from_document(document.spawn_rotation_jitter),
                initial_velocity_jitter: vec3_from_document(document.initial_velocity_jitter),
                angular_velocity_jitter: vec3_from_document(document.angular_velocity_jitter),
                mass: document.mass,
                linear_damping: document.linear_damping,
                angular_damping: document.angular_damping,
                gravity_scale: document.gravity_scale,
                restitution: document.restitution,
                friction: document.friction,
                ccd: document.ccd,
                collider_size: vec3_from_document(document.collider_size),
                max_alive: document.max_alive,
                counter_entity: document.counter_entity.clone(),
                counter_prefix: document.counter_prefix.clone(),
                counter_font: document.counter_font.as_ref().map(AssetKey::new),
                counter_size: document.counter_size,
                counter_position: vec3_from_document(document.counter_position),
            }),
        });
        Ok(())
    }
}

/// Entity translation used as the static collider anchor: the 3D transform
/// when authored, otherwise the 2D transform lifted to z = 0, otherwise the origin.
fn anchor_for_entity(entity: &amigo_scene::SceneEntityDocument) -> Vec3 {
    entity
        .transform3
        .map(|transform| vec3_from_document(transform.translation))
        .or_else(|| {
            entity
                .transform2
                .map(|transform| Vec3::new(transform.translation.x, transform.translation.y, 0.0))
        })
        .unwrap_or(Vec3::ZERO)
}
