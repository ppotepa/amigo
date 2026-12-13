use serde::{Deserialize, Serialize};
use serde_yaml::Value;

use amigo_math::Vec2;
use amigo_plugin_api::PluginSceneComponentDescriptor;
use amigo_scene::{
    PluginComponentGraphContext, PluginComponentGraphProvider, PluginComponentHydrationContext,
    PluginComponentHydrator, SceneCommand, SceneComponentPayload, SceneComponentSchemaProvider,
    SceneDocumentError, SceneDocumentResult, ScenePluginDescriptorProvider,
    ScenePluginDescriptorRegistry, SceneReferenceKind, SceneVec2Document,
};

use super::{parallax_2d_plugin_scene_command, Parallax2dSceneCommand};

pub const PARALLAX_2D_COMPONENT_TYPE: &str = "amigo.camera.camera-core.Parallax2D";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Parallax2dDocument {
    pub camera: String,
    pub factor: SceneVec2Document,
}

impl SceneComponentPayload for Parallax2dDocument {
    fn component_type(&self) -> &'static str {
        PARALLAX_2D_COMPONENT_TYPE
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

pub fn parse_parallax_2d_payload(payload: &Value) -> SceneDocumentResult<Parallax2dDocument> {
    serde_yaml::from_value::<Parallax2dDocument>(payload.clone())
        .map_err(|source| SceneDocumentError::Parse { path: None, source })
}

pub fn parallax_2d_scene_descriptor() -> PluginSceneComponentDescriptor {
    PluginSceneComponentDescriptor::new(PARALLAX_2D_COMPONENT_TYPE, "camera", "Parallax2D")
}

#[derive(Default)]
pub struct Parallax2dSceneDescriptorProvider;

impl ScenePluginDescriptorProvider for Parallax2dSceneDescriptorProvider {
    fn register_scene_descriptors(&self, registry: &mut ScenePluginDescriptorRegistry) {
        registry.insert(parallax_2d_scene_descriptor());
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Parallax2dSceneSchemaProvider;

impl SceneComponentSchemaProvider for Parallax2dSceneSchemaProvider {
    fn component_type(&self) -> &'static str {
        PARALLAX_2D_COMPONENT_TYPE
    }

    fn aliases(&self) -> &'static [&'static str] {
        &["Parallax2D"]
    }

    fn parse_yaml(&self, payload: serde_yaml::Mapping) -> Result<Value, serde_yaml::Error> {
        serde_yaml::to_value(serde_yaml::from_value::<Parallax2dDocument>(
            Value::Mapping(payload),
        )?)
    }

    fn parse_payload_value(
        &self,
        payload: &Value,
    ) -> SceneDocumentResult<Box<dyn SceneComponentPayload>> {
        Ok(Box::new(parse_parallax_2d_payload(payload)?))
    }
}

#[derive(Default)]
pub struct Parallax2dPluginGraphProvider;

impl PluginComponentGraphProvider for Parallax2dPluginGraphProvider {
    fn provider_id(&self) -> &'static str {
        "amigo.camera.camera-core"
    }

    fn component_type(&self) -> &'static str {
        PARALLAX_2D_COMPONENT_TYPE
    }

    fn primary_render_layer(&self, _payload: &dyn SceneComponentPayload) -> Option<String> {
        None
    }

    fn add_references(&self, ctx: &mut PluginComponentGraphContext<'_>) {
        let Some(payload) = ctx.payload.as_any().downcast_ref::<Parallax2dDocument>() else {
            return;
        };
        ctx.add_scene_object_ref(
            "camera",
            SceneReferenceKind::UsesCameraObject,
            &payload.camera,
            "missing_parallax_camera",
        );
    }
}

#[derive(Default)]
pub struct Parallax2dPluginComponentHydrator;

impl PluginComponentHydrator for Parallax2dPluginComponentHydrator {
    fn provider_id(&self) -> &'static str {
        "amigo.camera.camera-core"
    }

    fn component_type(&self) -> &'static str {
        PARALLAX_2D_COMPONENT_TYPE
    }

    fn hydrate_plugin_payload(
        &self,
        ctx: PluginComponentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let Some(document) = ctx.payload.as_any().downcast_ref::<Parallax2dDocument>() else {
            return Err(SceneDocumentError::Hydration {
                scene_id: ctx.document.scene.id.clone(),
                entity_id: ctx.entity.id.clone(),
                component_kind: ctx.component_type.to_owned(),
                message: "Parallax2D plugin hydrator received wrong payload".to_owned(),
            });
        };
        let anchor = anchor_for_entity(ctx.entity);
        ctx.commands.push(SceneCommand::Plugin {
            command: parallax_2d_plugin_scene_command(Parallax2dSceneCommand::new(
                ctx.source_mod.to_owned(),
                ctx.entity_name.to_owned(),
                document.camera.clone(),
                Vec2::new(document.factor.x, document.factor.y),
                anchor,
            )),
        });
        Ok(())
    }
}

/// Entity translation used as the parallax anchor: the 2D transform when
/// authored, otherwise the XY of the 3D transform, otherwise the origin.
fn anchor_for_entity(entity: &amigo_scene::SceneEntityDocument) -> Vec2 {
    entity
        .transform2
        .map(|transform| Vec2::new(transform.translation.x, transform.translation.y))
        .or_else(|| {
            entity
                .transform3
                .map(|transform| Vec2::new(transform.translation.x, transform.translation.y))
        })
        .unwrap_or(Vec2::new(0.0, 0.0))
}
