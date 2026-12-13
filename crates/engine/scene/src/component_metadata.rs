use crate::{editor_property, MetadataTraitKind};

mod builder;
mod model;

pub use builder::*;
pub use model::*;

pub fn lifetime_descriptor() -> ComponentTypeDescriptor {
    entity_data_descriptor(
        "Lifetime",
        "Lifetime",
        "Lifetime",
        &[
            MetadataTraitKind::LifetimeLimited,
            MetadataTraitKind::Poolable,
            MetadataTraitKind::GenericEditable,
        ],
        &[
            editor_property!(
                "seconds",
                "Seconds",
                EditorPropertyValueKind::Number,
                EditorPropertyEditorKind::Number,
                MetadataTraitKind::LifetimeLimited,
                "lifetime.properties"
            ),
            editor_property!(
                "outcome",
                "Outcome",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::LifetimeLimited,
                "lifetime.outcome"
            ),
            editor_property!(
                "pool",
                "Pool",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::Poolable,
                "pool.properties"
            ),
        ],
    )
}
pub fn tile_map_marker_2d_descriptor() -> ComponentTypeDescriptor {
    entity_component_descriptor(
        "TileMapMarker2D",
        "TileMapMarker2D",
        "Tile Map Marker 2D",
        &[ComponentDomain::EditorOnly],
        &[
            MetadataTraitKind::Selectable,
            MetadataTraitKind::UsesTransform2D,
            MetadataTraitKind::HasBounds2D,
            MetadataTraitKind::GenericEditable,
        ],
        &[
            editor_property!(
                "tilemap_entity",
                "Tilemap Entity",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::GenericEditable,
                "tilemap.binding"
            ),
            editor_property!(
                "symbol",
                "Symbol",
                EditorPropertyValueKind::String,
                EditorPropertyEditorKind::Text,
                MetadataTraitKind::GenericEditable,
                "tilemap.marker"
            ),
            editor_property!(
                "index",
                "Index",
                EditorPropertyValueKind::Number,
                EditorPropertyEditorKind::Number,
                MetadataTraitKind::GenericEditable,
                "tilemap.marker"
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
        TransformPolicy::UsesEntityTransform2,
        BoundsPolicy::ComponentBounds2D { field: "offset" },
        &[EditorControlKind::InspectorOnly],
        &[],
    )
}
pub fn entity_pool_descriptor() -> ComponentTypeDescriptor {
    entity_data_descriptor(
        "EntityPool",
        "EntityPool",
        "Entity Pool",
        &[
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
            editor_property!(ro "members", "Members", MetadataTraitKind::Poolable, "pool.members"),
        ],
    )
}
pub fn camera_3d_descriptor() -> ComponentTypeDescriptor {
    entity_component_descriptor(
        "Camera3D",
        "Camera3D",
        "Camera 3D",
        &[ComponentDomain::Camera],
        &[
            MetadataTraitKind::Camera,
            MetadataTraitKind::RenderableViewportSource,
            MetadataTraitKind::UsesTransform3D,
            MetadataTraitKind::Selectable,
            MetadataTraitKind::GenericEditable,
        ],
        &[],
        &[],
        TransformPolicy::UsesEntityTransform3,
        BoundsPolicy::None,
        &[EditorControlKind::Transform3D],
        &[EditorPatchOpKind::SetTransform3],
    )
}

pub fn light_3d_descriptor() -> ComponentTypeDescriptor {
    entity_component_descriptor(
        "Light3D",
        "Light3D",
        "Light 3D",
        &[ComponentDomain::Render3D],
        &[
            MetadataTraitKind::Renderable3D,
            MetadataTraitKind::UsesTransform3D,
            MetadataTraitKind::GenericEditable,
        ],
        &[editor_property!(
            "kind",
            "Light Kind",
            EditorPropertyValueKind::String,
            EditorPropertyEditorKind::Text,
            MetadataTraitKind::Renderable3D,
            "render3d.content"
        )],
        &[],
        TransformPolicy::UsesEntityTransform3,
        BoundsPolicy::None,
        &[EditorControlKind::Transform3D],
        &[EditorPatchOpKind::SetTransform3],
    )
}

/// Built-in registry for engine-owned descriptors.
///
/// New plugin-owned component descriptors must be registered through
/// ComponentMetadataProvider instead of being added here.
pub fn default_component_registry() -> ComponentRegistry {
    ComponentRegistry::new([
        camera_3d_descriptor(),
        light_3d_descriptor(),
        lifetime_descriptor(),
        tile_map_marker_2d_descriptor(),
        entity_pool_descriptor(),
    ])
}

pub fn component_registry_with_providers(
    providers: Option<&crate::ComponentMetadataProviderRegistry>,
) -> ComponentRegistry {
    let mut registry = default_component_registry();
    if let Some(providers) = providers {
        providers.apply_all(&mut registry);
    }
    registry
}

pub fn component_registry_for_runtime(runtime: &amigo_runtime::Runtime) -> ComponentRegistry {
    let providers = runtime.resolve::<crate::ComponentMetadataProviderRegistry>();
    component_registry_with_providers(providers.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_registry_excludes_plugin_owned_scene_components() {
        let registry = default_component_registry();
        for component in [
            "Camera2D",
            "DepthMap2D",
            "DepthAuxMap2D",
            "GlobalLight2D",
            "BeaconLight2D",
        ] {
            assert!(
                registry.descriptor(component).is_none(),
                "{component} metadata must be registered by its plugin"
            );
        }
    }
}
