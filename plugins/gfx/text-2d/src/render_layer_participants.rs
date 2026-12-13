use amigo_2d_composition::{RenderLayerParticipant2d, RenderLayerParticipantProvider2d};
use amigo_runtime::Runtime;

use crate::Text2dSceneService;

pub struct Text2dRenderLayerParticipants;

impl RenderLayerParticipantProvider2d for Text2dRenderLayerParticipants {
    fn provider_id(&self) -> &'static str {
        "10-text"
    }

    fn participants(&self, runtime: &Runtime) -> Vec<RenderLayerParticipant2d> {
        let Some(service) = runtime.resolve::<Text2dSceneService>() else {
            return Vec::new();
        };
        service
            .commands()
            .into_iter()
            .map(|command| RenderLayerParticipant2d {
                entity_name: command.entity_name,
                render_layer: command.render_layer,
                kind: "Text2D",
            })
            .collect()
    }
}
