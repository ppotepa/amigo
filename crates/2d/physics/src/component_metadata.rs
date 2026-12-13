use amigo_scene::{
    BoundsPolicy, ComponentDomain, ComponentMetadataProvider, ComponentRegistry,
    ComponentTypeDescriptor, EditorControlKind, EditorPatchOpKind, EditorPropertyEditorKind,
    EditorPropertyValueKind, MetadataTraitKind, TransformPolicy, editor_property,
    entity_component_descriptor,
};

pub fn trigger_2d_descriptor() -> ComponentTypeDescriptor {
    entity_component_descriptor(
        "Trigger2D",
        "Trigger2D",
        "Trigger 2D",
        &[ComponentDomain::Physics2D],
        &[
            MetadataTraitKind::Collidable2D,
            MetadataTraitKind::Trigger2D,
            MetadataTraitKind::EventSource,
            MetadataTraitKind::UsesTransform2D,
            MetadataTraitKind::Selectable,
            MetadataTraitKind::HasBounds2D,
            MetadataTraitKind::HasEditorControls,
            MetadataTraitKind::GenericEditable,
        ],
        &[
            editor_property!(
                "size",
                "Size",
                EditorPropertyValueKind::Vec2,
                EditorPropertyEditorKind::Vec2,
                MetadataTraitKind::HasBounds2D,
                "bounds2.size"
            ),
            editor_property!(
                "offset",
                "Offset",
                EditorPropertyValueKind::Vec2,
                EditorPropertyEditorKind::Vec2,
                MetadataTraitKind::HasBounds2D,
                "bounds2.offset"
            ),
            editor_property!(
                "layer",
                "Layer",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::Collidable2D,
                "collision.layer"
            ),
            editor_property!(ro "mask", "Mask", MetadataTraitKind::Collidable2D, "collision.mask"),
            editor_property!(
                "event",
                "Event",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::EventSource,
                "events.source"
            ),
        ],
        &[],
        TransformPolicy::UsesEntityTransform2,
        BoundsPolicy::DerivedFromCollider2D,
        &[EditorControlKind::Transform2D, EditorControlKind::Trigger2D],
        &[
            EditorPatchOpKind::SetTransform2,
            EditorPatchOpKind::SetColliderShape,
        ],
    )
}

pub fn aabb_collider_2d_descriptor() -> ComponentTypeDescriptor {
    entity_component_descriptor(
        "AabbCollider2D",
        "AabbCollider2D",
        "AABB Collider 2D",
        &[ComponentDomain::Physics2D],
        &[
            MetadataTraitKind::Collidable2D,
            MetadataTraitKind::UsesTransform2D,
            MetadataTraitKind::Selectable,
            MetadataTraitKind::HasBounds2D,
            MetadataTraitKind::HasEditorControls,
            MetadataTraitKind::GenericEditable,
        ],
        &[
            editor_property!(
                "size",
                "Size",
                EditorPropertyValueKind::Vec2,
                EditorPropertyEditorKind::Vec2,
                MetadataTraitKind::HasBounds2D,
                "bounds2.size"
            ),
            editor_property!(
                "offset",
                "Offset",
                EditorPropertyValueKind::Vec2,
                EditorPropertyEditorKind::Vec2,
                MetadataTraitKind::HasBounds2D,
                "bounds2.offset"
            ),
            editor_property!(
                "layer",
                "Layer",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::Collidable2D,
                "collision.layer"
            ),
            editor_property!(ro "mask", "Mask", MetadataTraitKind::Collidable2D, "collision.mask"),
        ],
        &[],
        TransformPolicy::UsesEntityTransform2,
        BoundsPolicy::DerivedFromCollider2D,
        &[
            EditorControlKind::Transform2D,
            EditorControlKind::Collider2D,
        ],
        &[
            EditorPatchOpKind::SetTransform2,
            EditorPatchOpKind::SetColliderShape,
        ],
    )
}

pub fn circle_collider_2d_descriptor() -> ComponentTypeDescriptor {
    entity_component_descriptor(
        "CircleCollider2D",
        "CircleCollider2D",
        "Circle Collider 2D",
        &[ComponentDomain::Physics2D],
        &[
            MetadataTraitKind::Collidable2D,
            MetadataTraitKind::UsesTransform2D,
            MetadataTraitKind::Selectable,
            MetadataTraitKind::HasBounds2D,
            MetadataTraitKind::HasEditorControls,
            MetadataTraitKind::GenericEditable,
        ],
        &[editor_property!(
            "radius",
            "Radius",
            EditorPropertyValueKind::Number,
            EditorPropertyEditorKind::Number,
            MetadataTraitKind::HasBounds2D,
            "bounds2.radius"
        )],
        &[],
        TransformPolicy::UsesEntityTransform2,
        BoundsPolicy::DerivedFromCollider2D,
        &[
            EditorControlKind::Transform2D,
            EditorControlKind::Collider2D,
        ],
        &[
            EditorPatchOpKind::SetTransform2,
            EditorPatchOpKind::SetColliderShape,
        ],
    )
}

pub fn static_collider_2d_descriptor() -> ComponentTypeDescriptor {
    entity_component_descriptor(
        "StaticCollider2D",
        "StaticCollider2D",
        "Static Collider 2D",
        &[ComponentDomain::Physics2D],
        &[
            MetadataTraitKind::Collidable2D,
            MetadataTraitKind::UsesTransform2D,
            MetadataTraitKind::Selectable,
            MetadataTraitKind::HasBounds2D,
            MetadataTraitKind::GenericEditable,
        ],
        &[
            editor_property!(
                "size",
                "Size",
                EditorPropertyValueKind::Vec2,
                EditorPropertyEditorKind::Vec2,
                MetadataTraitKind::HasBounds2D,
                "bounds2.size"
            ),
            editor_property!(
                "offset",
                "Offset",
                EditorPropertyValueKind::Vec2,
                EditorPropertyEditorKind::Vec2,
                MetadataTraitKind::HasBounds2D,
                "bounds2.offset"
            ),
            editor_property!(
                "layer",
                "Layer",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::Collidable2D,
                "collision.layer"
            ),
            editor_property!(ro "mask", "Mask", MetadataTraitKind::Collidable2D, "collision.mask"),
        ],
        &[],
        TransformPolicy::UsesEntityTransform2,
        BoundsPolicy::DerivedFromCollider2D,
        &[EditorControlKind::Collider2D],
        &[EditorPatchOpKind::SetColliderShape],
    )
}

pub fn kinematic_body_2d_descriptor() -> ComponentTypeDescriptor {
    entity_component_descriptor(
        "KinematicBody2D",
        "KinematicBody2D",
        "Kinematic Body 2D",
        &[ComponentDomain::Motion2D, ComponentDomain::Physics2D],
        &[
            MetadataTraitKind::Motion2D,
            MetadataTraitKind::Simulatable,
            MetadataTraitKind::GenericEditable,
        ],
        &[
            editor_property!(
                "velocity",
                "Velocity",
                EditorPropertyValueKind::Vec2,
                EditorPropertyEditorKind::Vec2,
                MetadataTraitKind::Motion2D,
                "motion2.velocity"
            ),
            editor_property!(
                "gravity_scale",
                "Gravity Scale",
                EditorPropertyValueKind::Number,
                EditorPropertyEditorKind::Number,
                MetadataTraitKind::Motion2D,
                "motion2.tuning"
            ),
            editor_property!(
                "terminal_velocity",
                "Terminal Velocity",
                EditorPropertyValueKind::Number,
                EditorPropertyEditorKind::Number,
                MetadataTraitKind::Motion2D,
                "motion2.tuning"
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
pub struct Trigger2dComponentMetadataProvider;

impl ComponentMetadataProvider for Trigger2dComponentMetadataProvider {
    fn provider_id(&self) -> &'static str {
        "amigo.2d.physics.component-metadata.Trigger2D"
    }

    fn register_component_metadata(&self, registry: &mut ComponentRegistry) {
        registry
            .try_insert(trigger_2d_descriptor())
            .expect("duplicate Trigger2D component metadata");
    }
}

#[derive(Default)]
pub struct AabbCollider2dComponentMetadataProvider;

impl ComponentMetadataProvider for AabbCollider2dComponentMetadataProvider {
    fn provider_id(&self) -> &'static str {
        "amigo.2d.physics.component-metadata.AabbCollider2D"
    }

    fn register_component_metadata(&self, registry: &mut ComponentRegistry) {
        registry
            .try_insert(aabb_collider_2d_descriptor())
            .expect("duplicate AabbCollider2D component metadata");
    }
}

#[derive(Default)]
pub struct CircleCollider2dComponentMetadataProvider;

impl ComponentMetadataProvider for CircleCollider2dComponentMetadataProvider {
    fn provider_id(&self) -> &'static str {
        "amigo.2d.physics.component-metadata.CircleCollider2D"
    }

    fn register_component_metadata(&self, registry: &mut ComponentRegistry) {
        registry
            .try_insert(circle_collider_2d_descriptor())
            .expect("duplicate CircleCollider2D component metadata");
    }
}

#[derive(Default)]
pub struct StaticCollider2dComponentMetadataProvider;

impl ComponentMetadataProvider for StaticCollider2dComponentMetadataProvider {
    fn provider_id(&self) -> &'static str {
        "amigo.2d.physics.component-metadata.StaticCollider2D"
    }

    fn register_component_metadata(&self, registry: &mut ComponentRegistry) {
        registry
            .try_insert(static_collider_2d_descriptor())
            .expect("duplicate StaticCollider2D component metadata");
    }
}

#[derive(Default)]
pub struct KinematicBody2dComponentMetadataProvider;

impl ComponentMetadataProvider for KinematicBody2dComponentMetadataProvider {
    fn provider_id(&self) -> &'static str {
        "amigo.2d.physics.component-metadata.KinematicBody2D"
    }

    fn register_component_metadata(&self, registry: &mut ComponentRegistry) {
        registry
            .try_insert(kinematic_body_2d_descriptor())
            .expect("duplicate KinematicBody2D component metadata");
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
    fn provider_registers_physics_2d_descriptors() {
        let mut registry = ServiceRegistry::default();
        registry
            .register(ComponentMetadataProviderRegistry::default())
            .unwrap();

        register_component_metadata_provider(&registry, Trigger2dComponentMetadataProvider)
            .unwrap();
        register_component_metadata_provider(&registry, AabbCollider2dComponentMetadataProvider)
            .unwrap();
        register_component_metadata_provider(&registry, CircleCollider2dComponentMetadataProvider)
            .unwrap();
        register_component_metadata_provider(&registry, StaticCollider2dComponentMetadataProvider)
            .unwrap();
        register_component_metadata_provider(&registry, KinematicBody2dComponentMetadataProvider)
            .unwrap();

        let providers = registry
            .resolve::<ComponentMetadataProviderRegistry>()
            .expect("metadata provider registry should remain registered");
        assert_eq!(
            providers.provider_ids(),
            vec![
                "amigo.2d.physics.component-metadata.Trigger2D",
                "amigo.2d.physics.component-metadata.AabbCollider2D",
                "amigo.2d.physics.component-metadata.CircleCollider2D",
                "amigo.2d.physics.component-metadata.StaticCollider2D",
                "amigo.2d.physics.component-metadata.KinematicBody2D",
            ]
        );

        let component_registry = component_registry_with_providers(Some(providers.as_ref()));
        assert!(component_registry.descriptor("Trigger2D").is_some());
        assert!(
            default_component_registry()
                .descriptor("Trigger2D")
                .is_none()
        );
        assert!(component_registry.descriptor("AabbCollider2D").is_some());
        assert!(
            default_component_registry()
                .descriptor("AabbCollider2D")
                .is_none()
        );
        assert!(component_registry.descriptor("CircleCollider2D").is_some());
        assert!(
            default_component_registry()
                .descriptor("CircleCollider2D")
                .is_none()
        );
        assert!(component_registry.descriptor("StaticCollider2D").is_some());
        assert!(
            default_component_registry()
                .descriptor("StaticCollider2D")
                .is_none()
        );
        assert!(component_registry.descriptor("KinematicBody2D").is_some());
        assert!(
            default_component_registry()
                .descriptor("KinematicBody2D")
                .is_none()
        );
    }
}
