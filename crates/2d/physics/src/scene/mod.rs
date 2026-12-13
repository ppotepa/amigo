mod collision_event_command;
mod collision_event_hydrator;
mod command;
mod document;
mod hydration;
mod support;

pub use collision_event_command::*;
pub use collision_event_hydrator::*;
pub use command::*;
pub use document::*;
pub use hydration::*;
pub struct KinematicBody2dSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for KinematicBody2dSceneComponentSpec {
    const PLUGIN_ID: &'static str = "amigo.2d.physics";
    const COMPONENT_TYPE: &'static str = KINEMATIC_BODY_2D_COMPONENT_TYPE;
    const SEMANTIC_CLASS: amigo_scene::SceneComponentSemanticClass =
        amigo_scene::SceneComponentSemanticClass::Physics2d;

    type Payload = KinematicBody2dDocument;
    type DescriptorProvider = KinematicBody2dSceneDescriptorProvider;
    type SchemaProvider = KinematicBody2dSceneSchemaProvider;
    type PluginHydrator = KinematicBody2dPluginComponentHydrator;
    type GraphProvider = KinematicBody2dPluginGraphProvider;
    type MetadataProvider = crate::KinematicBody2dComponentMetadataProvider;
}

pub struct AabbCollider2dSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for AabbCollider2dSceneComponentSpec {
    const PLUGIN_ID: &'static str = "amigo.2d.physics";
    const COMPONENT_TYPE: &'static str = AABB_COLLIDER_2D_COMPONENT_TYPE;
    const SEMANTIC_CLASS: amigo_scene::SceneComponentSemanticClass =
        amigo_scene::SceneComponentSemanticClass::Physics2d;

    type Payload = AabbCollider2dDocument;
    type DescriptorProvider = AabbCollider2dSceneDescriptorProvider;
    type SchemaProvider = AabbCollider2dSceneSchemaProvider;
    type PluginHydrator = AabbCollider2dPluginComponentHydrator;
    type GraphProvider = AabbCollider2dPluginGraphProvider;
    type MetadataProvider = crate::AabbCollider2dComponentMetadataProvider;
}

pub struct StaticCollider2dSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for StaticCollider2dSceneComponentSpec {
    const PLUGIN_ID: &'static str = "amigo.2d.physics";
    const COMPONENT_TYPE: &'static str = STATIC_COLLIDER_2D_COMPONENT_TYPE;
    const SEMANTIC_CLASS: amigo_scene::SceneComponentSemanticClass =
        amigo_scene::SceneComponentSemanticClass::Physics2d;

    type Payload = StaticCollider2dDocument;
    type DescriptorProvider = StaticCollider2dSceneDescriptorProvider;
    type SchemaProvider = StaticCollider2dSceneSchemaProvider;
    type PluginHydrator = StaticCollider2dPluginComponentHydrator;
    type GraphProvider = StaticCollider2dPluginGraphProvider;
    type MetadataProvider = crate::StaticCollider2dComponentMetadataProvider;
}

pub struct CircleCollider2dSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for CircleCollider2dSceneComponentSpec {
    const PLUGIN_ID: &'static str = "amigo.2d.physics";
    const COMPONENT_TYPE: &'static str = CIRCLE_COLLIDER_2D_COMPONENT_TYPE;
    const SEMANTIC_CLASS: amigo_scene::SceneComponentSemanticClass =
        amigo_scene::SceneComponentSemanticClass::Physics2d;

    type Payload = CircleCollider2dDocument;
    type DescriptorProvider = CircleCollider2dSceneDescriptorProvider;
    type SchemaProvider = CircleCollider2dSceneSchemaProvider;
    type PluginHydrator = CircleCollider2dPluginComponentHydrator;
    type GraphProvider = CircleCollider2dPluginGraphProvider;
    type MetadataProvider = crate::CircleCollider2dComponentMetadataProvider;
}

pub struct Trigger2dSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for Trigger2dSceneComponentSpec {
    const PLUGIN_ID: &'static str = "amigo.2d.physics";
    const COMPONENT_TYPE: &'static str = TRIGGER_2D_COMPONENT_TYPE;
    const SEMANTIC_CLASS: amigo_scene::SceneComponentSemanticClass =
        amigo_scene::SceneComponentSemanticClass::Physics2d;

    type Payload = Trigger2dDocument;
    type DescriptorProvider = Trigger2dSceneDescriptorProvider;
    type SchemaProvider = Trigger2dSceneSchemaProvider;
    type PluginHydrator = Trigger2dPluginComponentHydrator;
    type GraphProvider = Trigger2dPluginGraphProvider;
    type MetadataProvider = crate::Trigger2dComponentMetadataProvider;
}
