use amigo_scene::{
    BoundsPolicy, ComponentDomain, ComponentMetadataProvider, ComponentRegistry,
    ComponentTypeDescriptor, EditorControlKind, EditorPropertyEditorKind, EditorPropertyValueKind,
    MetadataTraitKind, TransformPolicy, editor_property, entity_component_descriptor,
};

pub fn behavior_descriptor() -> ComponentTypeDescriptor {
    entity_component_descriptor(
        "Behavior",
        "Behavior",
        "Behavior",
        &[ComponentDomain::Scripting, ComponentDomain::Data],
        &[
            MetadataTraitKind::UsesTransform2D,
            MetadataTraitKind::Selectable,
            MetadataTraitKind::Scriptable,
            MetadataTraitKind::EventSource,
            MetadataTraitKind::EventListener,
            MetadataTraitKind::InputBindable,
            MetadataTraitKind::HasAssetRefs,
            MetadataTraitKind::HasEditorControls,
            MetadataTraitKind::GenericEditable,
        ],
        &[
            editor_property!(
                "kind",
                "Kind",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::Scriptable,
                "script.conditions"
            ),
            editor_property!(
                "action",
                "Action",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::Scriptable,
                "script.conditions"
            ),
            editor_property!(
                "scene",
                "Scene",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::Scriptable,
                "script.conditions"
            ),
            editor_property!(
                "target",
                "Target",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::Scriptable,
                "script.conditions"
            ),
            editor_property!(
                "input",
                "Input",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::InputBindable,
                "input.selection"
            ),
            editor_property!(
                "source",
                "Source",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::Scriptable,
                "script.conditions"
            ),
            editor_property!(
                "emitter",
                "Emitter",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::EventSource,
                "events.source"
            ),
            editor_property!(ro "enabled_when", "Enabled When", MetadataTraitKind::Scriptable, "script.conditions"),
            editor_property!(ro "phases", "Phases", MetadataTraitKind::Scriptable, "script.conditions"),
            editor_property!(
                "up_action",
                "Up Action",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::InputBindable,
                "input.selection"
            ),
            editor_property!(
                "down_action",
                "Down Action",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::InputBindable,
                "input.selection"
            ),
            editor_property!(
                "confirm_action",
                "Confirm Action",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::InputBindable,
                "input.selection"
            ),
            editor_property!(ro "confirm_events", "Confirm Events", MetadataTraitKind::EventSource, "events.confirmation"),
            editor_property!(
                "index_state",
                "Index State",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::InputBindable,
                "input.selection"
            ),
            editor_property!(
                "item_count",
                "Item Count",
                EditorPropertyValueKind::Number,
                EditorPropertyEditorKind::Number,
                MetadataTraitKind::InputBindable,
                "input.selection"
            ),
            editor_property!(
                "cooldown",
                "Cooldown",
                EditorPropertyValueKind::Number,
                EditorPropertyEditorKind::Number,
                MetadataTraitKind::Scriptable,
                "script.timing"
            ),
            editor_property!(
                "cooldown_id",
                "Cooldown ID",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::Scriptable,
                "script.timing"
            ),
            editor_property!(
                "max_hold_seconds",
                "Max Hold Seconds",
                EditorPropertyValueKind::Number,
                EditorPropertyEditorKind::Number,
                MetadataTraitKind::Scriptable,
                "script.timing"
            ),
            editor_property!(
                "selected_color_prefix",
                "Selected Color Prefix",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::UiEditable,
                "ui.selection"
            ),
            editor_property!(
                "selected_color",
                "Selected Color",
                EditorPropertyValueKind::Color,
                EditorPropertyEditorKind::Color,
                MetadataTraitKind::UiEditable,
                "ui.selection"
            ),
            editor_property!(
                "unselected_color",
                "Unselected Color",
                EditorPropertyValueKind::Color,
                EditorPropertyEditorKind::Color,
                MetadataTraitKind::UiEditable,
                "ui.selection"
            ),
            editor_property!(
                "confirm_audio",
                "Confirm Audio",
                EditorPropertyValueKind::AssetRef,
                EditorPropertyEditorKind::AssetPicker,
                MetadataTraitKind::HasAssetRefs,
                "assetRefs.optional"
            ),
            editor_property!(
                "move_audio",
                "Move Audio",
                EditorPropertyValueKind::AssetRef,
                EditorPropertyEditorKind::AssetPicker,
                MetadataTraitKind::HasAssetRefs,
                "assetRefs.optional"
            ),
            editor_property!(
                "audio",
                "Audio",
                EditorPropertyValueKind::AssetRef,
                EditorPropertyEditorKind::AssetPicker,
                MetadataTraitKind::HasAssetRefs,
                "assetRefs.optional"
            ),
        ],
        &[],
        TransformPolicy::UsesEntityTransform2,
        BoundsPolicy::EntityTransformPoint,
        &[EditorControlKind::InspectorOnly],
        &[],
    )
}

#[derive(Default)]
pub struct BehaviorComponentMetadataProvider;

impl ComponentMetadataProvider for BehaviorComponentMetadataProvider {
    fn provider_id(&self) -> &'static str {
        "amigo.gameplay.behavior.component-metadata"
    }

    fn register_component_metadata(&self, registry: &mut ComponentRegistry) {
        registry
            .try_insert(behavior_descriptor())
            .expect("duplicate Behavior component metadata");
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

        register_component_metadata_provider(&registry, BehaviorComponentMetadataProvider).unwrap();

        let providers = registry
            .resolve::<ComponentMetadataProviderRegistry>()
            .expect("metadata provider registry should remain registered");
        assert_eq!(
            providers.provider_ids(),
            vec!["amigo.gameplay.behavior.component-metadata"]
        );

        let component_registry = component_registry_with_providers(Some(providers.as_ref()));
        assert!(component_registry.descriptor("Behavior").is_some());
        assert!(
            default_component_registry()
                .descriptor("Behavior")
                .is_none()
        );
    }
}
