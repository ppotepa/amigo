use amigo_assets::AssetKey;
use amigo_scene::{
    PluginComponentHydrationContext, PluginComponentHydrator, SceneCommand, SceneDocumentError,
    SceneDocumentResult,
};

use super::support::MATERIAL_3D_PLUGIN_ID;
use super::{
    MATERIAL_3D_COMPONENT_TYPE, Material3dDocument, Material3dSceneCommand,
    material_3d_plugin_scene_command,
};
use amigo_scene::hydration_support::parse_color_rgba_hex;

#[derive(Default)]
pub struct Material3dPluginComponentHydrator;

impl PluginComponentHydrator for Material3dPluginComponentHydrator {
    fn provider_id(&self) -> &'static str {
        MATERIAL_3D_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        MATERIAL_3D_COMPONENT_TYPE
    }

    fn hydrate_plugin_payload(
        &self,
        ctx: PluginComponentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let Some(document) = ctx.payload.as_any().downcast_ref::<Material3dDocument>() else {
            return Err(SceneDocumentError::Hydration {
                scene_id: ctx.document.scene.id.clone(),
                entity_id: ctx.entity.id.clone(),
                component_kind: ctx.component_type.to_owned(),
                message: "Material3D plugin hydrator received wrong payload".to_owned(),
            });
        };

        let mut command = Material3dSceneCommand::new(
            ctx.source_mod.to_owned(),
            ctx.entity_name.to_owned(),
            document.label.clone(),
            document.source.as_ref().map(AssetKey::new),
        );
        if let Some(albedo) = document.albedo.as_deref() {
            command.albedo = parse_color_rgba_hex(
                albedo,
                &ctx.document.scene.id,
                &ctx.entity.id,
                ctx.component_type,
            )?;
        }
        command.render_order = document.render_order;

        ctx.commands.push(SceneCommand::Plugin {
            command: material_3d_plugin_scene_command(command),
        });
        Ok(())
    }
}
