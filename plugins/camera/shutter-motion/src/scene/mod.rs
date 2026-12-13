mod bounds;
mod command;
mod controller;
mod freeflight;
mod projectile;
mod support;
mod velocity;

pub mod descriptors;
pub mod document;
pub mod hydration;

pub use bounds::*;
pub use command::*;
pub use controller::*;
pub use descriptors::*;
pub use document::*;
pub use freeflight::*;
pub use hydration::*;
pub use projectile::*;
pub use velocity::*;

pub struct Velocity2dSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for Velocity2dSceneComponentSpec {
    const PLUGIN_ID: &'static str = "amigo.camera.shutter-motion";
    const COMPONENT_TYPE: &'static str = VELOCITY_2D_COMPONENT_TYPE;
    const SEMANTIC_CLASS: amigo_scene::SceneComponentSemanticClass =
        amigo_scene::SceneComponentSemanticClass::Motion2d;

    type Payload = Velocity2dDocument;
    type DescriptorProvider = Velocity2dSceneDescriptorProvider;
    type SchemaProvider = Velocity2dSceneSchemaProvider;
    type PluginHydrator = Velocity2dPluginComponentHydrator;
    type GraphProvider = Velocity2dPluginGraphProvider;
    type MetadataProvider = crate::Velocity2dComponentMetadataProvider;
}

pub struct Bounds2dSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for Bounds2dSceneComponentSpec {
    const PLUGIN_ID: &'static str = "amigo.camera.shutter-motion";
    const COMPONENT_TYPE: &'static str = BOUNDS_2D_COMPONENT_TYPE;

    type Payload = Bounds2dDocument;
    type DescriptorProvider = Bounds2dSceneDescriptorProvider;
    type SchemaProvider = Bounds2dSceneSchemaProvider;
    type PluginHydrator = Bounds2dPluginComponentHydrator;
    type GraphProvider = Bounds2dPluginGraphProvider;
    type MetadataProvider = crate::Bounds2dComponentMetadataProvider;
}

pub struct FreeflightMotion2dSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for FreeflightMotion2dSceneComponentSpec {
    const PLUGIN_ID: &'static str = "amigo.camera.shutter-motion";
    const COMPONENT_TYPE: &'static str = FREEFLIGHT_MOTION_2D_COMPONENT_TYPE;
    const SEMANTIC_CLASS: amigo_scene::SceneComponentSemanticClass =
        amigo_scene::SceneComponentSemanticClass::Motion2d;

    type Payload = FreeflightMotion2dDocument;
    type DescriptorProvider = FreeflightMotion2dSceneDescriptorProvider;
    type SchemaProvider = FreeflightMotion2dSceneSchemaProvider;
    type PluginHydrator = FreeflightMotion2dPluginComponentHydrator;
    type GraphProvider = FreeflightMotion2dPluginGraphProvider;
    type MetadataProvider = crate::FreeflightMotion2dComponentMetadataProvider;
}

pub struct MotionController2dSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for MotionController2dSceneComponentSpec {
    const PLUGIN_ID: &'static str = "amigo.camera.shutter-motion";
    const COMPONENT_TYPE: &'static str = MOTION_CONTROLLER_2D_COMPONENT_TYPE;
    const SEMANTIC_CLASS: amigo_scene::SceneComponentSemanticClass =
        amigo_scene::SceneComponentSemanticClass::Motion2d;

    type Payload = MotionController2dDocument;
    type DescriptorProvider = MotionController2dSceneDescriptorProvider;
    type SchemaProvider = MotionController2dSceneSchemaProvider;
    type PluginHydrator = MotionController2dPluginComponentHydrator;
    type GraphProvider = MotionController2dPluginGraphProvider;
    type MetadataProvider = crate::MotionController2dComponentMetadataProvider;
}

pub struct ProjectileEmitter2dSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for ProjectileEmitter2dSceneComponentSpec {
    const PLUGIN_ID: &'static str = "amigo.camera.shutter-motion";
    const COMPONENT_TYPE: &'static str = PROJECTILE_EMITTER_2D_COMPONENT_TYPE;

    type Payload = ProjectileEmitter2dDocument;
    type DescriptorProvider = ProjectileEmitter2dSceneDescriptorProvider;
    type SchemaProvider = ProjectileEmitter2dSceneSchemaProvider;
    type PluginHydrator = ProjectileEmitter2dPluginComponentHydrator;
    type GraphProvider = ProjectileEmitter2dPluginGraphProvider;
    type MetadataProvider = crate::ProjectileEmitter2dComponentMetadataProvider;
}
