use amigo_assets::AssetKey;
use amigo_scene::{
    PluginComponentHydrationContext, PluginComponentHydrator, SceneCommand, SceneDocumentError,
    SceneDocumentResult,
};

use super::support::MESH_3D_PLUGIN_ID;
use super::{
    MESH_3D_COMPONENT_TYPE, Mesh3dDocument, Mesh3dSceneCommand, mesh_3d_plugin_scene_command,
};
use amigo_scene::hydration_support::transform3_for_entity;

#[derive(Default)]
pub struct Mesh3dPluginComponentHydrator;

impl PluginComponentHydrator for Mesh3dPluginComponentHydrator {
    fn provider_id(&self) -> &'static str {
        MESH_3D_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        MESH_3D_COMPONENT_TYPE
    }

    fn hydrate_plugin_payload(
        &self,
        ctx: PluginComponentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let Some(document) = ctx.payload.as_any().downcast_ref::<Mesh3dDocument>() else {
            return Err(SceneDocumentError::Hydration {
                scene_id: ctx.document.scene.id.clone(),
                entity_id: ctx.entity.id.clone(),
                component_kind: ctx.component_type.to_owned(),
                message: "Mesh3D plugin hydrator received wrong payload".to_owned(),
            });
        };

        ctx.commands.push(SceneCommand::Plugin {
            command: mesh_3d_plugin_scene_command(Mesh3dSceneCommand {
                source_mod: ctx.source_mod.to_owned(),
                entity_name: ctx.entity_name.to_owned(),
                mesh_asset: AssetKey::new(document.mesh.clone()),
                transform: transform3_for_entity(ctx.entity),
            }),
        });
        Ok(())
    }
}
