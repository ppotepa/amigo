use amigo_2d_composition::{RenderLayerParticipant2d, RenderLayerParticipantProvider2d};
use amigo_runtime::Runtime;

use crate::SpriteSceneService;

pub struct SpriteRenderLayerParticipants;

impl RenderLayerParticipantProvider2d for SpriteRenderLayerParticipants {
    fn provider_id(&self) -> &'static str {
        "20-sprite"
    }

    fn participants(&self, runtime: &Runtime) -> Vec<RenderLayerParticipant2d> {
        let Some(service) = runtime.resolve::<SpriteSceneService>() else {
            return Vec::new();
        };
        service
            .commands()
            .into_iter()
            .map(|command| RenderLayerParticipant2d {
                entity_name: command.entity_name,
                render_layer: command.render_layer,
                kind: "Sprite2D",
            })
            .collect()
    }
}
