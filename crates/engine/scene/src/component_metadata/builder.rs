use crate::{
    BoundsPolicy, ComponentAssetRefDescriptor, ComponentDomain, ComponentTypeDescriptor,
    ENTITY_OWNER_SCOPES, EditorControlKind, EditorPatchOpKind, EditorPropertyDescriptor,
    MetadataTraitKind, TransformPolicy,
};

#[macro_export]
macro_rules! editor_property {
    ($path:literal, $label:literal, $kind:expr, $editor:expr, $trait_kind:expr, $group:literal) => {
        $crate::EditorPropertyDescriptor {
            path: $path,
            label: $label,
            value_kind: $kind,
            access: $crate::EditorPropertyAccess::Editable,
            editor: $editor,
            asset_domain: None,
            trait_kind: Some($trait_kind),
            group: $group,
            patch_op: None,
            number_constraints: None,
            options: &[],
            visibility: $crate::EditorPropertyVisibility::Advanced,
            order: 0,
            tags: &["Unsupported"],
            readonly_reason: Some("No live runtime binding yet"),
            binding_template: None,
        }
    };
    (live $path:literal, $label:literal, $kind:expr, $editor:expr, $trait_kind:expr, $group:literal, $binding:expr) => {
        $crate::EditorPropertyDescriptor {
            path: $path,
            label: $label,
            value_kind: $kind,
            access: $crate::EditorPropertyAccess::Editable,
            editor: $editor,
            asset_domain: None,
            trait_kind: Some($trait_kind),
            group: $group,
            patch_op: None,
            number_constraints: None,
            options: &[],
            visibility: $crate::EditorPropertyVisibility::Advanced,
            order: 0,
            tags: &["Live"],
            readonly_reason: None,
            binding_template: Some($binding),
        }
    };
    (num $path:literal, $label:literal, $kind:expr, $editor:expr, $trait_kind:expr, $group:literal, $constraints:expr) => {
        $crate::EditorPropertyDescriptor {
            path: $path,
            label: $label,
            value_kind: $kind,
            access: $crate::EditorPropertyAccess::Editable,
            editor: $editor,
            asset_domain: None,
            trait_kind: Some($trait_kind),
            group: $group,
            patch_op: None,
            number_constraints: Some($constraints),
            options: &[],
            visibility: $crate::EditorPropertyVisibility::Primary,
            order: 0,
            tags: &["Unsupported"],
            readonly_reason: Some("No live runtime binding yet"),
            binding_template: None,
        }
    };
    (live num $path:literal, $label:literal, $kind:expr, $editor:expr, $trait_kind:expr, $group:literal, $constraints:expr, $binding:expr) => {
        $crate::EditorPropertyDescriptor {
            path: $path,
            label: $label,
            value_kind: $kind,
            access: $crate::EditorPropertyAccess::Editable,
            editor: $editor,
            asset_domain: None,
            trait_kind: Some($trait_kind),
            group: $group,
            patch_op: None,
            number_constraints: Some($constraints),
            options: &[],
            visibility: $crate::EditorPropertyVisibility::Primary,
            order: 0,
            tags: &["Live"],
            readonly_reason: None,
            binding_template: Some($binding),
        }
    };
    (ro $path:literal, $label:literal, $trait_kind:expr, $group:literal) => {
        $crate::EditorPropertyDescriptor {
            path: $path,
            label: $label,
            value_kind: $crate::EditorPropertyValueKind::String,
            access: $crate::EditorPropertyAccess::ReadOnly,
            editor: $crate::EditorPropertyEditorKind::ReadOnly,
            asset_domain: None,
            trait_kind: Some($trait_kind),
            group: $group,
            patch_op: None,
            number_constraints: None,
            options: &[],
            visibility: $crate::EditorPropertyVisibility::Advanced,
            order: 0,
            tags: &["Readonly"],
            readonly_reason: Some("Descriptor metadata"),
            binding_template: None,
        }
    };
}

/// Builds an entity-scoped `ComponentTypeDescriptor` from explicit metadata parts.
#[allow(clippy::too_many_arguments)]
pub fn entity_component_descriptor(
    kind_id: &'static str,
    type_name: &'static str,
    label: &'static str,
    domains: &'static [ComponentDomain],
    metadata_traits: &'static [MetadataTraitKind],
    properties: &'static [EditorPropertyDescriptor],
    asset_refs: &'static [ComponentAssetRefDescriptor],
    transform_policy: TransformPolicy,
    bounds_policy: BoundsPolicy,
    editor_controls: &'static [EditorControlKind],
    patch_ops: &'static [EditorPatchOpKind],
) -> ComponentTypeDescriptor {
    ComponentTypeDescriptor {
        kind_id,
        type_name,
        label,
        domains,
        owner_scopes: ENTITY_OWNER_SCOPES,
        default_yaml: None,
        metadata_traits,
        asset_refs,
        properties,
        transform_policy,
        bounds_policy,
        editor_controls,
        patch_ops,
    }
}

/// Builds a data-domain entity component descriptor with inspector-only controls.
pub fn entity_data_descriptor(
    kind_id: &'static str,
    type_name: &'static str,
    label: &'static str,
    traits: &'static [MetadataTraitKind],
    properties: &'static [EditorPropertyDescriptor],
) -> ComponentTypeDescriptor {
    entity_component_descriptor(
        kind_id,
        type_name,
        label,
        &[ComponentDomain::Data],
        traits,
        properties,
        &[],
        TransformPolicy::None,
        BoundsPolicy::None,
        &[EditorControlKind::InspectorOnly],
        &[],
    )
}
