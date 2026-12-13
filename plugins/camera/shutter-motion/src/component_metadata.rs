use amigo_scene::{
    editor_property, entity_component_descriptor, BoundsPolicy, ComponentDomain,
    ComponentMetadataProvider, ComponentRegistry, ComponentTypeDescriptor, EditorControlKind,
    EditorPropertyEditorKind, EditorPropertyValueKind, MetadataTraitKind, TransformPolicy,
};

pub fn velocity_2d_descriptor() -> ComponentTypeDescriptor {
    entity_component_descriptor(
        "Velocity2D",
        "Velocity2D",
        "Velocity 2D",
        &[ComponentDomain::Motion2D],
        &[
            MetadataTraitKind::Motion2D,
            MetadataTraitKind::Simulatable,
            MetadataTraitKind::GenericEditable,
        ],
        &[editor_property!(
            "velocity",
            "Velocity",
            EditorPropertyValueKind::Vec2,
            EditorPropertyEditorKind::Vec2,
            MetadataTraitKind::Motion2D,
            "motion2.velocity"
        )],
        &[],
        TransformPolicy::None,
        BoundsPolicy::None,
        &[EditorControlKind::InspectorOnly],
        &[],
    )
}

pub fn motion_controller_2d_descriptor() -> ComponentTypeDescriptor {
    entity_component_descriptor(
        "MotionController2D",
        "MotionController2D",
        "Motion Controller 2D",
        &[ComponentDomain::Motion2D],
        &[
            MetadataTraitKind::Motion2D,
            MetadataTraitKind::InputBindable,
            MetadataTraitKind::Simulatable,
            MetadataTraitKind::GenericEditable,
        ],
        &[
            editor_property!(
                "max_speed",
                "Max Speed",
                EditorPropertyValueKind::Number,
                EditorPropertyEditorKind::Number,
                MetadataTraitKind::Motion2D,
                "motion2.tuning"
            ),
            editor_property!(
                "acceleration",
                "Acceleration",
                EditorPropertyValueKind::Number,
                EditorPropertyEditorKind::Number,
                MetadataTraitKind::Motion2D,
                "motion2.tuning"
            ),
            editor_property!(
                "air_acceleration",
                "Air Acceleration",
                EditorPropertyValueKind::Number,
                EditorPropertyEditorKind::Number,
                MetadataTraitKind::Motion2D,
                "motion2.tuning"
            ),
            editor_property!(
                "deceleration",
                "Deceleration",
                EditorPropertyValueKind::Number,
                EditorPropertyEditorKind::Number,
                MetadataTraitKind::Motion2D,
                "motion2.tuning"
            ),
            editor_property!(
                "gravity",
                "Gravity",
                EditorPropertyValueKind::Number,
                EditorPropertyEditorKind::Number,
                MetadataTraitKind::Motion2D,
                "motion2.tuning"
            ),
            editor_property!(
                "jump_velocity",
                "Jump Velocity",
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

pub fn projectile_emitter_2d_descriptor() -> ComponentTypeDescriptor {
    entity_component_descriptor(
        "ProjectileEmitter2D",
        "ProjectileEmitter2D",
        "Projectile Emitter 2D",
        &[ComponentDomain::Motion2D, ComponentDomain::Data],
        &[
            MetadataTraitKind::EventSource,
            MetadataTraitKind::Motion2D,
            MetadataTraitKind::Poolable,
            MetadataTraitKind::GenericEditable,
        ],
        &[
            editor_property!(
                "pool",
                "Pool",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::Poolable,
                "pool.properties"
            ),
            editor_property!(
                "speed",
                "Speed",
                EditorPropertyValueKind::Number,
                EditorPropertyEditorKind::Number,
                MetadataTraitKind::Motion2D,
                "motion2.tuning"
            ),
            editor_property!(
                "spawn_offset",
                "Spawn Offset",
                EditorPropertyValueKind::Vec2,
                EditorPropertyEditorKind::Vec2,
                MetadataTraitKind::Motion2D,
                "motion2.tuning"
            ),
            editor_property!(
                "inherit_velocity_scale",
                "Inherit Velocity Scale",
                EditorPropertyValueKind::Number,
                EditorPropertyEditorKind::Number,
                MetadataTraitKind::Motion2D,
                "motion2.tuning"
            ),
        ],
        &[],
        TransformPolicy::UsesEntityTransform2,
        BoundsPolicy::EntityTransformPoint,
        &[EditorControlKind::InspectorOnly],
        &[],
    )
}

pub fn freeflight_motion_2d_descriptor() -> ComponentTypeDescriptor {
    entity_component_descriptor(
        "FreeflightMotion2D",
        "FreeflightMotion2D",
        "Freeflight Motion 2D",
        &[ComponentDomain::Motion2D],
        &[
            MetadataTraitKind::Motion2D,
            MetadataTraitKind::InputBindable,
            MetadataTraitKind::Simulatable,
            MetadataTraitKind::GenericEditable,
        ],
        &[
            editor_property!(
                "thrust_acceleration",
                "Thrust Acceleration",
                EditorPropertyValueKind::Number,
                EditorPropertyEditorKind::Number,
                MetadataTraitKind::Motion2D,
                "motion2.tuning"
            ),
            editor_property!(
                "turn_acceleration",
                "Turn Acceleration",
                EditorPropertyValueKind::Number,
                EditorPropertyEditorKind::Number,
                MetadataTraitKind::Motion2D,
                "motion2.tuning"
            ),
            editor_property!(
                "max_speed",
                "Max Speed",
                EditorPropertyValueKind::Number,
                EditorPropertyEditorKind::Number,
                MetadataTraitKind::Motion2D,
                "motion2.tuning"
            ),
            editor_property!(
                "reverse_acceleration",
                "Reverse Acceleration",
                EditorPropertyValueKind::Number,
                EditorPropertyEditorKind::Number,
                MetadataTraitKind::Motion2D,
                "motion2.tuning"
            ),
            editor_property!(
                "strafe_acceleration",
                "Strafe Acceleration",
                EditorPropertyValueKind::Number,
                EditorPropertyEditorKind::Number,
                MetadataTraitKind::Motion2D,
                "motion2.tuning"
            ),
            editor_property!(
                "linear_damping",
                "Linear Damping",
                EditorPropertyValueKind::Number,
                EditorPropertyEditorKind::Number,
                MetadataTraitKind::Motion2D,
                "motion2.tuning"
            ),
            editor_property!(
                "max_angular_speed",
                "Max Angular Speed",
                EditorPropertyValueKind::Number,
                EditorPropertyEditorKind::Number,
                MetadataTraitKind::Motion2D,
                "motion2.tuning"
            ),
            editor_property!(
                "turn_damping",
                "Turn Damping",
                EditorPropertyValueKind::Number,
                EditorPropertyEditorKind::Number,
                MetadataTraitKind::Motion2D,
                "motion2.tuning"
            ),
            editor_property!(ro "thrust_response_curve", "Thrust Response Curve", MetadataTraitKind::Motion2D, "motion2.tuning"),
            editor_property!(ro "reverse_response_curve", "Reverse Response Curve", MetadataTraitKind::Motion2D, "motion2.tuning"),
            editor_property!(ro "strafe_response_curve", "Strafe Response Curve", MetadataTraitKind::Motion2D, "motion2.tuning"),
            editor_property!(ro "turn_response_curve", "Turn Response Curve", MetadataTraitKind::Motion2D, "motion2.tuning"),
        ],
        &[],
        TransformPolicy::None,
        BoundsPolicy::None,
        &[EditorControlKind::InspectorOnly],
        &[],
    )
}

pub fn bounds_2d_descriptor() -> ComponentTypeDescriptor {
    entity_component_descriptor(
        "Bounds2D",
        "Bounds2D",
        "Bounds 2D",
        &[ComponentDomain::EditorOnly],
        &[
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
        ],
        &[],
        TransformPolicy::None,
        BoundsPolicy::ComponentBounds2D { field: "size" },
        &[EditorControlKind::Rect2D],
        &[],
    )
}

#[derive(Default)]
pub struct Velocity2dComponentMetadataProvider;

impl ComponentMetadataProvider for Velocity2dComponentMetadataProvider {
    fn provider_id(&self) -> &'static str {
        "amigo.camera.shutter-motion.component-metadata.Velocity2D"
    }

    fn register_component_metadata(&self, registry: &mut ComponentRegistry) {
        registry
            .try_insert(velocity_2d_descriptor())
            .expect("duplicate Velocity2D component metadata");
    }
}

#[derive(Default)]
pub struct MotionController2dComponentMetadataProvider;

impl ComponentMetadataProvider for MotionController2dComponentMetadataProvider {
    fn provider_id(&self) -> &'static str {
        "amigo.camera.shutter-motion.component-metadata.MotionController2D"
    }

    fn register_component_metadata(&self, registry: &mut ComponentRegistry) {
        registry
            .try_insert(motion_controller_2d_descriptor())
            .expect("duplicate MotionController2D component metadata");
    }
}

#[derive(Default)]
pub struct ProjectileEmitter2dComponentMetadataProvider;

impl ComponentMetadataProvider for ProjectileEmitter2dComponentMetadataProvider {
    fn provider_id(&self) -> &'static str {
        "amigo.camera.shutter-motion.component-metadata.ProjectileEmitter2D"
    }

    fn register_component_metadata(&self, registry: &mut ComponentRegistry) {
        registry
            .try_insert(projectile_emitter_2d_descriptor())
            .expect("duplicate ProjectileEmitter2D component metadata");
    }
}

#[derive(Default)]
pub struct FreeflightMotion2dComponentMetadataProvider;

impl ComponentMetadataProvider for FreeflightMotion2dComponentMetadataProvider {
    fn provider_id(&self) -> &'static str {
        "amigo.camera.shutter-motion.component-metadata.FreeflightMotion2D"
    }

    fn register_component_metadata(&self, registry: &mut ComponentRegistry) {
        registry
            .try_insert(freeflight_motion_2d_descriptor())
            .expect("duplicate FreeflightMotion2D component metadata");
    }
}

#[derive(Default)]
pub struct Bounds2dComponentMetadataProvider;

impl ComponentMetadataProvider for Bounds2dComponentMetadataProvider {
    fn provider_id(&self) -> &'static str {
        "amigo.camera.shutter-motion.component-metadata.Bounds2D"
    }

    fn register_component_metadata(&self, registry: &mut ComponentRegistry) {
        registry
            .try_insert(bounds_2d_descriptor())
            .expect("duplicate Bounds2D component metadata");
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
    fn bounds_2d_uses_descriptor_policy_without_component_exception() {
        let descriptor = bounds_2d_descriptor();
        assert!(matches!(
            descriptor.bounds_policy,
            BoundsPolicy::ComponentBounds2D { field: "size" }
        ));
    }

    #[test]
    fn provider_registers_descriptors() {
        let mut registry = ServiceRegistry::default();
        registry
            .register(ComponentMetadataProviderRegistry::default())
            .unwrap();

        register_component_metadata_provider(&registry, Velocity2dComponentMetadataProvider)
            .unwrap();
        register_component_metadata_provider(
            &registry,
            MotionController2dComponentMetadataProvider,
        )
        .unwrap();
        register_component_metadata_provider(
            &registry,
            ProjectileEmitter2dComponentMetadataProvider,
        )
        .unwrap();
        register_component_metadata_provider(
            &registry,
            FreeflightMotion2dComponentMetadataProvider,
        )
        .unwrap();
        register_component_metadata_provider(&registry, Bounds2dComponentMetadataProvider).unwrap();

        let providers = registry
            .resolve::<ComponentMetadataProviderRegistry>()
            .expect("metadata provider registry should remain registered");
        assert_eq!(
            providers.provider_ids(),
            vec![
                "amigo.camera.shutter-motion.component-metadata.Velocity2D",
                "amigo.camera.shutter-motion.component-metadata.MotionController2D",
                "amigo.camera.shutter-motion.component-metadata.ProjectileEmitter2D",
                "amigo.camera.shutter-motion.component-metadata.FreeflightMotion2D",
                "amigo.camera.shutter-motion.component-metadata.Bounds2D",
            ]
        );

        let component_registry = component_registry_with_providers(Some(providers.as_ref()));
        assert!(component_registry.descriptor("Velocity2D").is_some());
        assert!(default_component_registry()
            .descriptor("Velocity2D")
            .is_none());
        assert!(component_registry
            .descriptor("MotionController2D")
            .is_some());
        assert!(default_component_registry()
            .descriptor("MotionController2D")
            .is_none());
        assert!(component_registry
            .descriptor("ProjectileEmitter2D")
            .is_some());
        assert!(default_component_registry()
            .descriptor("ProjectileEmitter2D")
            .is_none());
        assert!(component_registry
            .descriptor("FreeflightMotion2D")
            .is_some());
        assert!(default_component_registry()
            .descriptor("FreeflightMotion2D")
            .is_none());
        assert!(component_registry.descriptor("Bounds2D").is_some());
        assert!(default_component_registry()
            .descriptor("Bounds2D")
            .is_none());
    }
}
