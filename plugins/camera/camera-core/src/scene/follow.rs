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

use super::{camera_follow_2d_plugin_scene_command, CameraFollow2dSceneCommand};

pub const CAMERA_FOLLOW_2D_COMPONENT_TYPE: &str = "amigo.camera.camera-core.CameraFollow2D";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CameraFollow2dDocument {
    pub target: String,
    #[serde(default = "zero_vec2")]
    pub offset: SceneVec2Document,
    #[serde(default = "default_camera_follow_lerp")]
    pub lerp: f32,
    #[serde(default)]
    pub lookahead_velocity_scale: f32,
    #[serde(default)]
    pub lookahead_max_distance: f32,
    #[serde(default)]
    pub sway_amount: f32,
    #[serde(default)]
    pub sway_frequency: f32,
}

fn zero_vec2() -> SceneVec2Document {
    SceneVec2Document::ZERO
}

fn default_camera_follow_lerp() -> f32 {
    1.0
}

impl SceneComponentPayload for CameraFollow2dDocument {
    fn component_type(&self) -> &'static str {
        CAMERA_FOLLOW_2D_COMPONENT_TYPE
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

pub fn parse_camera_follow_2d_payload(
    payload: &Value,
) -> SceneDocumentResult<CameraFollow2dDocument> {
    serde_yaml::from_value::<CameraFollow2dDocument>(payload.clone())
        .map_err(|source| SceneDocumentError::Parse { path: None, source })
}

pub fn camera_follow_2d_scene_descriptor() -> PluginSceneComponentDescriptor {
    PluginSceneComponentDescriptor::new(CAMERA_FOLLOW_2D_COMPONENT_TYPE, "camera", "CameraFollow2D")
}

#[derive(Default)]
pub struct CameraFollow2dSceneDescriptorProvider;

impl ScenePluginDescriptorProvider for CameraFollow2dSceneDescriptorProvider {
    fn register_scene_descriptors(&self, registry: &mut ScenePluginDescriptorRegistry) {
        registry.insert(camera_follow_2d_scene_descriptor());
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct CameraFollow2dSceneSchemaProvider;

impl SceneComponentSchemaProvider for CameraFollow2dSceneSchemaProvider {
    fn component_type(&self) -> &'static str {
        CAMERA_FOLLOW_2D_COMPONENT_TYPE
    }

    fn aliases(&self) -> &'static [&'static str] {
        &["CameraFollow2D"]
    }

    fn parse_yaml(&self, payload: serde_yaml::Mapping) -> Result<Value, serde_yaml::Error> {
        serde_yaml::to_value(serde_yaml::from_value::<CameraFollow2dDocument>(
            Value::Mapping(payload),
        )?)
    }

    fn parse_payload_value(
        &self,
        payload: &Value,
    ) -> SceneDocumentResult<Box<dyn SceneComponentPayload>> {
        Ok(Box::new(parse_camera_follow_2d_payload(payload)?))
    }
}

#[derive(Default)]
pub struct CameraFollow2dPluginGraphProvider;

impl PluginComponentGraphProvider for CameraFollow2dPluginGraphProvider {
    fn provider_id(&self) -> &'static str {
        "amigo.camera.camera-core"
    }

    fn component_type(&self) -> &'static str {
        CAMERA_FOLLOW_2D_COMPONENT_TYPE
    }

    fn primary_render_layer(&self, _payload: &dyn SceneComponentPayload) -> Option<String> {
        None
    }

    fn add_references(&self, ctx: &mut PluginComponentGraphContext<'_>) {
        let Some(payload) = ctx
            .payload
            .as_any()
            .downcast_ref::<CameraFollow2dDocument>()
        else {
            return;
        };
        ctx.add_scene_object_ref(
            "target",
            SceneReferenceKind::FollowsSceneObject,
            &payload.target,
            "missing_camera_follow_target",
        );
    }
}

#[derive(Default)]
pub struct CameraFollow2dPluginComponentHydrator;

impl PluginComponentHydrator for CameraFollow2dPluginComponentHydrator {
    fn provider_id(&self) -> &'static str {
        "amigo.camera.camera-core"
    }

    fn component_type(&self) -> &'static str {
        CAMERA_FOLLOW_2D_COMPONENT_TYPE
    }

    fn hydrate_plugin_payload(
        &self,
        ctx: PluginComponentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let Some(document) = ctx
            .payload
            .as_any()
            .downcast_ref::<CameraFollow2dDocument>()
        else {
            return Err(SceneDocumentError::Hydration {
                scene_id: ctx.document.scene.id.clone(),
                entity_id: ctx.entity.id.clone(),
                component_kind: ctx.component_type.to_owned(),
                message: "CameraFollow2D plugin hydrator received wrong payload".to_owned(),
            });
        };
        ctx.commands.push(SceneCommand::Plugin {
            command: camera_follow_2d_plugin_scene_command(
                CameraFollow2dSceneCommand::new(
                    ctx.source_mod.to_owned(),
                    ctx.entity_name.to_owned(),
                    document.target.clone(),
                    Vec2::new(document.offset.x, document.offset.y),
                    document.lerp,
                )
                .with_lookahead(
                    document.lookahead_velocity_scale,
                    document.lookahead_max_distance,
                )
                .with_sway(document.sway_amount, document.sway_frequency),
            ),
        });
        Ok(())
    }
}
