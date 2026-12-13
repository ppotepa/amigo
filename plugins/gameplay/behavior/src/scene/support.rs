use amigo_fx::{ColorInterpolation, ColorRamp, ColorStop};
use amigo_math::{ColorRgba, Curve1d, CurvePoint1d};
use amigo_scene::{
    ColorInterpolationSceneDocument, ColorRampSceneDocument, Curve1dSceneDocument,
    SceneDocumentError, SceneDocumentResult,
};

pub(super) const BEHAVIOR_PLUGIN_ID: &str = "amigo.behavior";

pub(super) fn curve1d_from_optional_document(document: Option<&Curve1dSceneDocument>) -> Curve1d {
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

pub(super) fn color_ramp_from_document(
    document: &ColorRampSceneDocument,
    scene_id: &str,
    entity_id: &str,
    component_kind: &str,
) -> SceneDocumentResult<ColorRamp> {
    Ok(ColorRamp {
        interpolation: match document.interpolation {
            ColorInterpolationSceneDocument::LinearRgb => ColorInterpolation::LinearRgb,
            ColorInterpolationSceneDocument::Step => ColorInterpolation::Step,
        },
        stops: document
            .stops
            .iter()
            .map(|stop| {
                Ok(ColorStop {
                    t: stop.t,
                    color: parse_color_rgba_hex(&stop.color, scene_id, entity_id, component_kind)?,
                })
            })
            .collect::<SceneDocumentResult<Vec<_>>>()?,
    })
}

pub(super) fn parse_color_rgba_hex(
    value: &str,
    scene_id: &str,
    entity_id: &str,
    component_kind: &str,
) -> SceneDocumentResult<ColorRgba> {
    let value = value.trim();
    let hex = value.strip_prefix('#').unwrap_or(value);

    let (r, g, b, a) = match hex.len() {
        6 => (
            parse_hex_channel(&hex[0..2], value, scene_id, entity_id, component_kind)?,
            parse_hex_channel(&hex[2..4], value, scene_id, entity_id, component_kind)?,
            parse_hex_channel(&hex[4..6], value, scene_id, entity_id, component_kind)?,
            255,
        ),
        8 => (
            parse_hex_channel(&hex[0..2], value, scene_id, entity_id, component_kind)?,
            parse_hex_channel(&hex[2..4], value, scene_id, entity_id, component_kind)?,
            parse_hex_channel(&hex[4..6], value, scene_id, entity_id, component_kind)?,
            parse_hex_channel(&hex[6..8], value, scene_id, entity_id, component_kind)?,
        ),
        _ => {
            return Err(SceneDocumentError::Hydration {
                scene_id: scene_id.to_owned(),
                entity_id: entity_id.to_owned(),
                component_kind: component_kind.to_owned(),
                message: format!(
                    "expected albedo color `{value}` to use #RRGGBB or #RRGGBBAA syntax"
                ),
            });
        }
    };

    Ok(ColorRgba::new(
        channel_to_f32(r),
        channel_to_f32(g),
        channel_to_f32(b),
        channel_to_f32(a),
    ))
}

fn parse_hex_channel(
    channel: &str,
    raw_value: &str,
    scene_id: &str,
    entity_id: &str,
    component_kind: &str,
) -> SceneDocumentResult<u8> {
    u8::from_str_radix(channel, 16).map_err(|_| SceneDocumentError::Hydration {
        scene_id: scene_id.to_owned(),
        entity_id: entity_id.to_owned(),
        component_kind: component_kind.to_owned(),
        message: format!("expected albedo color `{raw_value}` to contain only hex digits"),
    })
}

fn channel_to_f32(value: u8) -> f32 {
    f32::from(value) / 255.0
}
