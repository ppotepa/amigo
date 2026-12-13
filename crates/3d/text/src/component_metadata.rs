use amigo_scene::{
    AssetDomain, BoundsPolicy, ComponentAssetRefDescriptor, ComponentDomain,
    ComponentMetadataProvider, ComponentRegistry, ComponentTypeDescriptor, EditorControlKind,
    EditorPatchOpKind, EditorPropertyAccess, EditorPropertyDescriptor, EditorPropertyEditorKind,
    EditorPropertyValueKind, EditorPropertyVisibility, MetadataTraitKind, TransformPolicy,
    editor_property, entity_component_descriptor,
};

pub fn text_3d_descriptor() -> ComponentTypeDescriptor {
    entity_component_descriptor(
        "Text3D",
        "Text3D",
        "Text 3D",
        &[ComponentDomain::Render3D],
        &[
            MetadataTraitKind::Renderable3D,
            MetadataTraitKind::UsesTransform3D,
            MetadataTraitKind::HasAssetRefs,
            MetadataTraitKind::GenericEditable,
        ],
        &[
            editor_property!(
                "content",
                "Content",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::Renderable3D,
                "render3d.content"
            ),
            EditorPropertyDescriptor {
                path: "font",
                label: "Font",
                value_kind: EditorPropertyValueKind::AssetRef,
                access: EditorPropertyAccess::Editable,
                editor: EditorPropertyEditorKind::AssetPicker,
                asset_domain: Some(AssetDomain::Font),
                trait_kind: Some(MetadataTraitKind::HasAssetRefs),
                group: "assetRefs.primary",
                patch_op: None,
                number_constraints: None,
                options: &[],
                visibility: EditorPropertyVisibility::Primary,
                order: 0,
                tags: &[],
                readonly_reason: None,
                binding_template: None,
            },
            editor_property!(
                "size",
                "Size",
                EditorPropertyValueKind::Number,
                EditorPropertyEditorKind::Number,
                MetadataTraitKind::Renderable3D,
                "render3d.content"
            ),
        ],
        &[ComponentAssetRefDescriptor {
            field_path: "font",
            domain: AssetDomain::Font,
            required: true,
            trait_kind: MetadataTraitKind::HasAssetRefs,
            group: "assetRefs.primary",
        }],
        TransformPolicy::UsesEntityTransform3,
        BoundsPolicy::None,
        &[EditorControlKind::Transform3D],
        &[EditorPatchOpKind::SetTransform3],
    )
}

#[derive(Default)]
pub struct Text3dComponentMetadataProvider;

impl ComponentMetadataProvider for Text3dComponentMetadataProvider {
    fn provider_id(&self) -> &'static str {
        "amigo.3d.text.component-metadata"
    }

    fn register_component_metadata(&self, registry: &mut ComponentRegistry) {
        registry
            .try_insert(text_3d_descriptor())
            .expect("duplicate Text3D component metadata");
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
    fn provider_registers_text_3d_descriptor() {
        let mut registry = ServiceRegistry::default();
        registry
            .register(ComponentMetadataProviderRegistry::default())
            .unwrap();

        register_component_metadata_provider(&registry, Text3dComponentMetadataProvider).unwrap();

        let providers = registry
            .resolve::<ComponentMetadataProviderRegistry>()
            .expect("metadata provider registry should remain registered");
        assert_eq!(
            providers.provider_ids(),
            vec!["amigo.3d.text.component-metadata"]
        );

        let component_registry = component_registry_with_providers(Some(providers.as_ref()));
        assert!(component_registry.descriptor("Text3D").is_some());
        assert!(default_component_registry().descriptor("Text3D").is_none());
    }
}
