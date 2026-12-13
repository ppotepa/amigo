pub mod command;
pub mod commands;
pub mod descriptors;
pub mod document;
mod follow;
pub mod graph;
pub mod hydration;
mod metadata;
mod parallax;

pub use command::*;
pub use commands::*;
pub use descriptors::*;
pub use document::*;
pub use follow::*;
pub use graph::*;
pub use hydration::*;
pub use metadata::*;
pub use parallax::*;

pub struct Camera2dSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for Camera2dSceneComponentSpec {
    const PLUGIN_ID: &'static str = "amigo.camera.camera-core";
    const COMPONENT_TYPE: &'static str = "amigo.camera.camera-core.Camera2D";
    const SEMANTIC_CLASS: amigo_scene::SceneComponentSemanticClass =
        amigo_scene::SceneComponentSemanticClass::Camera2d;

    type Payload = Camera2dDocument;
    type DescriptorProvider = Camera2dSceneDescriptorProvider;
    type SchemaProvider = Camera2dSceneSchemaProvider;
    type PluginHydrator = Camera2dPluginComponentHydrator;
    type GraphProvider = Camera2dPluginGraphProvider;
    type MetadataProvider = Camera2dComponentMetadataProvider;
}

pub struct CameraFollow2dSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for CameraFollow2dSceneComponentSpec {
    const PLUGIN_ID: &'static str = "amigo.camera.camera-core";
    const COMPONENT_TYPE: &'static str = CAMERA_FOLLOW_2D_COMPONENT_TYPE;
    const SEMANTIC_CLASS: amigo_scene::SceneComponentSemanticClass =
        amigo_scene::SceneComponentSemanticClass::Camera2d;

    type Payload = CameraFollow2dDocument;
    type DescriptorProvider = CameraFollow2dSceneDescriptorProvider;
    type SchemaProvider = CameraFollow2dSceneSchemaProvider;
    type PluginHydrator = CameraFollow2dPluginComponentHydrator;
    type GraphProvider = CameraFollow2dPluginGraphProvider;
    type MetadataProvider = crate::CameraFollow2dComponentMetadataProvider;
}

pub struct Parallax2dSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for Parallax2dSceneComponentSpec {
    const PLUGIN_ID: &'static str = "amigo.camera.camera-core";
    const COMPONENT_TYPE: &'static str = PARALLAX_2D_COMPONENT_TYPE;

    type Payload = Parallax2dDocument;
    type DescriptorProvider = Parallax2dSceneDescriptorProvider;
    type SchemaProvider = Parallax2dSceneSchemaProvider;
    type PluginHydrator = Parallax2dPluginComponentHydrator;
    type GraphProvider = Parallax2dPluginGraphProvider;
    type MetadataProvider = crate::Parallax2dComponentMetadataProvider;
}
