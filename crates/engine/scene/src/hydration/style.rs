use crate::hydration_support::{
    parse_color_rgba_hex, parse_optional_color_rgba_hex, vec2_from_document,
};
use crate::*;

pub(super) fn required_ui_text(
    node: &SceneUiNodeComponentDocument,
    scene_id: &str,
    entity_id: &str,
    component_kind: &str,
    label: &str,
) -> SceneDocumentResult<String> {
    node.text
        .clone()
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| SceneDocumentError::Hydration {
            scene_id: scene_id.to_owned(),
            entity_id: entity_id.to_owned(),
            component_kind: component_kind.to_owned(),
            message: format!("expected UI node to define non-empty `{label}` content"),
        })
}

pub(super) fn ui_style_from_component(
    style: &SceneUiStyleComponentDocument,
    scene_id: &str,
    entity_id: &str,
    component_kind: &str,
) -> SceneDocumentResult<SceneUiStyle> {
    Ok(SceneUiStyle {
        left: style.left,
        top: style.top,
        right: style.right,
        bottom: style.bottom,
        width: style.width,
        height: style.height,
        padding: style.padding,
        gap: style.gap,
        background: parse_optional_color_rgba_hex(
            style.background.as_deref(),
            scene_id,
            entity_id,
            component_kind,
        )?,
        color: parse_optional_color_rgba_hex(
            style.color.as_deref(),
            scene_id,
            entity_id,
            component_kind,
        )?,
        border_color: parse_optional_color_rgba_hex(
            style.border_color.as_deref(),
            scene_id,
            entity_id,
            component_kind,
        )?,
        opacity: style.opacity.map(|value| value.clamp(0.0, 1.0)),
        border_width: style.border_width,
        border_radius: style.border_radius,
        font_size: style.font_size,
        word_wrap: style.word_wrap,
        fit_to_width: style.fit_to_width,
        align: match style.align {
            Some(SceneUiTextAlignComponentDocument::Center) => SceneUiTextAlign::Center,
            Some(SceneUiTextAlignComponentDocument::Start) | None => SceneUiTextAlign::Start,
        },
        blend: style.blend.map(|blend| match blend {
            SceneUiBlendModeComponentDocument::Alpha => SceneUiBlendMode::Alpha,
            SceneUiBlendModeComponentDocument::Additive => SceneUiBlendMode::Additive,
            SceneUiBlendModeComponentDocument::Multiply => SceneUiBlendMode::Multiply,
            SceneUiBlendModeComponentDocument::Screen => SceneUiBlendMode::Screen,
        }),
        text_shadow: style
            .text_shadow
            .as_ref()
            .map(|shadow| {
                Ok(SceneUiTextShadow {
                    color: parse_color_rgba_hex(
                        &shadow.color,
                        scene_id,
                        entity_id,
                        component_kind,
                    )?,
                    offset: vec2_from_document(shadow.offset),
                })
            })
            .transpose()?,
        text_outline: style
            .text_outline
            .as_ref()
            .map(|outline| {
                Ok(SceneUiTextOutline {
                    color: parse_color_rgba_hex(
                        &outline.color,
                        scene_id,
                        entity_id,
                        component_kind,
                    )?,
                    width: outline.width.max(0.0),
                })
            })
            .transpose()?,
        text_glow: style
            .text_glow
            .as_ref()
            .map(|glow| {
                Ok(SceneUiTextGlow {
                    color: parse_color_rgba_hex(&glow.color, scene_id, entity_id, component_kind)?,
                    radius: glow.radius.max(0.0),
                    intensity: glow.intensity.max(0.0),
                    passes: glow.passes.max(1),
                })
            })
            .transpose()?,
    })
}

pub(super) fn ui_event_binding_from_component(
    binding: &SceneUiEventBindingComponentDocument,
) -> SceneUiEventBinding {
    SceneUiEventBinding {
        event: binding.event.clone(),
        payload: binding.payload.clone(),
    }
}

pub fn ui_theme_from_component(
    theme: &SceneUiThemeComponentDocument,
    scene_id: &str,
    entity_id: &str,
    component_kind: &str,
) -> SceneDocumentResult<SceneUiTheme> {
    Ok(SceneUiTheme {
        id: theme.id.clone(),
        palette: SceneUiThemePalette {
            background: parse_color_rgba_hex(
                &theme.palette.background,
                scene_id,
                entity_id,
                component_kind,
            )?,
            surface: parse_color_rgba_hex(
                &theme.palette.surface,
                scene_id,
                entity_id,
                component_kind,
            )?,
            surface_alt: parse_color_rgba_hex(
                &theme.palette.surface_alt,
                scene_id,
                entity_id,
                component_kind,
            )?,
            text: parse_color_rgba_hex(&theme.palette.text, scene_id, entity_id, component_kind)?,
            text_muted: parse_color_rgba_hex(
                &theme.palette.text_muted,
                scene_id,
                entity_id,
                component_kind,
            )?,
            border: parse_color_rgba_hex(
                &theme.palette.border,
                scene_id,
                entity_id,
                component_kind,
            )?,
            accent: parse_color_rgba_hex(
                &theme.palette.accent,
                scene_id,
                entity_id,
                component_kind,
            )?,
            accent_text: parse_color_rgba_hex(
                &theme.palette.accent_text,
                scene_id,
                entity_id,
                component_kind,
            )?,
            danger: parse_color_rgba_hex(
                &theme.palette.danger,
                scene_id,
                entity_id,
                component_kind,
            )?,
            warning: parse_color_rgba_hex(
                &theme.palette.warning,
                scene_id,
                entity_id,
                component_kind,
            )?,
            success: parse_color_rgba_hex(
                &theme.palette.success,
                scene_id,
                entity_id,
                component_kind,
            )?,
        },
        classes: theme
            .classes
            .iter()
            .map(|(name, style)| {
                Ok((
                    name.clone(),
                    ui_style_from_component(style, scene_id, entity_id, component_kind)?,
                ))
            })
            .collect::<SceneDocumentResult<_>>()?,
    })
}
