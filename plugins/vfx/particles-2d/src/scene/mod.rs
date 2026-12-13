pub mod descriptors;
pub mod document;
pub mod graph;
pub mod hydration;
pub mod metadata;

pub use descriptors::*;
pub use document::*;
pub use graph::*;
pub use hydration::*;
pub use metadata::*;

use amigo_scene::{ComponentHydratorRegistry, ComponentSchemaRegistry};

/// Schema and hydrator registries that know only this plugin's emitter component.
///
/// Preset loaders use them to parse emitter payloads without a running runtime.
/// The plugin owns which schema and hydrator are wired; callers never name them.
pub fn emitter_component_registries() -> (ComponentSchemaRegistry, ComponentHydratorRegistry) {
    let schemas = ComponentSchemaRegistry::default();
    schemas.register_schema_provider(ParticleEmitter2dSceneSchemaProvider);
    let hydrators = ComponentHydratorRegistry::default();
    hydrators.register_plugin(ParticleEmitter2dPluginComponentHydrator);
    (schemas, hydrators)
}

pub struct ParticleEmitter2dSceneComponentSpec;

impl amigo_scene::SceneComponentPluginSpec for ParticleEmitter2dSceneComponentSpec {
    const PLUGIN_ID: &'static str = "amigo.vfx.particles-2d";
    const COMPONENT_TYPE: &'static str = "amigo.vfx.particles-2d.ParticleEmitter2D";
    const SEMANTIC_CLASS: amigo_scene::SceneComponentSemanticClass =
        amigo_scene::SceneComponentSemanticClass::ParticleEmitter2d;

    type Payload = ParticleEmitter2dDocument;
    type DescriptorProvider = ParticleEmitter2dSceneDescriptorProvider;
    type SchemaProvider = ParticleEmitter2dSceneSchemaProvider;
    type PluginHydrator = ParticleEmitter2dPluginComponentHydrator;
    type GraphProvider = ParticleEmitter2dPluginGraphProvider;
    type MetadataProvider = ParticleEmitter2dComponentMetadataProvider;
}
