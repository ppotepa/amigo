mod command;
mod descriptors;
mod document;
mod graph;
mod hydration;
mod light_group_command;
mod light_group_hydrator;
mod lightmap;
mod metadata;

pub use command::*;
pub use descriptors::*;
pub use document::*;
pub use graph::*;
pub use hydration::*;
pub use light_group_command::*;
pub use light_group_hydrator::*;
pub use lightmap::*;
pub use metadata::*;

pub struct GlobalLight2dSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for GlobalLight2dSceneComponentSpec {
    const PLUGIN_ID: &'static str = "amigo.lighting.light-2d";
    const COMPONENT_TYPE: &'static str = "amigo.lighting.light-2d.GlobalLight2D";

    type Payload = GlobalLight2dDocument;
    type DescriptorProvider = Lighting2dSceneDescriptorProvider;
    type SchemaProvider = GlobalLight2dSceneSchemaProvider;
    type PluginHydrator = GlobalLight2dPluginComponentHydrator;
    type GraphProvider = GlobalLight2dPluginGraphProvider;
    type MetadataProvider = GlobalLight2dComponentMetadataProvider;
}

pub struct LightMap2dSourceSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for LightMap2dSourceSceneComponentSpec {
    const PLUGIN_ID: &'static str = "amigo.lighting.light-2d";
    const COMPONENT_TYPE: &'static str = LIGHTMAP_2D_SOURCE_COMPONENT_TYPE;

    type Payload = LightMap2dSourceDocument;
    type DescriptorProvider = LightMap2dSourceSceneDescriptorProvider;
    type SchemaProvider = LightMap2dSourceSceneSchemaProvider;
    type PluginHydrator = LightMap2dSourcePluginComponentHydrator;
    type GraphProvider = LightMap2dSourcePluginGraphProvider;
    type MetadataProvider = crate::LightMap2dSourceComponentMetadataProvider;
}
