use crate::{
    ComponentMetadataProvider, ComponentRegistry, ComponentTypeDescriptor, camera_3d_descriptor,
    entity_pool_descriptor, lifetime_descriptor, light_3d_descriptor,
    tile_map_marker_2d_descriptor,
};

pub struct EngineRender3dMetadataProvider;
pub struct EngineRender2dMetadataProvider;
pub struct EngineGameplayMetadataProvider;

impl ComponentMetadataProvider for EngineRender3dMetadataProvider {
    fn provider_id(&self) -> &'static str {
        "amigo.engine.metadata.render3d"
    }

    fn register_component_metadata(&self, registry: &mut ComponentRegistry) {
        registry.extend([
            camera_3d_descriptor(),
            light_3d_descriptor(),
        ]);
    }
}

impl ComponentMetadataProvider for EngineRender2dMetadataProvider {
    fn provider_id(&self) -> &'static str {
        "amigo.engine.metadata.render2d"
    }

    fn register_component_metadata(&self, registry: &mut ComponentRegistry) {
        registry.extend([
            tile_map_marker_2d_descriptor(),
        ]);
    }
}

impl ComponentMetadataProvider for EngineGameplayMetadataProvider {
    fn provider_id(&self) -> &'static str {
        "amigo.engine.metadata.gameplay"
    }

    fn register_component_metadata(&self, registry: &mut ComponentRegistry) {
        registry.extend([
            lifetime_descriptor(),
            entity_pool_descriptor(),
        ]);
    }
}

/// Builds the engine-owned compatibility metadata catalog through the same
/// provider contract used by domain plugins. New descriptors should move to
/// their owning crate and disappear from these compatibility providers.
pub fn engine_owned_component_registry() -> ComponentRegistry {
    let mut registry = ComponentRegistry::new(std::iter::empty::<ComponentTypeDescriptor>());
    EngineRender3dMetadataProvider.register_component_metadata(&mut registry);
    EngineRender2dMetadataProvider.register_component_metadata(&mut registry);
    EngineGameplayMetadataProvider.register_component_metadata(&mut registry);
    registry
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::default_component_registry;

    #[test]
    fn provider_owned_engine_catalog_matches_compatibility_catalog() {
        let expected = default_component_registry()
            .iter()
            .map(|descriptor| descriptor.kind_id)
            .collect::<BTreeSet<_>>();
        let actual = engine_owned_component_registry()
            .iter()
            .map(|descriptor| descriptor.kind_id)
            .collect::<BTreeSet<_>>();
        assert_eq!(actual, expected);
    }
}
