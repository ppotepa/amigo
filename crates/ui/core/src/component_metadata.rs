use amigo_scene::{
    BoundsPolicy, ComponentDomain, ComponentMetadataProvider, ComponentRegistry,
    ComponentTypeDescriptor, EditorControlKind, EditorPropertyEditorKind, EditorPropertyValueKind,
    MetadataTraitKind, TransformPolicy, editor_property, entity_component_descriptor,
};

pub fn ui_document_descriptor() -> ComponentTypeDescriptor {
    entity_component_descriptor(
        "UiDocument",
        "UiDocument",
        "UI Document",
        &[ComponentDomain::UI],
        &[
            MetadataTraitKind::UiEditable,
            MetadataTraitKind::HasUiTree,
            MetadataTraitKind::GenericEditable,
        ],
        &[
            editor_property!(
                "target",
                "Target",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::UiEditable,
                "ui.identity"
            ),
            editor_property!(ro "root", "Root", MetadataTraitKind::HasUiTree, "ui.tree"),
        ],
        &[],
        TransformPolicy::None,
        BoundsPolicy::None,
        &[EditorControlKind::InspectorOnly],
        &[],
    )
}

pub fn ui_model_bindings_descriptor() -> ComponentTypeDescriptor {
    entity_component_descriptor(
        "UiModelBindings",
        "UiModelBindings",
        "UI Model Bindings",
        &[ComponentDomain::UI],
        &[
            MetadataTraitKind::UiEditable,
            MetadataTraitKind::DataBindable,
            MetadataTraitKind::GenericEditable,
        ],
        &[
            editor_property!(ro "bindings", "Bindings", MetadataTraitKind::DataBindable, "ui.bindings"),
        ],
        &[],
        TransformPolicy::None,
        BoundsPolicy::None,
        &[EditorControlKind::InspectorOnly],
        &[],
    )
}

pub fn ui_theme_set_descriptor() -> ComponentTypeDescriptor {
    entity_component_descriptor(
        "UiThemeSet",
        "UiThemeSet",
        "UI Theme Set",
        &[ComponentDomain::UI],
        &[
            MetadataTraitKind::UiEditable,
            MetadataTraitKind::HasAssetRefs,
            MetadataTraitKind::GenericEditable,
        ],
        &[
            editor_property!(
                "active",
                "Active Theme",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::UiEditable,
                "ui.theme"
            ),
            editor_property!(ro "themes", "Themes", MetadataTraitKind::HasAssetRefs, "assetRefs.optional"),
        ],
        &[],
        TransformPolicy::None,
        BoundsPolicy::None,
        &[EditorControlKind::InspectorOnly],
        &[],
    )
}

#[derive(Default)]
pub struct UiDocumentComponentMetadataProvider;

impl ComponentMetadataProvider for UiDocumentComponentMetadataProvider {
    fn provider_id(&self) -> &'static str {
        "amigo.ui.core.component-metadata.ui-document"
    }

    fn register_component_metadata(&self, registry: &mut ComponentRegistry) {
        registry
            .try_insert(ui_document_descriptor())
            .expect("duplicate UiDocument component metadata");
    }
}

#[derive(Default)]
pub struct UiModelBindingsComponentMetadataProvider;

impl ComponentMetadataProvider for UiModelBindingsComponentMetadataProvider {
    fn provider_id(&self) -> &'static str {
        "amigo.ui.core.component-metadata.ui-model-bindings"
    }

    fn register_component_metadata(&self, registry: &mut ComponentRegistry) {
        registry
            .try_insert(ui_model_bindings_descriptor())
            .expect("duplicate UiModelBindings component metadata");
    }
}

#[derive(Default)]
pub struct UiThemeSetComponentMetadataProvider;

impl ComponentMetadataProvider for UiThemeSetComponentMetadataProvider {
    fn provider_id(&self) -> &'static str {
        "amigo.ui.core.component-metadata.ui-theme-set"
    }

    fn register_component_metadata(&self, registry: &mut ComponentRegistry) {
        registry
            .try_insert(ui_theme_set_descriptor())
            .expect("duplicate UiThemeSet component metadata");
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
    fn provider_registers_ui_descriptors() {
        let mut registry = ServiceRegistry::default();
        registry
            .register(ComponentMetadataProviderRegistry::default())
            .unwrap();

        register_component_metadata_provider(&registry, UiDocumentComponentMetadataProvider)
            .unwrap();
        register_component_metadata_provider(&registry, UiModelBindingsComponentMetadataProvider)
            .unwrap();
        register_component_metadata_provider(&registry, UiThemeSetComponentMetadataProvider)
            .unwrap();

        let providers = registry
            .resolve::<ComponentMetadataProviderRegistry>()
            .expect("metadata provider registry should remain registered");
        assert_eq!(
            providers.provider_ids(),
            vec![
                "amigo.ui.core.component-metadata.ui-document",
                "amigo.ui.core.component-metadata.ui-model-bindings",
                "amigo.ui.core.component-metadata.ui-theme-set",
            ]
        );

        let component_registry = component_registry_with_providers(Some(providers.as_ref()));
        assert!(component_registry.descriptor("UiDocument").is_some());
        assert!(
            default_component_registry()
                .descriptor("UiDocument")
                .is_none()
        );
        assert!(component_registry.descriptor("UiModelBindings").is_some());
        assert!(
            default_component_registry()
                .descriptor("UiModelBindings")
                .is_none()
        );
        assert!(component_registry.descriptor("UiThemeSet").is_some());
        assert!(
            default_component_registry()
                .descriptor("UiThemeSet")
                .is_none()
        );
    }
}
