use serde::de::DeserializeOwned;
use serde_yaml::Value;

use amigo_math::Vec3;
use amigo_scene::{
    PluginComponentHydrationContext, SceneDocumentError, SceneDocumentResult, SceneVec3Document,
};

pub(super) const PHYSICS_3D_PLUGIN_ID: &str = "amigo.3d.physics";

pub(super) fn zero_vec3() -> SceneVec3Document {
    SceneVec3Document::ZERO
}

pub(super) fn one_vec3() -> SceneVec3Document {
    SceneVec3Document::ONE
}

pub(super) fn vec3_from_document(value: SceneVec3Document) -> Vec3 {
    Vec3::new(value.x, value.y, value.z)
}

pub(super) fn parse_payload_value<T: DeserializeOwned>(payload: &Value) -> SceneDocumentResult<T> {
    serde_yaml::from_value::<T>(payload.clone())
        .map_err(|source| SceneDocumentError::Parse { path: None, source })
}

pub(super) fn wrong_payload(
    ctx: &PluginComponentHydrationContext<'_>,
    component: &str,
) -> SceneDocumentError {
    SceneDocumentError::Hydration {
        scene_id: ctx.document.scene.id.clone(),
        entity_id: ctx.entity.id.clone(),
        component_kind: ctx.component_type.to_owned(),
        message: format!("{component} plugin hydrator received wrong payload"),
    }
}

/// Generates the payload impl, descriptor provider, schema provider and
/// (reference-free) graph provider shared by every 3D physics scene component.
macro_rules! physics_3d_component_support {
    (
        document: $document:ty,
        component_type: $component_type:expr,
        alias: $alias:literal,
        descriptor: $descriptor:ident,
        descriptor_provider: $descriptor_provider:ident,
        schema_provider: $schema_provider:ident,
        graph_provider: $graph_provider:ident $(,)?
    ) => {
        impl amigo_scene::SceneComponentPayload for $document {
            fn component_type(&self) -> &'static str {
                $component_type
            }

            fn as_any(&self) -> &dyn std::any::Any {
                self
            }
        }

        pub fn $descriptor() -> amigo_plugin_api::PluginSceneComponentDescriptor {
            amigo_plugin_api::PluginSceneComponentDescriptor::new(
                $component_type,
                "physics",
                $alias,
            )
        }

        #[derive(Default)]
        pub struct $descriptor_provider;

        impl amigo_scene::ScenePluginDescriptorProvider for $descriptor_provider {
            fn register_scene_descriptors(
                &self,
                registry: &mut amigo_scene::ScenePluginDescriptorRegistry,
            ) {
                registry.insert($descriptor());
            }
        }

        #[derive(Debug, Clone, Copy, Default)]
        pub struct $schema_provider;

        impl amigo_scene::SceneComponentSchemaProvider for $schema_provider {
            fn component_type(&self) -> &'static str {
                $component_type
            }

            fn aliases(&self) -> &'static [&'static str] {
                &[$alias]
            }

            fn parse_yaml(
                &self,
                payload: serde_yaml::Mapping,
            ) -> Result<serde_yaml::Value, serde_yaml::Error> {
                serde_yaml::to_value(serde_yaml::from_value::<$document>(
                    serde_yaml::Value::Mapping(payload),
                )?)
            }

            fn parse_payload_value(
                &self,
                payload: &serde_yaml::Value,
            ) -> amigo_scene::SceneDocumentResult<Box<dyn amigo_scene::SceneComponentPayload>> {
                Ok(Box::new(super::support::parse_payload_value::<$document>(
                    payload,
                )?))
            }
        }

        #[derive(Default)]
        pub struct $graph_provider;

        impl amigo_scene::PluginComponentGraphProvider for $graph_provider {
            fn provider_id(&self) -> &'static str {
                super::support::PHYSICS_3D_PLUGIN_ID
            }

            fn component_type(&self) -> &'static str {
                $component_type
            }

            fn primary_render_layer(
                &self,
                _payload: &dyn amigo_scene::SceneComponentPayload,
            ) -> Option<String> {
                None
            }

            fn add_references(&self, _ctx: &mut amigo_scene::PluginComponentGraphContext<'_>) {}
        }
    };
}

pub(super) use physics_3d_component_support;
