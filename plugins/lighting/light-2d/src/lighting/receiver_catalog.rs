use std::sync::Arc;

use amigo_material_api::LightReceiverSourceCatalog2d;

use super::{GlobalLight2dSceneService, LightMap2dSceneService};

/// Exposes the lightmap sources and global lights to light receivers owned by other domains.
pub struct Lighting2dReceiverSourceCatalog {
    global_lights: Arc<GlobalLight2dSceneService>,
    lightmaps: Arc<LightMap2dSceneService>,
}

impl Lighting2dReceiverSourceCatalog {
    pub fn new(
        global_lights: Arc<GlobalLight2dSceneService>,
        lightmaps: Arc<LightMap2dSceneService>,
    ) -> Self {
        Self {
            global_lights,
            lightmaps,
        }
    }
}

impl LightReceiverSourceCatalog2d for Lighting2dReceiverSourceCatalog {
    fn lightmap_channel_ids(&self, source_id: &str) -> Option<Vec<String>> {
        self.lightmaps
            .commands()
            .into_iter()
            .find(|source| source.id == source_id)
            .map(|source| {
                source
                    .channels
                    .into_iter()
                    .map(|channel| channel.id)
                    .collect()
            })
    }

    fn has_global_light(&self, id: &str) -> bool {
        self.global_lights
            .commands()
            .iter()
            .any(|light| light.id == id)
    }
}
