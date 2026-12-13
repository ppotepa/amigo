use std::sync::{Arc, RwLock};

use amigo_assets::AssetKey;

/// Resolves the layered image asset drawn by a named scene entity.
///
/// Implemented by the layered image domain; consumers (lighting, ...) resolve it through
/// [`LayeredImageEntityAssetSourceRegistry`] instead of depending on the layered image plugin.
pub trait LayeredImageEntityAssetSource: Send + Sync {
    fn layered_image_asset_key(&self, entity_name: &str) -> Option<AssetKey>;
}

#[derive(Clone, Default)]
pub struct LayeredImageEntityAssetSourceRegistry {
    sources: Arc<RwLock<Vec<Arc<dyn LayeredImageEntityAssetSource>>>>,
}

impl LayeredImageEntityAssetSourceRegistry {
    pub fn register(&self, source: Arc<dyn LayeredImageEntityAssetSource>) {
        self.sources
            .write()
            .expect("layered image entity asset source registry lock poisoned")
            .push(source);
    }

    pub fn layered_image_asset_key(&self, entity_name: &str) -> Option<AssetKey> {
        self.sources
            .read()
            .expect("layered image entity asset source registry lock poisoned")
            .iter()
            .find_map(|source| source.layered_image_asset_key(entity_name))
    }
}
