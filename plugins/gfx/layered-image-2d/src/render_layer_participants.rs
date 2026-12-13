use amigo_2d_composition::{RenderLayerParticipant2d, RenderLayerParticipantProvider2d};
use amigo_runtime::Runtime;

use crate::LayeredImageSceneService;

pub struct LayeredImageRenderLayerParticipants;

impl RenderLayerParticipantProvider2d for LayeredImageRenderLayerParticipants {
    fn provider_id(&self) -> &'static str {
        "30-layered-image"
    }

    fn participants(&self, runtime: &Runtime) -> Vec<RenderLayerParticipant2d> {
        let Some(service) = runtime.resolve::<LayeredImageSceneService>() else {
            return Vec::new();
        };
        service
            .commands()
            .into_iter()
            .map(|command| RenderLayerParticipant2d {
                entity_name: command.entity_name,
                render_layer: command.render_layer,
                kind: "LayeredImage2D",
            })
            .collect()
    }
}
