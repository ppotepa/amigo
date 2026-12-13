use amigo_scene::{
    AssetDomain, BoundsPolicy, ComponentAssetRefDescriptor, ComponentDomain,
    ComponentMetadataProvider, ComponentRegistry, ComponentTypeDescriptor, EditorControlKind,
    EditorPatchOpKind, EditorPropertyAccess, EditorPropertyDescriptor, EditorPropertyEditorKind,
    EditorPropertyValueKind, EditorPropertyVisibility, MetadataTraitKind, TransformPolicy,
    entity_component_descriptor,
};

pub fn mesh_3d_descriptor() -> ComponentTypeDescriptor {
    entity_component_descriptor(
        "Mesh3D",
        "Mesh3D",
        "Mesh 3D",
        &[ComponentDomain::Render3D],
        &[
            MetadataTraitKind::Renderable3D,
            MetadataTraitKind::UsesTransform3D,
            MetadataTraitKind::HasAssetRefs,
            MetadataTraitKind::GenericEditable,
        ],
        &[EditorPropertyDescriptor {
            path: "mesh",
            label: "Mesh",
            value_kind: EditorPropertyValueKind::AssetRef,
            access: EditorPropertyAccess::Editable,
            editor: EditorPropertyEditorKind::AssetPicker,
            asset_domain: Some(AssetDomain::Mesh),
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
        }],
        &[ComponentAssetRefDescriptor {
            field_path: "mesh",
            domain: AssetDomain::Mesh,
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
pub struct Mesh3dComponentMetadataProvider;

impl ComponentMetadataProvider for Mesh3dComponentMetadataProvider {
    fn provider_id(&self) -> &'static str {
        "amigo.3d.mesh.component-metadata"
    }

    fn register_component_metadata(&self, registry: &mut ComponentRegistry) {
        registry
            .try_insert(mesh_3d_descriptor())
            .expect("duplicate Mesh3D component metadata");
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
    fn provider_registers_mesh_3d_descriptor() {
        let mut registry = ServiceRegistry::default();
        registry
            .register(ComponentMetadataProviderRegistry::default())
            .unwrap();

        register_component_metadata_provider(&registry, Mesh3dComponentMetadataProvider).unwrap();

        let providers = registry
            .resolve::<ComponentMetadataProviderRegistry>()
            .expect("metadata provider registry should remain registered");
        assert_eq!(
            providers.provider_ids(),
            vec!["amigo.3d.mesh.component-metadata"]
        );

        let component_registry = component_registry_with_providers(Some(providers.as_ref()));
        assert!(component_registry.descriptor("Mesh3D").is_some());
        assert!(default_component_registry().descriptor("Mesh3D").is_none());
    }
}
