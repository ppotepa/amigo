use std::any::Any;

use serde::{Deserialize, Serialize};
use serde_yaml::Value;

use amigo_plugin_api::PluginSceneComponentDescriptor;
use amigo_scene::{
    PluginComponentGraphContext, PluginComponentGraphProvider, PluginComponentHydrationContext,
    PluginComponentHydrator, SceneCommand, SceneComponentPayload, SceneComponentSchemaProvider,
    SceneDocumentError, SceneDocumentResult, ScenePluginDescriptorProvider,
    ScenePluginDescriptorRegistry, SceneReferenceKind, SceneReferenceTargetKind,
};

use super::{
    lightmap_2d_source_plugin_scene_command, LightMap2dChannelSceneCommand,
    LightMap2dSourceKindSceneCommand, LightMap2dSourceRefSceneCommand,
    LightMap2dSourceSceneCommand,
};

pub const LIGHTMAP_2D_SOURCE_COMPONENT_TYPE: &str = "amigo.lighting.light-2d.LightMap2DSource";
const LIGHTMAP_2D_SOURCE_PLUGIN_ID: &str = "amigo.lighting.light-2d";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LightMap2dSourceRefDocument {
    #[serde(rename = "layered_image_2d", alias = "layered_image2d")]
    LayeredImage2d { entity: String },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LightMap2dChannelDocument {
    pub id: String,
    #[serde(default)]
    pub layers: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LightMap2dSourceDocument {
    pub id: String,
    pub source: LightMap2dSourceRefDocument,
    #[serde(default)]
    pub channels: Vec<LightMap2dChannelDocument>,
}

impl SceneComponentPayload for LightMap2dSourceDocument {
    fn component_type(&self) -> &'static str {
        LIGHTMAP_2D_SOURCE_COMPONENT_TYPE
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub fn parse_lightmap_2d_source_plugin_payload(
    payload: &Value,
) -> SceneDocumentResult<LightMap2dSourceDocument> {
    serde_yaml::from_value::<LightMap2dSourceDocument>(payload.clone())
        .map_err(|source| SceneDocumentError::Parse { path: None, source })
}

pub fn lightmap_2d_source_scene_descriptor() -> PluginSceneComponentDescriptor {
    PluginSceneComponentDescriptor::new(
        LIGHTMAP_2D_SOURCE_COMPONENT_TYPE,
        "lighting",
        "LightMap2DSource",
    )
}

#[derive(Default)]
pub struct LightMap2dSourceSceneDescriptorProvider;

impl ScenePluginDescriptorProvider for LightMap2dSourceSceneDescriptorProvider {
    fn register_scene_descriptors(&self, registry: &mut ScenePluginDescriptorRegistry) {
        registry.insert(lightmap_2d_source_scene_descriptor());
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct LightMap2dSourceSceneSchemaProvider;

impl SceneComponentSchemaProvider for LightMap2dSourceSceneSchemaProvider {
    fn component_type(&self) -> &'static str {
        LIGHTMAP_2D_SOURCE_COMPONENT_TYPE
    }

    fn aliases(&self) -> &'static [&'static str] {
        &["LightMap2DSource"]
    }

    fn parse_yaml(&self, payload: serde_yaml::Mapping) -> Result<Value, serde_yaml::Error> {
        serde_yaml::to_value(serde_yaml::from_value::<LightMap2dSourceDocument>(
            Value::Mapping(payload),
        )?)
    }

    fn parse_payload_value(
        &self,
        payload: &Value,
    ) -> SceneDocumentResult<Box<dyn SceneComponentPayload>> {
        Ok(Box::new(parse_lightmap_2d_source_plugin_payload(payload)?))
    }
}

#[derive(Default)]
pub struct LightMap2dSourcePluginComponentHydrator;

impl PluginComponentHydrator for LightMap2dSourcePluginComponentHydrator {
    fn provider_id(&self) -> &'static str {
        LIGHTMAP_2D_SOURCE_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        LIGHTMAP_2D_SOURCE_COMPONENT_TYPE
    }

    fn hydrate_plugin_payload(
        &self,
        ctx: PluginComponentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let Some(document) = ctx
            .payload
            .as_any()
            .downcast_ref::<LightMap2dSourceDocument>()
        else {
            return Err(SceneDocumentError::Hydration {
                scene_id: ctx.document.scene.id.clone(),
                entity_id: ctx.entity.id.clone(),
                component_kind: ctx.component_type.to_owned(),
                message: "LightMap2DSource plugin hydrator received wrong payload".to_owned(),
            });
        };
        ctx.commands.push(SceneCommand::Plugin {
            command: lightmap_2d_source_plugin_scene_command(LightMap2dSourceSceneCommand {
                source_mod: ctx.source_mod.to_owned(),
                entity_name: ctx.entity_name.to_owned(),
                id: document.id.clone(),
                source: lightmap_source_ref_from_document(&document.source),
                channels: document
                    .channels
                    .iter()
                    .map(lightmap_channel_from_document)
                    .collect(),
            }),
        });
        Ok(())
    }
}

fn lightmap_source_ref_from_document(
    source: &LightMap2dSourceRefDocument,
) -> LightMap2dSourceRefSceneCommand {
    match source {
        LightMap2dSourceRefDocument::LayeredImage2d { entity } => LightMap2dSourceRefSceneCommand {
            kind: LightMap2dSourceKindSceneCommand::LayeredImage2d,
            entity_name: entity.clone(),
        },
    }
}

fn lightmap_channel_from_document(
    channel: &LightMap2dChannelDocument,
) -> LightMap2dChannelSceneCommand {
    LightMap2dChannelSceneCommand {
        id: channel.id.clone(),
        layers: channel.layers.clone(),
    }
}

#[derive(Default)]
pub struct LightMap2dSourcePluginGraphProvider;

impl PluginComponentGraphProvider for LightMap2dSourcePluginGraphProvider {
    fn provider_id(&self) -> &'static str {
        LIGHTMAP_2D_SOURCE_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        LIGHTMAP_2D_SOURCE_COMPONENT_TYPE
    }

    fn primary_render_layer(&self, _payload: &dyn SceneComponentPayload) -> Option<String> {
        None
    }

    fn add_references(&self, ctx: &mut PluginComponentGraphContext<'_>) {
        let Some(payload) = ctx
            .payload
            .as_any()
            .downcast_ref::<LightMap2dSourceDocument>()
        else {
            return;
        };
        match &payload.source {
            LightMap2dSourceRefDocument::LayeredImage2d { entity } => {
                ctx.add_scene_object_ref(
                    "source.entity",
                    SceneReferenceKind::LightMapSourceObject,
                    entity,
                    "missing_lightmap_source_entity",
                );
            }
        }
        for channel in &payload.channels {
            for layer in &channel.layers {
                ctx.add_external_ref(
                    "channels.layers",
                    SceneReferenceKind::UsesImagePart,
                    SceneReferenceTargetKind::ImagePart,
                    layer,
                    false,
                );
            }
        }
    }
}
