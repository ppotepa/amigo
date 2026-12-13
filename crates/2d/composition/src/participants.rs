use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};

use amigo_core::AmigoResult;
use amigo_runtime::{Runtime, ServiceRegistry};

/// One entity that draws into a named 2D render layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderLayerParticipant2d {
    pub entity_name: String,
    pub render_layer: String,
    pub kind: &'static str,
}

/// Domain-owned source of render layer participants (sprites, text, particles, ...).
pub trait RenderLayerParticipantProvider2d: Send + Sync {
    fn provider_id(&self) -> &'static str;
    fn participants(&self, runtime: &Runtime) -> Vec<RenderLayerParticipant2d>;
}

/// Registry of participant providers, iterated in `provider_id` order.
#[derive(Clone, Default)]
pub struct RenderLayerParticipant2dRegistry {
    providers: Arc<RwLock<BTreeMap<&'static str, Arc<dyn RenderLayerParticipantProvider2d>>>>,
}

impl RenderLayerParticipant2dRegistry {
    pub fn register(&self, provider: Arc<dyn RenderLayerParticipantProvider2d>) {
        self.providers
            .write()
            .expect("render layer participant registry lock poisoned")
            .insert(provider.provider_id(), provider);
    }

    pub fn providers(&self) -> Vec<Arc<dyn RenderLayerParticipantProvider2d>> {
        self.providers
            .read()
            .expect("render layer participant registry lock poisoned")
            .values()
            .cloned()
            .collect()
    }

    pub fn participants(&self, runtime: &Runtime) -> Vec<RenderLayerParticipant2d> {
        self.providers()
            .into_iter()
            .flat_map(|provider| provider.participants(runtime))
            .collect()
    }
}

/// Registers a participant provider, creating the registry when it is missing so that
/// plugin registration order does not matter. `Composition2dPlugin` also ensures it.
pub fn register_render_layer_participant_provider_2d(
    registry: &mut ServiceRegistry,
    provider: impl RenderLayerParticipantProvider2d + 'static,
) -> AmigoResult<()> {
    ensure_render_layer_participant_registry_2d(registry)?.register(Arc::new(provider));
    Ok(())
}

pub(crate) fn ensure_render_layer_participant_registry_2d(
    registry: &mut ServiceRegistry,
) -> AmigoResult<Arc<RenderLayerParticipant2dRegistry>> {
    if let Some(existing) = registry.resolve::<RenderLayerParticipant2dRegistry>() {
        return Ok(existing);
    }
    registry.register(RenderLayerParticipant2dRegistry::default())?;
    registry.required::<RenderLayerParticipant2dRegistry>()
}
