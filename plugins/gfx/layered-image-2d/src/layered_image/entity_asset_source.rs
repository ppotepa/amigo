use std::sync::Arc;

use amigo_assets::AssetKey;
use amigo_render_api::LayeredImageEntityAssetSource;

use super::LayeredImageSceneService;

/// Exposes the queued layered image draws to other domains by entity name.
pub struct LayeredImageSceneEntityAssetSource {
    layered_images: Arc<LayeredImageSceneService>,
}

impl LayeredImageSceneEntityAssetSource {
    pub fn new(layered_images: Arc<LayeredImageSceneService>) -> Self {
        Self { layered_images }
    }
}

impl LayeredImageEntityAssetSource for LayeredImageSceneEntityAssetSource {
    fn layered_image_asset_key(&self, entity_name: &str) -> Option<AssetKey> {
        self.layered_images
            .commands()
            .into_iter()
            .find(|command| command.entity_name == entity_name)
            .map(|command| command.image.asset)
    }
}
