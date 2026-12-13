use amigo_scene::{
    AssetDomain, BoundsPolicy, ComponentAssetRefDescriptor, ComponentDomain,
    ComponentMetadataProvider, ComponentRegistry, ComponentTypeDescriptor, EditorControlKind,
    EditorPatchOpKind, EditorPropertyAccess, EditorPropertyDescriptor, EditorPropertyEditorKind,
    EditorPropertyValueKind, EditorPropertyVisibility, MetadataTraitKind, TransformPolicy,
    editor_property, entity_component_descriptor,
};

macro_rules! vec3_property {
    ($path:literal, $label:literal, $trait_kind:expr, $group:literal) => {
        editor_property!(
            $path,
            $label,
            EditorPropertyValueKind::Vec3,
            EditorPropertyEditorKind::Vec3,
            $trait_kind,
            $group
        )
    };
}

macro_rules! number_property {
    ($path:literal, $label:literal, $trait_kind:expr, $group:literal) => {
        editor_property!(
            $path,
            $label,
            EditorPropertyValueKind::Number,
            EditorPropertyEditorKind::Number,
            $trait_kind,
            $group
        )
    };
}

macro_rules! bool_property {
    ($path:literal, $label:literal, $trait_kind:expr, $group:literal) => {
        editor_property!(
            $path,
            $label,
            EditorPropertyValueKind::Bool,
            EditorPropertyEditorKind::Checkbox,
            $trait_kind,
            $group
        )
    };
}

macro_rules! text_property {
    ($path:literal, $label:literal, $trait_kind:expr, $group:literal) => {
        editor_property!(
            $path,
            $label,
            EditorPropertyValueKind::String,
            EditorPropertyEditorKind::Text,
            $trait_kind,
            $group
        )
    };
}

macro_rules! asset_property {
    ($path:literal, $label:literal, $domain:expr, $group:literal) => {
        EditorPropertyDescriptor {
            path: $path,
            label: $label,
            value_kind: EditorPropertyValueKind::AssetRef,
            access: EditorPropertyAccess::Editable,
            editor: EditorPropertyEditorKind::AssetPicker,
            asset_domain: Some($domain),
            trait_kind: Some(MetadataTraitKind::HasAssetRefs),
            group: $group,
            patch_op: None,
            number_constraints: None,
            options: &[],
            visibility: EditorPropertyVisibility::Primary,
            order: 0,
            tags: &[],
            readonly_reason: None,
            binding_template: None,
        }
    };
}

const WORLD: MetadataTraitKind = MetadataTraitKind::Simulatable;
const BODY: MetadataTraitKind = MetadataTraitKind::Simulatable;
const BOUNDS: MetadataTraitKind = MetadataTraitKind::HasBounds3D;

pub fn physics_world_3d_descriptor() -> ComponentTypeDescriptor {
    entity_component_descriptor(
        "PhysicsWorld3D",
        "PhysicsWorld3D",
        "Physics World 3D",
        &[ComponentDomain::Physics3D],
        &[
            MetadataTraitKind::Simulatable,
            MetadataTraitKind::GenericEditable,
        ],
        &[
            vec3_property!("gravity", "Gravity", WORLD, "physics3.world"),
            number_property!("substeps", "Substeps", WORLD, "physics3.world"),
            number_property!(
                "solver_iterations",
                "Solver Iterations",
                WORLD,
                "physics3.world"
            ),
            number_property!("ccd_substeps", "CCD Substeps", WORLD, "physics3.world"),
        ],
        &[],
        TransformPolicy::None,
        BoundsPolicy::None,
        &[EditorControlKind::InspectorOnly],
        &[],
    )
}

pub fn rigid_body_3d_descriptor() -> ComponentTypeDescriptor {
    entity_component_descriptor(
        "RigidBody3D",
        "RigidBody3D",
        "Rigid Body 3D",
        &[ComponentDomain::Physics3D],
        &[
            MetadataTraitKind::Simulatable,
            MetadataTraitKind::UsesTransform3D,
            MetadataTraitKind::Selectable,
            MetadataTraitKind::HasEditorControls,
            MetadataTraitKind::GenericEditable,
        ],
        &[
            vec3_property!("velocity", "Velocity", BODY, "physics3.velocity"),
            vec3_property!(
                "angular_velocity",
                "Angular Velocity",
                BODY,
                "physics3.velocity"
            ),
            number_property!("mass", "Mass", BODY, "physics3.tuning"),
            number_property!("linear_damping", "Linear Damping", BODY, "physics3.tuning"),
            number_property!(
                "angular_damping",
                "Angular Damping",
                BODY,
                "physics3.tuning"
            ),
            number_property!("gravity_scale", "Gravity Scale", BODY, "physics3.tuning"),
            number_property!("restitution", "Restitution", BODY, "physics3.material"),
            number_property!("friction", "Friction", BODY, "physics3.material"),
            bool_property!(
                "ccd",
                "Continuous Collision Detection",
                BODY,
                "physics3.tuning"
            ),
        ],
        &[],
        TransformPolicy::UsesEntityTransform3,
        BoundsPolicy::None,
        &[EditorControlKind::Transform3D],
        &[EditorPatchOpKind::SetTransform3],
    )
}

pub fn box_collider_3d_descriptor() -> ComponentTypeDescriptor {
    entity_component_descriptor(
        "BoxCollider3D",
        "BoxCollider3D",
        "Box Collider 3D",
        &[ComponentDomain::Physics3D],
        &[
            MetadataTraitKind::UsesTransform3D,
            MetadataTraitKind::Selectable,
            MetadataTraitKind::HasBounds3D,
            MetadataTraitKind::HasEditorControls,
            MetadataTraitKind::GenericEditable,
        ],
        &[
            vec3_property!("size", "Size", BOUNDS, "bounds3.size"),
            vec3_property!("offset", "Offset", BOUNDS, "bounds3.offset"),
        ],
        &[],
        TransformPolicy::UsesEntityTransform3,
        BoundsPolicy::None,
        &[EditorControlKind::Transform3D],
        &[EditorPatchOpKind::SetTransform3],
    )
}

pub fn static_box_collider_3d_descriptor() -> ComponentTypeDescriptor {
    entity_component_descriptor(
        "StaticBoxCollider3D",
        "StaticBoxCollider3D",
        "Static Box Collider 3D",
        &[ComponentDomain::Physics3D],
        &[
            MetadataTraitKind::UsesTransform3D,
            MetadataTraitKind::Selectable,
            MetadataTraitKind::HasBounds3D,
            MetadataTraitKind::HasEditorControls,
            MetadataTraitKind::GenericEditable,
        ],
        &[
            vec3_property!("size", "Size", BOUNDS, "bounds3.size"),
            vec3_property!("offset", "Offset", BOUNDS, "bounds3.offset"),
            number_property!("friction", "Friction", BODY, "physics3.material"),
            number_property!("restitution", "Restitution", BODY, "physics3.material"),
        ],
        &[],
        TransformPolicy::UsesEntityTransform3,
        BoundsPolicy::None,
        &[EditorControlKind::Transform3D],
        &[EditorPatchOpKind::SetTransform3],
    )
}

pub fn physics_spawner_3d_descriptor() -> ComponentTypeDescriptor {
    entity_component_descriptor(
        "PhysicsSpawner3D",
        "PhysicsSpawner3D",
        "Physics Spawner 3D",
        &[ComponentDomain::Physics3D],
        &[
            MetadataTraitKind::Simulatable,
            MetadataTraitKind::HasAssetRefs,
            MetadataTraitKind::GenericEditable,
        ],
        &[
            text_property!("entity_prefix", "Entity Prefix", BODY, "spawner.identity"),
            asset_property!("mesh", "Mesh", AssetDomain::Mesh, "assetRefs.primary"),
            asset_property!(
                "material",
                "Material",
                AssetDomain::Material,
                "assetRefs.primary"
            ),
            text_property!("material_label", "Material Label", BODY, "spawner.identity"),
            number_property!(
                "interval_seconds",
                "Interval Seconds",
                BODY,
                "spawner.timing"
            ),
            number_property!("max_alive", "Max Alive", BODY, "spawner.timing"),
            vec3_property!("origin", "Origin", BODY, "spawner.placement"),
            vec3_property!("spawn_scale", "Spawn Scale", BODY, "spawner.placement"),
            vec3_property!("grid_spacing", "Grid Spacing", BODY, "spawner.placement"),
            vec3_property!(
                "spawn_position_jitter",
                "Spawn Position Jitter",
                BODY,
                "spawner.jitter"
            ),
            vec3_property!(
                "spawn_rotation_jitter",
                "Spawn Rotation Jitter",
                BODY,
                "spawner.jitter"
            ),
            vec3_property!(
                "initial_velocity",
                "Initial Velocity",
                BODY,
                "physics3.velocity"
            ),
            vec3_property!(
                "angular_velocity",
                "Angular Velocity",
                BODY,
                "physics3.velocity"
            ),
            vec3_property!(
                "initial_velocity_jitter",
                "Initial Velocity Jitter",
                BODY,
                "spawner.jitter"
            ),
            vec3_property!(
                "angular_velocity_jitter",
                "Angular Velocity Jitter",
                BODY,
                "spawner.jitter"
            ),
            number_property!("mass", "Mass", BODY, "physics3.tuning"),
            number_property!("linear_damping", "Linear Damping", BODY, "physics3.tuning"),
            number_property!(
                "angular_damping",
                "Angular Damping",
                BODY,
                "physics3.tuning"
            ),
            number_property!("gravity_scale", "Gravity Scale", BODY, "physics3.tuning"),
            number_property!("restitution", "Restitution", BODY, "physics3.material"),
            number_property!("friction", "Friction", BODY, "physics3.material"),
            bool_property!(
                "ccd",
                "Continuous Collision Detection",
                BODY,
                "physics3.tuning"
            ),
            vec3_property!("collider_size", "Collider Size", BOUNDS, "bounds3.size"),
            text_property!("counter_entity", "Counter Entity", BODY, "spawner.counter"),
            text_property!("counter_prefix", "Counter Prefix", BODY, "spawner.counter"),
            asset_property!(
                "counter_font",
                "Counter Font",
                AssetDomain::Font,
                "assetRefs.counter"
            ),
            number_property!("counter_size", "Counter Size", BODY, "spawner.counter"),
            vec3_property!(
                "counter_position",
                "Counter Position",
                BODY,
                "spawner.counter"
            ),
        ],
        &[
            ComponentAssetRefDescriptor {
                field_path: "mesh",
                domain: AssetDomain::Mesh,
                required: true,
                trait_kind: MetadataTraitKind::HasAssetRefs,
                group: "assetRefs.primary",
            },
            ComponentAssetRefDescriptor {
                field_path: "material",
                domain: AssetDomain::Material,
                required: true,
                trait_kind: MetadataTraitKind::HasAssetRefs,
                group: "assetRefs.primary",
            },
            ComponentAssetRefDescriptor {
                field_path: "counter_font",
                domain: AssetDomain::Font,
                required: false,
                trait_kind: MetadataTraitKind::HasAssetRefs,
                group: "assetRefs.counter",
            },
        ],
        TransformPolicy::None,
        BoundsPolicy::None,
        &[EditorControlKind::InspectorOnly],
        &[],
    )
}

macro_rules! metadata_provider {
    ($provider:ident, $descriptor:ident, $kind:literal) => {
        #[derive(Default)]
        pub struct $provider;

        impl ComponentMetadataProvider for $provider {
            fn provider_id(&self) -> &'static str {
                concat!("amigo.3d.physics.component-metadata.", $kind)
            }

            fn register_component_metadata(&self, registry: &mut ComponentRegistry) {
                registry.try_insert($descriptor()).expect(concat!(
                    "duplicate ",
                    $kind,
                    " component metadata"
                ));
            }
        }
    };
}

metadata_provider!(
    PhysicsWorld3dComponentMetadataProvider,
    physics_world_3d_descriptor,
    "PhysicsWorld3D"
);
metadata_provider!(
    RigidBody3dComponentMetadataProvider,
    rigid_body_3d_descriptor,
    "RigidBody3D"
);
metadata_provider!(
    BoxCollider3dComponentMetadataProvider,
    box_collider_3d_descriptor,
    "BoxCollider3D"
);
metadata_provider!(
    StaticBoxCollider3dComponentMetadataProvider,
    static_box_collider_3d_descriptor,
    "StaticBoxCollider3D"
);
metadata_provider!(
    PhysicsSpawner3dComponentMetadataProvider,
    physics_spawner_3d_descriptor,
    "PhysicsSpawner3D"
);

#[cfg(test)]
mod tests {
    use super::*;
    use amigo_runtime::ServiceRegistry;
    use amigo_scene::{
        ComponentMetadataProviderRegistry, component_registry_with_providers,
        default_component_registry, register_component_metadata_provider,
    };

    #[test]
    fn providers_register_physics_3d_descriptors() {
        let mut registry = ServiceRegistry::default();
        registry
            .register(ComponentMetadataProviderRegistry::default())
            .unwrap();

        register_component_metadata_provider(&registry, PhysicsWorld3dComponentMetadataProvider)
            .unwrap();
        register_component_metadata_provider(&registry, RigidBody3dComponentMetadataProvider)
            .unwrap();
        register_component_metadata_provider(&registry, BoxCollider3dComponentMetadataProvider)
            .unwrap();
        register_component_metadata_provider(
            &registry,
            StaticBoxCollider3dComponentMetadataProvider,
        )
        .unwrap();
        register_component_metadata_provider(&registry, PhysicsSpawner3dComponentMetadataProvider)
            .unwrap();

        let providers = registry
            .resolve::<ComponentMetadataProviderRegistry>()
            .expect("metadata provider registry should remain registered");
        assert_eq!(
            providers.provider_ids(),
            vec![
                "amigo.3d.physics.component-metadata.PhysicsWorld3D",
                "amigo.3d.physics.component-metadata.RigidBody3D",
                "amigo.3d.physics.component-metadata.BoxCollider3D",
                "amigo.3d.physics.component-metadata.StaticBoxCollider3D",
                "amigo.3d.physics.component-metadata.PhysicsSpawner3D",
            ]
        );

        let component_registry = component_registry_with_providers(Some(providers.as_ref()));
        for kind in [
            "PhysicsWorld3D",
            "RigidBody3D",
            "BoxCollider3D",
            "StaticBoxCollider3D",
            "PhysicsSpawner3D",
        ] {
            let descriptor = component_registry
                .descriptor(kind)
                .unwrap_or_else(|| panic!("{kind} descriptor should be registered"));
            assert!(
                descriptor.domains.contains(&ComponentDomain::Physics3D),
                "{kind} should belong to the Physics3D domain"
            );
            assert!(
                default_component_registry().descriptor(kind).is_none(),
                "{kind} should not be a built-in descriptor"
            );
        }
    }
}
