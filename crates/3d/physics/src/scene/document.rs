use serde::{Deserialize, Serialize};

use amigo_scene::SceneVec3Document;

use super::support::{one_vec3, physics_3d_component_support, zero_vec3};

pub const PHYSICS_WORLD_3D_COMPONENT_TYPE: &str = "amigo.3d.physics.PhysicsWorld3D";
pub const RIGID_BODY_3D_COMPONENT_TYPE: &str = "amigo.3d.physics.RigidBody3D";
pub const BOX_COLLIDER_3D_COMPONENT_TYPE: &str = "amigo.3d.physics.BoxCollider3D";
pub const STATIC_BOX_COLLIDER_3D_COMPONENT_TYPE: &str = "amigo.3d.physics.StaticBoxCollider3D";
pub const PHYSICS_SPAWNER_3D_COMPONENT_TYPE: &str = "amigo.3d.physics.PhysicsSpawner3D";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PhysicsWorld3dDocument {
    #[serde(default = "default_gravity")]
    pub gravity: SceneVec3Document,
    #[serde(default = "default_substeps")]
    pub substeps: u32,
    #[serde(default = "default_solver_iterations")]
    pub solver_iterations: u32,
    #[serde(default = "default_ccd_substeps")]
    pub ccd_substeps: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RigidBody3dDocument {
    #[serde(default = "zero_vec3")]
    pub velocity: SceneVec3Document,
    #[serde(default = "zero_vec3")]
    pub angular_velocity: SceneVec3Document,
    #[serde(default = "default_mass")]
    pub mass: f32,
    #[serde(default = "default_linear_damping")]
    pub linear_damping: f32,
    #[serde(default = "default_angular_damping")]
    pub angular_damping: f32,
    #[serde(default = "default_gravity_scale")]
    pub gravity_scale: f32,
    #[serde(default)]
    pub restitution: f32,
    #[serde(default = "default_friction")]
    pub friction: f32,
    #[serde(default)]
    pub ccd: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BoxCollider3dDocument {
    pub size: SceneVec3Document,
    #[serde(default = "zero_vec3")]
    pub offset: SceneVec3Document,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StaticBoxCollider3dDocument {
    pub size: SceneVec3Document,
    #[serde(default = "zero_vec3")]
    pub offset: SceneVec3Document,
    #[serde(default = "default_friction")]
    pub friction: f32,
    #[serde(default)]
    pub restitution: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PhysicsSpawner3dDocument {
    pub entity_prefix: String,
    pub mesh: String,
    pub material: String,
    #[serde(default)]
    pub material_label: Option<String>,
    #[serde(default = "default_spawn_interval_seconds")]
    pub interval_seconds: f32,
    #[serde(default = "zero_vec3")]
    pub origin: SceneVec3Document,
    #[serde(default = "one_vec3")]
    pub spawn_scale: SceneVec3Document,
    #[serde(default = "zero_vec3")]
    pub grid_spacing: SceneVec3Document,
    #[serde(default = "zero_vec3")]
    pub initial_velocity: SceneVec3Document,
    #[serde(default = "zero_vec3")]
    pub angular_velocity: SceneVec3Document,
    #[serde(default = "zero_vec3")]
    pub spawn_position_jitter: SceneVec3Document,
    #[serde(default = "zero_vec3")]
    pub spawn_rotation_jitter: SceneVec3Document,
    #[serde(default = "zero_vec3")]
    pub initial_velocity_jitter: SceneVec3Document,
    #[serde(default = "zero_vec3")]
    pub angular_velocity_jitter: SceneVec3Document,
    #[serde(default = "default_mass")]
    pub mass: f32,
    #[serde(default = "default_linear_damping")]
    pub linear_damping: f32,
    #[serde(default = "default_angular_damping")]
    pub angular_damping: f32,
    #[serde(default = "default_gravity_scale")]
    pub gravity_scale: f32,
    #[serde(default)]
    pub restitution: f32,
    #[serde(default = "default_friction")]
    pub friction: f32,
    #[serde(default)]
    pub ccd: bool,
    #[serde(default = "one_vec3")]
    pub collider_size: SceneVec3Document,
    #[serde(default)]
    pub max_alive: u32,
    #[serde(default)]
    pub counter_entity: Option<String>,
    #[serde(default = "default_counter_prefix")]
    pub counter_prefix: String,
    #[serde(default)]
    pub counter_font: Option<String>,
    #[serde(default = "default_counter_size")]
    pub counter_size: f32,
    #[serde(default = "zero_vec3")]
    pub counter_position: SceneVec3Document,
}

fn default_gravity() -> SceneVec3Document {
    SceneVec3Document {
        x: 0.0,
        y: -9.81,
        z: 0.0,
    }
}

fn default_substeps() -> u32 {
    1
}

fn default_solver_iterations() -> u32 {
    4
}

fn default_ccd_substeps() -> u32 {
    1
}

fn default_mass() -> f32 {
    1.0
}

fn default_linear_damping() -> f32 {
    0.02
}

fn default_angular_damping() -> f32 {
    0.05
}

fn default_gravity_scale() -> f32 {
    1.0
}

fn default_friction() -> f32 {
    0.8
}

fn default_spawn_interval_seconds() -> f32 {
    1.0
}

fn default_counter_prefix() -> String {
    "CUBES: ".to_owned()
}

fn default_counter_size() -> f32 {
    0.28
}

physics_3d_component_support! {
    document: PhysicsWorld3dDocument,
    component_type: PHYSICS_WORLD_3D_COMPONENT_TYPE,
    alias: "PhysicsWorld3D",
    descriptor: physics_world_3d_scene_descriptor,
    descriptor_provider: PhysicsWorld3dSceneDescriptorProvider,
    schema_provider: PhysicsWorld3dSceneSchemaProvider,
    graph_provider: PhysicsWorld3dPluginGraphProvider,
}

physics_3d_component_support! {
    document: RigidBody3dDocument,
    component_type: RIGID_BODY_3D_COMPONENT_TYPE,
    alias: "RigidBody3D",
    descriptor: rigid_body_3d_scene_descriptor,
    descriptor_provider: RigidBody3dSceneDescriptorProvider,
    schema_provider: RigidBody3dSceneSchemaProvider,
    graph_provider: RigidBody3dPluginGraphProvider,
}

physics_3d_component_support! {
    document: BoxCollider3dDocument,
    component_type: BOX_COLLIDER_3D_COMPONENT_TYPE,
    alias: "BoxCollider3D",
    descriptor: box_collider_3d_scene_descriptor,
    descriptor_provider: BoxCollider3dSceneDescriptorProvider,
    schema_provider: BoxCollider3dSceneSchemaProvider,
    graph_provider: BoxCollider3dPluginGraphProvider,
}

physics_3d_component_support! {
    document: StaticBoxCollider3dDocument,
    component_type: STATIC_BOX_COLLIDER_3D_COMPONENT_TYPE,
    alias: "StaticBoxCollider3D",
    descriptor: static_box_collider_3d_scene_descriptor,
    descriptor_provider: StaticBoxCollider3dSceneDescriptorProvider,
    schema_provider: StaticBoxCollider3dSceneSchemaProvider,
    graph_provider: StaticBoxCollider3dPluginGraphProvider,
}

physics_3d_component_support! {
    document: PhysicsSpawner3dDocument,
    component_type: PHYSICS_SPAWNER_3D_COMPONENT_TYPE,
    alias: "PhysicsSpawner3D",
    descriptor: physics_spawner_3d_scene_descriptor,
    descriptor_provider: PhysicsSpawner3dSceneDescriptorProvider,
    schema_provider: PhysicsSpawner3dSceneSchemaProvider,
    graph_provider: PhysicsSpawner3dPluginGraphProvider,
}
