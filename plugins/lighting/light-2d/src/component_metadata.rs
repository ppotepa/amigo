use amigo_scene::{
    BoundsPolicy, ComponentDomain, ComponentMetadataProvider, ComponentRegistry,
    ComponentTypeDescriptor, EditorControlKind, EditorPropertyEditorKind, EditorPropertyValueKind,
    MetadataTraitKind, TransformPolicy, editor_property, entity_component_descriptor,
};

pub fn lightmap_2d_source_descriptor() -> ComponentTypeDescriptor {
    entity_component_descriptor(
        "LightMap2DSource",
        "LightMap2DSource",
        "Light Map 2D Source",
        &[ComponentDomain::Render2D],
        &[
            MetadataTraitKind::Renderable2D,
            MetadataTraitKind::GenericEditable,
        ],
        &[
            editor_property!(
                "id",
                "Id",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::Renderable2D,
                "render2d.lightmap"
            ),
            editor_property!(ro "source", "Source", MetadataTraitKind::Renderable2D, "render2d.lightmap"),
            editor_property!(ro "channels", "Channels", MetadataTraitKind::Renderable2D, "render2d.lightmap"),
        ],
        &[],
        TransformPolicy::None,
        BoundsPolicy::None,
        &[EditorControlKind::InspectorOnly],
        &[],
    )
}

#[derive(Default)]
pub struct LightMap2dSourceComponentMetadataProvider;

impl ComponentMetadataProvider for LightMap2dSourceComponentMetadataProvider {
    fn provider_id(&self) -> &'static str {
        "amigo.lighting.light-2d.lightmap-component-metadata"
    }

    fn register_component_metadata(&self, registry: &mut ComponentRegistry) {
        registry
            .try_insert(lightmap_2d_source_descriptor())
            .expect("duplicate LightMap2DSource component metadata");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use amigo_runtime::ServiceRegistry;
    use amigo_scene::{
        ComponentMetadataProviderRegistry, component_registry_with_providers,
        default_component_registry, register_component_metadata_provider,
    };

    #[test]
    fn provider_registers_descriptors() {
        let mut registry = ServiceRegistry::default();
        registry
            .register(ComponentMetadataProviderRegistry::default())
            .unwrap();

        register_component_metadata_provider(&registry, LightMap2dSourceComponentMetadataProvider)
            .unwrap();

        let providers = registry
            .resolve::<ComponentMetadataProviderRegistry>()
            .expect("metadata provider registry should remain registered");
        assert_eq!(
            providers.provider_ids(),
            vec!["amigo.lighting.light-2d.lightmap-component-metadata"]
        );

        let component_registry = component_registry_with_providers(Some(providers.as_ref()));
        assert!(component_registry.descriptor("LightMap2DSource").is_some());
        assert!(
            default_component_registry()
                .descriptor("LightMap2DSource")
                .is_none()
        );
    }
}
