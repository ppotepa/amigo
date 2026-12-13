use amigo_2d_composition::{RenderLayerParticipant2d, RenderLayerParticipantProvider2d};
use amigo_runtime::Runtime;

use crate::Particle2dSceneService;

pub struct ParticleRenderLayerParticipants;

impl RenderLayerParticipantProvider2d for ParticleRenderLayerParticipants {
    fn provider_id(&self) -> &'static str {
        "60-particles"
    }

    fn participants(&self, runtime: &Runtime) -> Vec<RenderLayerParticipant2d> {
        let Some(service) = runtime.resolve::<Particle2dSceneService>() else {
            return Vec::new();
        };
        service
            .draw_commands()
            .into_iter()
            .map(|command| RenderLayerParticipant2d {
                entity_name: command.emitter_entity_name,
                render_layer: command.render_layer,
                kind: "ParticleEmitter2D",
            })
            .collect()
    }
}
