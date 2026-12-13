mod command;
mod document;
mod hydration;
mod support;

pub use command::*;
pub use document::*;
pub use hydration::*;

pub struct PhysicsWorld3dSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for PhysicsWorld3dSceneComponentSpec {
    const PLUGIN_ID: &'static str = "amigo.3d.physics";
    const COMPONENT_TYPE: &'static str = PHYSICS_WORLD_3D_COMPONENT_TYPE;
    const SEMANTIC_CLASS: amigo_scene::SceneComponentSemanticClass =
        amigo_scene::SceneComponentSemanticClass::Physics3d;

    type Payload = PhysicsWorld3dDocument;
    type DescriptorProvider = PhysicsWorld3dSceneDescriptorProvider;
    type SchemaProvider = PhysicsWorld3dSceneSchemaProvider;
    type PluginHydrator = PhysicsWorld3dPluginComponentHydrator;
    type GraphProvider = PhysicsWorld3dPluginGraphProvider;
    type MetadataProvider = crate::PhysicsWorld3dComponentMetadataProvider;
}
pub struct RigidBody3dSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for RigidBody3dSceneComponentSpec {
    const PLUGIN_ID: &'static str = "amigo.3d.physics";
    const COMPONENT_TYPE: &'static str = RIGID_BODY_3D_COMPONENT_TYPE;
    const SEMANTIC_CLASS: amigo_scene::SceneComponentSemanticClass =
        amigo_scene::SceneComponentSemanticClass::Physics3d;

    type Payload = RigidBody3dDocument;
    type DescriptorProvider = RigidBody3dSceneDescriptorProvider;
    type SchemaProvider = RigidBody3dSceneSchemaProvider;
    type PluginHydrator = RigidBody3dPluginComponentHydrator;
    type GraphProvider = RigidBody3dPluginGraphProvider;
    type MetadataProvider = crate::RigidBody3dComponentMetadataProvider;
}
pub struct BoxCollider3dSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for BoxCollider3dSceneComponentSpec {
    const PLUGIN_ID: &'static str = "amigo.3d.physics";
    const COMPONENT_TYPE: &'static str = BOX_COLLIDER_3D_COMPONENT_TYPE;
    const SEMANTIC_CLASS: amigo_scene::SceneComponentSemanticClass =
        amigo_scene::SceneComponentSemanticClass::Physics3d;

    type Payload = BoxCollider3dDocument;
    type DescriptorProvider = BoxCollider3dSceneDescriptorProvider;
    type SchemaProvider = BoxCollider3dSceneSchemaProvider;
    type PluginHydrator = BoxCollider3dPluginComponentHydrator;
    type GraphProvider = BoxCollider3dPluginGraphProvider;
    type MetadataProvider = crate::BoxCollider3dComponentMetadataProvider;
}
pub struct StaticBoxCollider3dSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for StaticBoxCollider3dSceneComponentSpec {
    const PLUGIN_ID: &'static str = "amigo.3d.physics";
    const COMPONENT_TYPE: &'static str = STATIC_BOX_COLLIDER_3D_COMPONENT_TYPE;
    const SEMANTIC_CLASS: amigo_scene::SceneComponentSemanticClass =
        amigo_scene::SceneComponentSemanticClass::Physics3d;

    type Payload = StaticBoxCollider3dDocument;
    type DescriptorProvider = StaticBoxCollider3dSceneDescriptorProvider;
    type SchemaProvider = StaticBoxCollider3dSceneSchemaProvider;
    type PluginHydrator = StaticBoxCollider3dPluginComponentHydrator;
    type GraphProvider = StaticBoxCollider3dPluginGraphProvider;
    type MetadataProvider = crate::StaticBoxCollider3dComponentMetadataProvider;
}
pub struct PhysicsSpawner3dSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for PhysicsSpawner3dSceneComponentSpec {
    const PLUGIN_ID: &'static str = "amigo.3d.physics";
    const COMPONENT_TYPE: &'static str = PHYSICS_SPAWNER_3D_COMPONENT_TYPE;
    const SEMANTIC_CLASS: amigo_scene::SceneComponentSemanticClass =
        amigo_scene::SceneComponentSemanticClass::Physics3d;

    type Payload = PhysicsSpawner3dDocument;
    type DescriptorProvider = PhysicsSpawner3dSceneDescriptorProvider;
    type SchemaProvider = PhysicsSpawner3dSceneSchemaProvider;
    type PluginHydrator = PhysicsSpawner3dPluginComponentHydrator;
    type GraphProvider = PhysicsSpawner3dPluginGraphProvider;
    type MetadataProvider = crate::PhysicsSpawner3dComponentMetadataProvider;
}
