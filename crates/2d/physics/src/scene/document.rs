use serde::{Deserialize, Serialize};

use amigo_scene::SceneVec2Document;

use super::support::{physics_2d_component_support, zero_vec2};

pub const KINEMATIC_BODY_2D_COMPONENT_TYPE: &str = "amigo.2d.physics.KinematicBody2D";
pub const AABB_COLLIDER_2D_COMPONENT_TYPE: &str = "amigo.2d.physics.AabbCollider2D";
pub const STATIC_COLLIDER_2D_COMPONENT_TYPE: &str = "amigo.2d.physics.StaticCollider2D";
pub const CIRCLE_COLLIDER_2D_COMPONENT_TYPE: &str = "amigo.2d.physics.CircleCollider2D";
pub const TRIGGER_2D_COMPONENT_TYPE: &str = "amigo.2d.physics.Trigger2D";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct KinematicBody2dDocument {
    #[serde(default = "zero_vec2")]
    pub velocity: SceneVec2Document,
    #[serde(default = "default_gravity_scale")]
    pub gravity_scale: f32,
    #[serde(default)]
    pub terminal_velocity: f32,
}

fn default_gravity_scale() -> f32 {
    1.0
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AabbCollider2dDocument {
    pub size: SceneVec2Document,
    #[serde(default = "zero_vec2")]
    pub offset: SceneVec2Document,
    pub layer: String,
    #[serde(default)]
    pub mask: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StaticCollider2dDocument {
    pub size: SceneVec2Document,
    #[serde(default = "zero_vec2")]
    pub offset: SceneVec2Document,
    pub layer: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CircleCollider2dDocument {
    pub radius: f32,
    #[serde(default = "zero_vec2")]
    pub offset: SceneVec2Document,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Trigger2dDocument {
    pub size: SceneVec2Document,
    #[serde(default = "zero_vec2")]
    pub offset: SceneVec2Document,
    pub layer: String,
    #[serde(default)]
    pub mask: Vec<String>,
    #[serde(default)]
    pub event: Option<String>,
}

physics_2d_component_support! {
    document: KinematicBody2dDocument,
    component_type: KINEMATIC_BODY_2D_COMPONENT_TYPE,
    alias: "KinematicBody2D",
    descriptor: kinematic_body_2d_scene_descriptor,
    descriptor_provider: KinematicBody2dSceneDescriptorProvider,
    schema_provider: KinematicBody2dSceneSchemaProvider,
    graph_provider: KinematicBody2dPluginGraphProvider,
}

physics_2d_component_support! {
    document: AabbCollider2dDocument,
    component_type: AABB_COLLIDER_2D_COMPONENT_TYPE,
    alias: "AabbCollider2D",
    descriptor: aabb_collider_2d_scene_descriptor,
    descriptor_provider: AabbCollider2dSceneDescriptorProvider,
    schema_provider: AabbCollider2dSceneSchemaProvider,
    graph_provider: AabbCollider2dPluginGraphProvider,
}

physics_2d_component_support! {
    document: StaticCollider2dDocument,
    component_type: STATIC_COLLIDER_2D_COMPONENT_TYPE,
    alias: "StaticCollider2D",
    descriptor: static_collider_2d_scene_descriptor,
    descriptor_provider: StaticCollider2dSceneDescriptorProvider,
    schema_provider: StaticCollider2dSceneSchemaProvider,
    graph_provider: StaticCollider2dPluginGraphProvider,
}

physics_2d_component_support! {
    document: CircleCollider2dDocument,
    component_type: CIRCLE_COLLIDER_2D_COMPONENT_TYPE,
    alias: "CircleCollider2D",
    descriptor: circle_collider_2d_scene_descriptor,
    descriptor_provider: CircleCollider2dSceneDescriptorProvider,
    schema_provider: CircleCollider2dSceneSchemaProvider,
    graph_provider: CircleCollider2dPluginGraphProvider,
}

physics_2d_component_support! {
    document: Trigger2dDocument,
    component_type: TRIGGER_2D_COMPONENT_TYPE,
    alias: "Trigger2D",
    descriptor: trigger_2d_scene_descriptor,
    descriptor_provider: Trigger2dSceneDescriptorProvider,
    schema_provider: Trigger2dSceneSchemaProvider,
    graph_provider: Trigger2dPluginGraphProvider,
}
