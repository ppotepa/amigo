use amigo_scene::{SceneEntityId, SceneService};

use super::{
    viewport_fit_from_scene_command, LayeredImageDrawCommand, LayeredImageInstance,
    LayeredImageLayerOverride, LayeredImageSceneService,
};
use crate::LayeredImage2dSceneCommand;

pub fn queue_layered_image_scene_command(
    scene_service: &SceneService,
    layered_image_scene_service: &LayeredImageSceneService,
    command: &LayeredImage2dSceneCommand,
) -> SceneEntityId {
    let entity = scene_service.find_or_spawn_named_entity(command.entity_name.clone());

    layered_image_scene_service.queue(LayeredImageDrawCommand {
        entity_id: entity,
        entity_name: command.entity_name.clone(),
        render_layer: command.render_layer.clone(),
        image: LayeredImageInstance {
            asset: command.asset.clone(),
            size: command.size,
            base_opacity: command.base_opacity.clamp(0.0, 1.0),
            viewport_fit: viewport_fit_from_scene_command(command.viewport_fit),
            visual_maps: command.visual_maps.clone(),
            layer_overrides: command
                .layer_overrides
                .iter()
                .map(|item| LayeredImageLayerOverride {
                    id: item.id.clone(),
                    opacity: item.opacity,
                    enabled: item.enabled,
                    blend_mode: item.blend_mode.map(Into::into),
                    visual_maps: item.visual_maps.clone(),
                })
                .collect(),
        },
        z_index: command.z_index,
        transform: command.transform,
    });

    entity
}
