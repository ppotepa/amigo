//! Shared hydration helpers for scene document owners.
//!
//! Plugins and engine crates that hydrate their own components import these
//! instead of keeping private copies of the document-to-runtime conversions.

use amigo_fx::{ColorInterpolation, ColorRamp, ColorStop};
use amigo_math::{ColorRgba, Curve1d, CurvePoint1d, Transform2, Transform3, Vec2, Vec3};

use crate::{
    ColorInterpolationSceneDocument, ColorRampSceneDocument, Curve1dSceneDocument,
    SceneDocumentError, SceneDocumentResult, SceneEntityDocument, SceneTransform2Document,
    SceneTransform3Document, SceneVec2Document, SceneVec3Document,
};

pub fn vec2_from_document(value: SceneVec2Document) -> Vec2 {
    Vec2::new(value.x, value.y)
}

pub fn vec3_from_document(value: SceneVec3Document) -> Vec3 {
    Vec3::new(value.x, value.y, value.z)
}

/// Entity transform as authored: the 2D transform when present, otherwise the
/// 3D transform projected to 2D, otherwise identity.
pub fn transform2_for_entity(entity: &SceneEntityDocument) -> Transform2 {
    entity
        .transform2
        .map(transform2_from_document)
        .or_else(|| entity.transform3.map(transform2_from_transform3_document))
        .unwrap_or_default()
}

pub fn transform2_from_document(document: SceneTransform2Document) -> Transform2 {
    Transform2 {
        translation: vec2_from_document(document.translation),
        rotation_radians: document.rotation_radians,
        scale: vec2_from_document(document.scale),
    }
}

pub fn transform2_from_transform3_document(document: SceneTransform3Document) -> Transform2 {
    Transform2 {
        translation: Vec2::new(document.translation.x, document.translation.y),
        rotation_radians: document.rotation_euler.z,
        scale: Vec2::new(document.scale.x, document.scale.y),
    }
}

/// Entity transform as authored: the 3D transform when present, otherwise the
/// 2D transform lifted into 3D, otherwise identity.
pub fn transform3_for_entity(entity: &SceneEntityDocument) -> Transform3 {
    entity
        .transform3
        .map(transform3_from_document)
        .or_else(|| entity.transform2.map(transform3_from_transform2_document))
        .unwrap_or_default()
}

pub fn transform3_from_document(document: SceneTransform3Document) -> Transform3 {
    Transform3 {
        translation: vec3_from_document(document.translation),
        rotation_euler: vec3_from_document(document.rotation_euler),
        scale: vec3_from_document(document.scale),
    }
}

pub fn transform3_from_transform2_document(document: SceneTransform2Document) -> Transform3 {
    Transform3 {
        translation: Vec3::new(document.translation.x, document.translation.y, 0.0),
        rotation_euler: Vec3::new(0.0, 0.0, document.rotation_radians),
        scale: Vec3::new(document.scale.x, document.scale.y, 1.0),
    }
}

pub fn curve1d_from_optional_document(document: Option<&Curve1dSceneDocument>) -> Curve1d {
    document
        .map(curve1d_from_document)
        .unwrap_or(Curve1d::Linear)
}

pub fn curve1d_from_document(document: &Curve1dSceneDocument) -> Curve1d {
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

pub fn color_ramp_from_document(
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

pub fn parse_optional_color_rgba_hex(
    value: Option<&str>,
    scene_id: &str,
    entity_id: &str,
    component_kind: &str,
) -> SceneDocumentResult<Option<ColorRgba>> {
    value
        .map(|value| parse_color_rgba_hex(value, scene_id, entity_id, component_kind))
        .transpose()
}

/// Parses `#RRGGBB` / `#RRGGBBAA`; errors name the value as an "albedo color".
pub fn parse_color_rgba_hex(
    value: &str,
    scene_id: &str,
    entity_id: &str,
    component_kind: &str,
) -> SceneDocumentResult<ColorRgba> {
    parse_color_rgba_hex_labeled(value, scene_id, entity_id, component_kind, "albedo color")
}

/// Same as [`parse_color_rgba_hex`], with `label` naming the value in errors.
pub fn parse_color_rgba_hex_labeled(
    value: &str,
    scene_id: &str,
    entity_id: &str,
    component_kind: &str,
    label: &str,
) -> SceneDocumentResult<ColorRgba> {
    let value = value.trim();
    let hex = value.strip_prefix('#').unwrap_or(value);
    let hydration_error = |message: String| SceneDocumentError::Hydration {
        scene_id: scene_id.to_owned(),
        entity_id: entity_id.to_owned(),
        component_kind: component_kind.to_owned(),
        message,
    };
    let channel = |range: std::ops::Range<usize>| {
        u8::from_str_radix(&hex[range], 16).map_err(|_| {
            hydration_error(format!(
                "expected {label} `{value}` to contain only hex digits"
            ))
        })
    };

    let (r, g, b, a) = match hex.len() {
        6 => (channel(0..2)?, channel(2..4)?, channel(4..6)?, 255),
        8 => (
            channel(0..2)?,
            channel(2..4)?,
            channel(4..6)?,
            channel(6..8)?,
        ),
        _ => {
            return Err(hydration_error(format!(
                "expected {label} `{value}` to use #RRGGBB or #RRGGBBAA syntax"
            )));
        }
    };

    Ok(ColorRgba::new(
        f32::from(r) / 255.0,
        f32::from(g) / 255.0,
        f32::from(b) / 255.0,
        f32::from(a) / 255.0,
    ))
}
