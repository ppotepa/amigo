use serde::{Deserialize, Serialize};

use amigo_math::{Curve1d, CurvePoint1d};
use amigo_scene::{
    Curve1dSceneDocument, PluginComponentHydrationContext, PluginComponentHydrator, SceneCommand,
    SceneDocumentResult, SceneVec2Document,
};

use super::support::{
    shutter_motion_component_support, vec2_from_document, wrong_payload, zero_vec2,
    SHUTTER_MOTION_PLUGIN_ID,
};
use super::{freeflight_motion_2d_plugin_scene_command, FreeflightMotion2dSceneCommand};

pub const FREEFLIGHT_MOTION_2D_COMPONENT_TYPE: &str =
    "amigo.camera.shutter-motion.FreeflightMotion2D";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FreeflightMotion2dDocument {
    pub thrust_acceleration: f32,
    pub reverse_acceleration: f32,
    pub strafe_acceleration: f32,
    pub turn_acceleration: f32,
    pub linear_damping: f32,
    pub turn_damping: f32,
    pub max_speed: f32,
    pub max_angular_speed: f32,
    #[serde(default = "zero_vec2")]
    pub initial_velocity: SceneVec2Document,
    #[serde(default)]
    pub initial_angular_velocity: f32,
    #[serde(default)]
    pub thrust_response_curve: Option<Curve1dSceneDocument>,
    #[serde(default)]
    pub reverse_response_curve: Option<Curve1dSceneDocument>,
    #[serde(default)]
    pub strafe_response_curve: Option<Curve1dSceneDocument>,
    #[serde(default)]
    pub turn_response_curve: Option<Curve1dSceneDocument>,
}

shutter_motion_component_support! {
    document: FreeflightMotion2dDocument,
    component_type: FREEFLIGHT_MOTION_2D_COMPONENT_TYPE,
    alias: "FreeflightMotion2D",
    descriptor: freeflight_motion_2d_scene_descriptor,
    descriptor_provider: FreeflightMotion2dSceneDescriptorProvider,
    schema_provider: FreeflightMotion2dSceneSchemaProvider,
    graph_provider: FreeflightMotion2dPluginGraphProvider,
}

#[derive(Default)]
pub struct FreeflightMotion2dPluginComponentHydrator;

impl PluginComponentHydrator for FreeflightMotion2dPluginComponentHydrator {
    fn provider_id(&self) -> &'static str {
        SHUTTER_MOTION_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        FREEFLIGHT_MOTION_2D_COMPONENT_TYPE
    }

    fn hydrate_plugin_payload(
        &self,
        ctx: PluginComponentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let Some(document) = ctx
            .payload
            .as_any()
            .downcast_ref::<FreeflightMotion2dDocument>()
        else {
            return Err(wrong_payload(&ctx, "FreeflightMotion2D"));
        };
        ctx.commands.push(SceneCommand::Plugin {
            command: freeflight_motion_2d_plugin_scene_command(
                FreeflightMotion2dSceneCommand::new(
                    ctx.source_mod.to_owned(),
                    ctx.entity_name.to_owned(),
                    document.thrust_acceleration,
                    document.reverse_acceleration,
                    document.strafe_acceleration,
                    document.turn_acceleration,
                    document.linear_damping,
                    document.turn_damping,
                    document.max_speed,
                    document.max_angular_speed,
                    vec2_from_document(document.initial_velocity),
                    document.initial_angular_velocity,
                )
                .with_response_curves(
                    curve1d_from_optional_document(document.thrust_response_curve.as_ref()),
                    curve1d_from_optional_document(document.reverse_response_curve.as_ref()),
                    curve1d_from_optional_document(document.strafe_response_curve.as_ref()),
                    curve1d_from_optional_document(document.turn_response_curve.as_ref()),
                ),
            ),
        });
        Ok(())
    }
}

fn curve1d_from_optional_document(document: Option<&Curve1dSceneDocument>) -> Curve1d {
    document
        .map(curve1d_from_document)
        .unwrap_or(Curve1d::Linear)
}

fn curve1d_from_document(document: &Curve1dSceneDocument) -> Curve1d {
    match document {
        Curve1dSceneDocument::Constant { value } => Curve1d::Constant(*value),
        Curve1dSceneDocument::Linear => Curve1d::Linear,
        Curve1dSceneDocument::EaseIn => Curve1d::EaseIn,
        Curve1dSceneDocument::EaseOut => Curve1d::EaseOut,
        Curve1dSceneDocument::EaseInOut => Curve1d::EaseInOut,
        Curve1dSceneDocument::SmoothStep => Curve1d::SmoothStep,
        Curve1dSceneDocument::Custom { points } => Curve1d::Custom {
            points: points
                .iter()
                .map(|point| CurvePoint1d {
                    t: point.t,
                    value: point.value,
                })
                .collect(),
        },
    }
}
