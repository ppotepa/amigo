use amigo_assets::AssetKey;
use amigo_scene::{
    PluginComponentHydrationContext, PluginComponentHydrator, SceneCommand, SceneDocumentError,
    SceneDocumentResult,
};

use super::support::TEXT_3D_PLUGIN_ID;
use super::{
    TEXT_3D_COMPONENT_TYPE, Text3dDocument, Text3dSceneCommand, text_3d_plugin_scene_command,
};
use amigo_scene::hydration_support::transform3_for_entity;

#[derive(Default)]
pub struct Text3dPluginComponentHydrator;

impl PluginComponentHydrator for Text3dPluginComponentHydrator {
    fn provider_id(&self) -> &'static str {
        TEXT_3D_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        TEXT_3D_COMPONENT_TYPE
    }

    fn hydrate_plugin_payload(
        &self,
        ctx: PluginComponentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let Some(document) = ctx.payload.as_any().downcast_ref::<Text3dDocument>() else {
            return Err(SceneDocumentError::Hydration {
                scene_id: ctx.document.scene.id.clone(),
                entity_id: ctx.entity.id.clone(),
                component_kind: ctx.component_type.to_owned(),
                message: "Text3D plugin hydrator received wrong payload".to_owned(),
            });
        };

        ctx.commands.push(SceneCommand::Plugin {
            command: text_3d_plugin_scene_command(Text3dSceneCommand {
                source_mod: ctx.source_mod.to_owned(),
                entity_name: ctx.entity_name.to_owned(),
                content: document.content.clone(),
                font: AssetKey::new(document.font.clone()),
                size: document.size,
                transform: transform3_for_entity(ctx.entity),
            }),
        });
        Ok(())
    }
}
