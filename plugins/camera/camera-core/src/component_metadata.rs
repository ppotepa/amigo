use amigo_scene::{
    editor_property, entity_component_descriptor, BoundsPolicy, ComponentDomain,
    ComponentMetadataProvider, ComponentRegistry, ComponentTypeDescriptor, EditorControlKind,
    EditorPropertyEditorKind, EditorPropertyValueKind, MetadataTraitKind, TransformPolicy,
};

pub fn camera_follow_2d_descriptor() -> ComponentTypeDescriptor {
    entity_component_descriptor(
        "CameraFollow2D",
        "CameraFollow2D",
        "Camera Follow 2D",
        &[ComponentDomain::Camera],
        &[
            MetadataTraitKind::Camera,
            MetadataTraitKind::UsesTransform2D,
            MetadataTraitKind::GenericEditable,
        ],
        &[
            editor_property!(
                "target",
                "Target",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::Camera,
                "camera.properties"
            ),
            editor_property!(
                "offset",
                "Offset",
                EditorPropertyValueKind::Vec2,
                EditorPropertyEditorKind::Vec2,
                MetadataTraitKind::Camera,
                "camera.properties"
            ),
            editor_property!(
                "lerp",
                "Lerp",
                EditorPropertyValueKind::Number,
                EditorPropertyEditorKind::Number,
                MetadataTraitKind::Camera,
                "camera.properties"
            ),
            editor_property!(
                "sway_amount",
                "Sway Amount",
                EditorPropertyValueKind::Number,
                EditorPropertyEditorKind::Number,
                MetadataTraitKind::Camera,
                "camera.properties"
            ),
            editor_property!(
                "sway_frequency",
                "Sway Frequency",
                EditorPropertyValueKind::Number,
                EditorPropertyEditorKind::Number,
                MetadataTraitKind::Camera,
                "camera.properties"
            ),
            editor_property!(
                "lookahead_max_distance",
                "Lookahead Max Distance",
                EditorPropertyValueKind::Number,
                EditorPropertyEditorKind::Number,
                MetadataTraitKind::Camera,
                "camera.properties"
            ),
            editor_property!(
                "lookahead_velocity_scale",
                "Lookahead Velocity Scale",
                EditorPropertyValueKind::Number,
                EditorPropertyEditorKind::Number,
                MetadataTraitKind::Camera,
                "camera.properties"
            ),
        ],
        &[],
        TransformPolicy::None,
        BoundsPolicy::None,
        &[EditorControlKind::InspectorOnly],
        &[],
    )
}

pub fn parallax_2d_descriptor() -> ComponentTypeDescriptor {
    entity_component_descriptor(
        "Parallax2D",
        "Parallax2D",
        "Parallax 2D",
        &[ComponentDomain::Render2D, ComponentDomain::Camera],
        &[
            MetadataTraitKind::Renderable2D,
            MetadataTraitKind::Camera,
            MetadataTraitKind::GenericEditable,
        ],
        &[
            editor_property!(
                "camera",
                "Camera",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::Camera,
                "camera.properties"
            ),
            editor_property!(
                "factor",
                "Factor",
                EditorPropertyValueKind::Vec2,
                EditorPropertyEditorKind::Vec2,
                MetadataTraitKind::Renderable2D,
                "render2d.content"
            ),
        ],
        &[],
        TransformPolicy::None,
        BoundsPolicy::None,
        &[EditorControlKind::InspectorOnly],
        &[],
    )
}

#[derive(Default)]
pub struct CameraFollow2dComponentMetadataProvider;

impl ComponentMetadataProvider for CameraFollow2dComponentMetadataProvider {
    fn provider_id(&self) -> &'static str {
        "amigo.camera.camera-core.component-metadata.CameraFollow2D"
    }

    fn register_component_metadata(&self, registry: &mut ComponentRegistry) {
        registry
            .try_insert(camera_follow_2d_descriptor())
            .expect("duplicate CameraFollow2D component metadata");
    }
}

#[derive(Default)]
pub struct Parallax2dComponentMetadataProvider;

impl ComponentMetadataProvider for Parallax2dComponentMetadataProvider {
    fn provider_id(&self) -> &'static str {
        "amigo.camera.camera-core.component-metadata.Parallax2D"
    }

    fn register_component_metadata(&self, registry: &mut ComponentRegistry) {
        registry
            .try_insert(parallax_2d_descriptor())
            .expect("duplicate Parallax2D component metadata");
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use amigo_runtime::ServiceRegistry;
    use amigo_scene::{
        component_registry_with_providers, default_component_registry,
        register_component_metadata_provider, ComponentMetadataProviderRegistry,
    };

    #[test]
    fn provider_registers_descriptors() {
        let mut registry = ServiceRegistry::default();
        registry
            .register(ComponentMetadataProviderRegistry::default())
            .unwrap();

        register_component_metadata_provider(&registry, CameraFollow2dComponentMetadataProvider)
            .unwrap();
        register_component_metadata_provider(&registry, Parallax2dComponentMetadataProvider)
            .unwrap();

        let providers = registry
            .resolve::<ComponentMetadataProviderRegistry>()
            .expect("metadata provider registry should remain registered");
        assert_eq!(
            providers.provider_ids(),
            vec![
                "amigo.camera.camera-core.component-metadata.CameraFollow2D",
                "amigo.camera.camera-core.component-metadata.Parallax2D",
            ]
        );

        let component_registry = component_registry_with_providers(Some(providers.as_ref()));
        assert!(component_registry.descriptor("CameraFollow2D").is_some());
        assert!(default_component_registry()
            .descriptor("CameraFollow2D")
            .is_none());
        assert!(component_registry.descriptor("Parallax2D").is_some());
        assert!(default_component_registry()
            .descriptor("Parallax2D")
            .is_none());
    }
}
