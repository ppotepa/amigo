use amigo_scene::{
    ComponentMetadataProvider, ComponentRegistry, ComponentTypeDescriptor,
    EditorPropertyEditorKind, EditorPropertyValueKind, MetadataTraitKind, SCENE_OWNER_SCOPES,
    editor_property, entity_data_descriptor,
};

pub fn event_pipeline_descriptor() -> ComponentTypeDescriptor {
    let mut descriptor = entity_data_descriptor(
        "EventPipeline",
        "EventPipeline",
        "Event Pipeline",
        &[
            MetadataTraitKind::EventSource,
            MetadataTraitKind::EventListener,
            MetadataTraitKind::SceneTransitionSource,
            MetadataTraitKind::GenericEditable,
        ],
        &[
            editor_property!(
                "id",
                "ID",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::EventSource,
                "script.conditions"
            ),
            editor_property!(
                "topic",
                "Topic",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::EventListener,
                "script.conditions"
            ),
            editor_property!(ro "steps", "Steps", MetadataTraitKind::SceneTransitionSource, "script.conditions"),
        ],
    );
    descriptor.owner_scopes = SCENE_OWNER_SCOPES;
    descriptor.default_yaml = Some(
        "type: EventPipeline
id: pipeline
topic: scene.transition",
    );
    descriptor
}

#[derive(Default)]
pub struct EventPipelineComponentMetadataProvider;

impl ComponentMetadataProvider for EventPipelineComponentMetadataProvider {
    fn provider_id(&self) -> &'static str {
        "amigo.engine.event-pipeline.component-metadata"
    }

    fn register_component_metadata(&self, registry: &mut ComponentRegistry) {
        registry
            .try_insert(event_pipeline_descriptor())
            .expect("duplicate EventPipeline component metadata");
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

        register_component_metadata_provider(&registry, EventPipelineComponentMetadataProvider)
            .unwrap();

        let providers = registry
            .resolve::<ComponentMetadataProviderRegistry>()
            .expect("metadata provider registry should remain registered");
        assert_eq!(
            providers.provider_ids(),
            vec!["amigo.engine.event-pipeline.component-metadata"]
        );

        let component_registry = component_registry_with_providers(Some(providers.as_ref()));
        assert!(component_registry.descriptor("EventPipeline").is_some());
        assert!(
            default_component_registry()
                .descriptor("EventPipeline")
                .is_none()
        );
        assert_eq!(
            event_pipeline_descriptor().owner_scopes,
            amigo_scene::SCENE_OWNER_SCOPES
        );
    }
}
