use amigo_scene::{
    BoundsPolicy, ComponentDomain, ComponentMetadataProvider, ComponentRegistry,
    ComponentTypeDescriptor, EditorControlKind, EditorPropertyEditorKind, EditorPropertyValueKind,
    MetadataTraitKind, SCENE_OWNER_SCOPES, TransformPolicy, editor_property,
    entity_component_descriptor,
};

pub fn input_action_map_descriptor() -> ComponentTypeDescriptor {
    let mut descriptor = entity_component_descriptor(
        "InputActionMap",
        "InputActionMap",
        "Input Action Map",
        &[ComponentDomain::Data],
        &[
            MetadataTraitKind::InputBindable,
            MetadataTraitKind::GenericEditable,
        ],
        &[
            editor_property!(
                "id",
                "Map ID",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::InputBindable,
                "input.identity"
            ),
            editor_property!(
                "active",
                "Active",
                EditorPropertyValueKind::Bool,
                EditorPropertyEditorKind::Checkbox,
                MetadataTraitKind::InputBindable,
                "input.state"
            ),
            editor_property!(ro "actions", "Actions", MetadataTraitKind::InputBindable, "input.selection"),
        ],
        &[],
        TransformPolicy::None,
        BoundsPolicy::None,
        &[EditorControlKind::InspectorOnly],
        &[],
    );
    descriptor.owner_scopes = SCENE_OWNER_SCOPES;
    descriptor.default_yaml = Some(
        "type: InputActionMap
id: input_map
active: true",
    );
    descriptor
}

#[derive(Default)]
pub struct InputActionMapComponentMetadataProvider;

impl ComponentMetadataProvider for InputActionMapComponentMetadataProvider {
    fn provider_id(&self) -> &'static str {
        "amigo.engine.input-actions.component-metadata"
    }

    fn register_component_metadata(&self, registry: &mut ComponentRegistry) {
        registry
            .try_insert(input_action_map_descriptor())
            .expect("duplicate InputActionMap component metadata");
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

        register_component_metadata_provider(&registry, InputActionMapComponentMetadataProvider)
            .unwrap();

        let providers = registry
            .resolve::<ComponentMetadataProviderRegistry>()
            .expect("metadata provider registry should remain registered");
        assert_eq!(
            providers.provider_ids(),
            vec!["amigo.engine.input-actions.component-metadata"]
        );

        let component_registry = component_registry_with_providers(Some(providers.as_ref()));
        assert!(component_registry.descriptor("InputActionMap").is_some());
        assert!(
            default_component_registry()
                .descriptor("InputActionMap")
                .is_none()
        );
        assert_eq!(
            input_action_map_descriptor().owner_scopes,
            amigo_scene::SCENE_OWNER_SCOPES
        );
    }
}
