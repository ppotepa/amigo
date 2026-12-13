use std::sync::{Arc, RwLock};

/// Read-only view of the light sources a 2D light receiver can bind to.
///
/// Implemented by the lighting domain; consumers (particles, ...) resolve it through
/// [`LightReceiverSourceCatalog2dRegistry`] instead of depending on the lighting plugin.
pub trait LightReceiverSourceCatalog2d: Send + Sync {
    /// Channel ids of the lightmap source `source_id`, or `None` when no such source exists.
    fn lightmap_channel_ids(&self, source_id: &str) -> Option<Vec<String>>;
    fn has_global_light(&self, id: &str) -> bool;
}

#[derive(Clone, Default)]
pub struct LightReceiverSourceCatalog2dRegistry {
    catalogs: Arc<RwLock<Vec<Arc<dyn LightReceiverSourceCatalog2d>>>>,
}

impl LightReceiverSourceCatalog2dRegistry {
    pub fn register(&self, catalog: Arc<dyn LightReceiverSourceCatalog2d>) {
        self.catalogs
            .write()
            .expect("light receiver source catalog registry lock poisoned")
            .push(catalog);
    }

    pub fn lightmap_channel_ids(&self, source_id: &str) -> Option<Vec<String>> {
        self.catalogs
            .read()
            .expect("light receiver source catalog registry lock poisoned")
            .iter()
            .find_map(|catalog| catalog.lightmap_channel_ids(source_id))
    }

    pub fn has_global_light(&self, id: &str) -> bool {
        self.catalogs
            .read()
            .expect("light receiver source catalog registry lock poisoned")
            .iter()
            .any(|catalog| catalog.has_global_light(id))
    }
}
