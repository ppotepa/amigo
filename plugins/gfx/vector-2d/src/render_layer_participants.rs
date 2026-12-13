use amigo_2d_composition::{RenderLayerParticipant2d, RenderLayerParticipantProvider2d};
use amigo_runtime::Runtime;

use crate::VectorSceneService;

pub struct VectorRenderLayerParticipants;

impl RenderLayerParticipantProvider2d for VectorRenderLayerParticipants {
    fn provider_id(&self) -> &'static str {
        "40-vector"
    }

    fn participants(&self, runtime: &Runtime) -> Vec<RenderLayerParticipant2d> {
        let Some(service) = runtime.resolve::<VectorSceneService>() else {
            return Vec::new();
        };
        service
            .commands()
            .into_iter()
            .map(|command| RenderLayerParticipant2d {
                entity_name: command.entity_name,
                render_layer: command.render_layer,
                kind: "Vector2D",
            })
            .collect()
    }
}
