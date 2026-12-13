use amigo_render_api::LayeredImageAsset;

use super::LayeredImageLayerOverride;

pub fn apply_layer_overrides(
    asset: &mut LayeredImageAsset,
    overrides: &[LayeredImageLayerOverride],
) {
    for override_ in overrides {
        let Some(layer) = asset
            .layers
            .iter_mut()
            .find(|layer| layer.id == override_.id)
        else {
            continue;
        };
        if let Some(opacity) = override_.opacity {
            layer.opacity = opacity.clamp(0.0, 4.0);
        }
        if let Some(enabled) = override_.enabled {
            layer.enabled = enabled;
        }
        if let Some(blend_mode) = override_.blend_mode {
            layer.blend_mode = blend_mode;
        }
    }
}
