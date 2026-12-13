use serde::{Deserialize, Serialize};

use amigo_scene::{
    PluginComponentHydrationContext, PluginComponentHydrator, SceneCommand, SceneDocumentResult,
    SceneVec2Document,
};

use super::support::{shutter_motion_component_support, wrong_payload, SHUTTER_MOTION_PLUGIN_ID};
use super::{bounds_2d_plugin_scene_command, Bounds2dSceneCommand, BoundsBehavior2dSceneCommand};
use amigo_scene::hydration_support::vec2_from_document;

pub const BOUNDS_2D_COMPONENT_TYPE: &str = "amigo.camera.shutter-motion.Bounds2D";

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Bounds2dBehaviorDocument {
    Bounce,
    Wrap,
    Hide,
    Despawn,
    Clamp,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Bounds2dDocument {
    pub min: SceneVec2Document,
    pub max: SceneVec2Document,
    pub behavior: Bounds2dBehaviorDocument,
    #[serde(default = "default_bounds_restitution")]
    pub restitution: f32,
}

fn default_bounds_restitution() -> f32 {
    1.0
}

shutter_motion_component_support! {
    document: Bounds2dDocument,
    component_type: BOUNDS_2D_COMPONENT_TYPE,
    alias: "Bounds2D",
    descriptor: bounds_2d_scene_descriptor,
    descriptor_provider: Bounds2dSceneDescriptorProvider,
    schema_provider: Bounds2dSceneSchemaProvider,
    graph_provider: Bounds2dPluginGraphProvider,
}

#[derive(Default)]
pub struct Bounds2dPluginComponentHydrator;

impl PluginComponentHydrator for Bounds2dPluginComponentHydrator {
    fn provider_id(&self) -> &'static str {
        SHUTTER_MOTION_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        BOUNDS_2D_COMPONENT_TYPE
    }

    fn hydrate_plugin_payload(
        &self,
        ctx: PluginComponentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let Some(document) = ctx.payload.as_any().downcast_ref::<Bounds2dDocument>() else {
            return Err(wrong_payload(&ctx, "Bounds2D"));
        };
        ctx.commands.push(SceneCommand::Plugin {
            command: bounds_2d_plugin_scene_command(Bounds2dSceneCommand::new(
                ctx.source_mod.to_owned(),
                ctx.entity_name.to_owned(),
                vec2_from_document(document.min),
                vec2_from_document(document.max),
                bounds_behavior_from_document(document.behavior, document.restitution),
            )),
        });
        Ok(())
    }
}

fn bounds_behavior_from_document(
    behavior: Bounds2dBehaviorDocument,
    restitution: f32,
) -> BoundsBehavior2dSceneCommand {
    match behavior {
        Bounds2dBehaviorDocument::Bounce => BoundsBehavior2dSceneCommand::Bounce {
            restitution: restitution.max(0.0),
        },
        Bounds2dBehaviorDocument::Wrap => BoundsBehavior2dSceneCommand::Wrap,
        Bounds2dBehaviorDocument::Hide => BoundsBehavior2dSceneCommand::Hide,
        Bounds2dBehaviorDocument::Despawn => BoundsBehavior2dSceneCommand::Despawn,
        Bounds2dBehaviorDocument::Clamp => BoundsBehavior2dSceneCommand::Clamp,
    }
}
