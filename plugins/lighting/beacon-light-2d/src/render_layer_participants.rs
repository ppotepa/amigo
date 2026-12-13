use amigo_2d_composition::{RenderLayerParticipant2d, RenderLayerParticipantProvider2d};
use amigo_runtime::Runtime;

use crate::BeaconLight2dSceneService;

pub struct BeaconRenderLayerParticipants;

impl RenderLayerParticipantProvider2d for BeaconRenderLayerParticipants {
    fn provider_id(&self) -> &'static str {
        "50-beacon"
    }

    fn participants(&self, runtime: &Runtime) -> Vec<RenderLayerParticipant2d> {
        let Some(service) = runtime.resolve::<BeaconLight2dSceneService>() else {
            return Vec::new();
        };
        service
            .commands()
            .into_iter()
            .map(|command| RenderLayerParticipant2d {
                entity_name: command.entity_name,
                render_layer: command.render_layer,
                kind: "BeaconLight2D",
            })
            .collect()
    }
}
