use std::collections::BTreeMap;

use amigo_overlay_api::{
    UiOverlayCurvePoint, UiOverlayDocument, UiOverlayLayer, UiOverlayNode, UiOverlayNodeKind,
    UiOverlayStyle, UiOverlayTab, UiOverlayTextGlow, UiOverlayTextOutline, UiOverlayTextShadow,
    UiOverlayViewport, UiOverlayViewportScaling,
};

use crate::{UiEventBinding, UiStateSnapshot, UiTextAlign, UiTheme, UiViewportScaling};

use super::ResolvedUiOverlayDocument;

pub(super) fn resolve_ui_overlay_document(
    entity_name: &str,
    document: &crate::UiDocument,
    snapshot: &UiStateSnapshot,
    active_theme: Option<&UiTheme>,
) -> Option<ResolvedUiOverlayDocument> {
    let root_segment = document
        .root
        .id
        .clone()
        .unwrap_or_else(|| "root".to_owned());
    let root_path = format!("{entity_name}.{root_segment}");
    let mut click_bindings = BTreeMap::new();
    let mut change_bindings = BTreeMap::new();
    let root = resolve_ui_overlay_node(
        &document.root,
        &root_path,
        snapshot,
        active_theme,
        &mut click_bindings,
        &mut change_bindings,
    )?;
    Some(ResolvedUiOverlayDocument {
        overlay: UiOverlayDocument {
            entity_name: entity_name.to_owned(),
            layer: match document.target.layer() {
                crate::UiLayer::Background => UiOverlayLayer::Background,
                crate::UiLayer::Hud => UiOverlayLayer::Hud,
                crate::UiLayer::Menu => UiOverlayLayer::Menu,
                crate::UiLayer::Debug => UiOverlayLayer::Debug,
            },
            viewport: match document.target {
                crate::UiTarget::ScreenSpace { viewport, .. } => {
                    viewport.map(|viewport| UiOverlayViewport {
                        width: viewport.width,
                        height: viewport.height,
                        scaling: match viewport.scaling {
                            UiViewportScaling::Expand => UiOverlayViewportScaling::Expand,
                            UiViewportScaling::Fixed => UiOverlayViewportScaling::Fixed,
                            UiViewportScaling::Fit => UiOverlayViewportScaling::Fit,
                        },
                    })
                }
            },
            root,
        },
        click_bindings,
        change_bindings,
    })
}

fn resolve_ui_overlay_node(
    node: &crate::UiNode,
    path: &str,
    snapshot: &UiStateSnapshot,
    active_theme: Option<&UiTheme>,
    click_bindings: &mut BTreeMap<String, UiEventBinding>,
    change_bindings: &mut BTreeMap<String, UiEventBinding>,
) -> Option<UiOverlayNode> {
    if !snapshot
        .visibility_overrides
        .get(path)
        .copied()
        .unwrap_or(true)
    {
        return None;
    }
    let kind = match &node.kind {
        crate::UiNodeKind::Panel => UiOverlayNodeKind::Panel,
        crate::UiNodeKind::GroupBox { label, font } => UiOverlayNodeKind::GroupBox {
            label: snapshot
                .text_overrides
                .get(path)
                .cloned()
                .unwrap_or_else(|| label.clone()),
            font: font.clone(),
        },
        crate::UiNodeKind::Row => UiOverlayNodeKind::Row,
        crate::UiNodeKind::Column => UiOverlayNodeKind::Column,
        crate::UiNodeKind::Stack => UiOverlayNodeKind::Stack,
        crate::UiNodeKind::Text { content, font } => UiOverlayNodeKind::Text {
            content: snapshot
                .text_overrides
                .get(path)
                .cloned()
                .unwrap_or_else(|| content.clone()),
            font: font.clone(),
        },
        crate::UiNodeKind::Button { text, font } => UiOverlayNodeKind::Button {
            text: snapshot
                .text_overrides
                .get(path)
                .cloned()
                .unwrap_or_else(|| text.clone()),
            font: font.clone(),
        },
        crate::UiNodeKind::ProgressBar { value } => UiOverlayNodeKind::ProgressBar {
            value: snapshot
                .value_overrides
                .get(path)
                .copied()
                .unwrap_or(*value),
        },
        crate::UiNodeKind::Slider {
            value,
            min,
            max,
            step,
        } => UiOverlayNodeKind::Slider {
            value: snapshot
                .value_overrides
                .get(path)
                .copied()
                .unwrap_or(*value),
            min: *min,
            max: *max,
            step: *step,
        },
        crate::UiNodeKind::Toggle {
            checked,
            text,
            font,
        } => UiOverlayNodeKind::Toggle {
            checked: snapshot
                .value_overrides
                .get(path)
                .map(|value| *value >= 0.5)
                .unwrap_or(*checked),
            text: text.clone(),
            font: font.clone(),
        },
        crate::UiNodeKind::OptionSet {
            selected,
            options,
            font,
        } => UiOverlayNodeKind::OptionSet {
            selected: snapshot
                .selected_overrides
                .get(path)
                .cloned()
                .unwrap_or_else(|| selected.clone()),
            options: snapshot
                .options_overrides
                .get(path)
                .cloned()
                .unwrap_or_else(|| options.clone()),
            font: font.clone(),
        },
        crate::UiNodeKind::Dropdown {
            selected,
            options,
            font,
        } => UiOverlayNodeKind::Dropdown {
            selected: snapshot
                .selected_overrides
                .get(path)
                .cloned()
                .unwrap_or_else(|| selected.clone()),
            options: snapshot
                .options_overrides
                .get(path)
                .cloned()
                .unwrap_or_else(|| options.clone()),
            expanded: snapshot
                .expanded_overrides
                .get(path)
                .copied()
                .unwrap_or(false),
            scroll_offset: snapshot
                .dropdown_scroll_offsets
                .get(path)
                .copied()
                .unwrap_or(0.0),
            font: font.clone(),
        },
        crate::UiNodeKind::TabView {
            selected,
            tabs,
            font,
        } => UiOverlayNodeKind::TabView {
            selected: snapshot
                .selected_overrides
                .get(path)
                .cloned()
                .unwrap_or_else(|| selected.clone()),
            tabs: tabs
                .iter()
                .map(|tab| UiOverlayTab {
                    id: tab.id.clone(),
                    label: tab.label.clone(),
                })
                .collect(),
            font: font.clone(),
        },
        crate::UiNodeKind::ColorPickerRgb { color } => UiOverlayNodeKind::ColorPickerRgb {
            color: snapshot
                .color_overrides
                .get(path)
                .copied()
                .unwrap_or(*color),
        },
        crate::UiNodeKind::CurveEditor { points } => UiOverlayNodeKind::CurveEditor {
            points: snapshot
                .curve_overrides
                .get(path)
                .cloned()
                .unwrap_or_else(|| points.clone())
                .into_iter()
                .map(|point| UiOverlayCurvePoint {
                    t: point.t,
                    value: point.value,
                })
                .collect(),
        },
        crate::UiNodeKind::Spacer => UiOverlayNodeKind::Spacer,
    };

    let mut children = Vec::new();
    for (index, child) in node.children.iter().enumerate() {
        let segment = child
            .id
            .clone()
            .unwrap_or_else(|| format!("{}-{index}", child.kind.label()));
        let child_path = format!("{path}.{segment}");
        if let Some(child) = resolve_ui_overlay_node(
            child,
            &child_path,
            snapshot,
            active_theme,
            click_bindings,
            change_bindings,
        ) {
            children.push(child);
        }
    }
    if let Some(binding) = node.events.on_click.as_ref() {
        click_bindings.insert(path.to_owned(), binding.clone());
    }
    if let Some(binding) = node.events.on_change.as_ref() {
        change_bindings.insert(path.to_owned(), binding.clone());
    }

    Some(UiOverlayNode {
        id: node.id.clone(),
        kind,
        style: resolve_style(
            active_theme,
            node.style_class.as_deref(),
            &node.style,
            path,
            snapshot,
        ),
        children,
    })
}

fn resolve_style(
    active_theme: Option<&UiTheme>,
    style_class: Option<&str>,
    style: &crate::UiStyle,
    path: &str,
    snapshot: &UiStateSnapshot,
) -> UiOverlayStyle {
    let mut merged = active_theme
        .and_then(|theme| style_class.and_then(|style_class| theme.classes.get(style_class)))
        .cloned()
        .unwrap_or_default();
    merged.left = style.left.or(merged.left);
    merged.top = style.top.or(merged.top);
    merged.right = style.right.or(merged.right);
    merged.bottom = style.bottom.or(merged.bottom);
    merged.width = style.width.or(merged.width);
    merged.height = style.height.or(merged.height);
    merged.background = style.background.or(merged.background);
    merged.color = style.color.or(merged.color);
    merged.border_color = style.border_color.or(merged.border_color);
    merged.opacity = style.opacity.or(merged.opacity);
    merged.blend = style.blend.or(merged.blend);
    merged.text_shadow = style.text_shadow.or(merged.text_shadow);
    merged.text_outline = style.text_outline.or(merged.text_outline);
    merged.text_glow = style.text_glow.or(merged.text_glow);

    let default_style = crate::UiStyle::default();
    if style.padding != default_style.padding {
        merged.padding = style.padding;
    }
    if style.gap != default_style.gap {
        merged.gap = style.gap;
    }
    if style.border_width != default_style.border_width {
        merged.border_width = style.border_width;
    }
    if style.border_radius != default_style.border_radius {
        merged.border_radius = style.border_radius;
    }
    if style.font_size != default_style.font_size {
        merged.font_size = style.font_size;
    }
    if style.word_wrap != default_style.word_wrap {
        merged.word_wrap = style.word_wrap;
    }
    if style.fit_to_width != default_style.fit_to_width {
        merged.fit_to_width = style.fit_to_width;
    }
    if style.align != default_style.align {
        merged.align = style.align;
    }

    if let Some(height) = snapshot.height_overrides.get(path).copied() {
        merged.height = Some(height);
    }
    let opacity = merged.opacity.unwrap_or(1.0).clamp(0.0, 1.0);
    let mut overlay = UiOverlayStyle {
        left: merged.left,
        top: merged.top,
        right: merged.right,
        bottom: merged.bottom,
        width: merged.width,
        height: merged.height,
        fill_height: false,
        padding: merged.padding,
        gap: merged.gap,
        background: merged
            .background
            .map(|color| color_with_alpha_mul(color, opacity)),
        color: merged
            .color
            .map(|color| color_with_alpha_mul(color, opacity)),
        border_color: merged
            .border_color
            .map(|color| color_with_alpha_mul(color, opacity)),
        opacity,
        border_width: merged.border_width,
        border_radius: merged.border_radius,
        font_size: merged.font_size,
        word_wrap: merged.word_wrap,
        fit_to_width: merged.fit_to_width,
        text_anchor: match merged.align {
            UiTextAlign::Start => amigo_overlay_api::UiTextAnchor::TopLeft,
            UiTextAlign::Center => amigo_overlay_api::UiTextAnchor::Center,
        },
        text_shadow: merged.text_shadow.map(|shadow| UiOverlayTextShadow {
            color: color_with_alpha_mul(shadow.color, opacity),
            offset: shadow.offset,
        }),
        text_outline: merged.text_outline.map(|outline| UiOverlayTextOutline {
            color: color_with_alpha_mul(outline.color, opacity),
            width: outline.width,
        }),
        text_glow: merged.text_glow.map(|glow| UiOverlayTextGlow {
            color: color_with_alpha_mul(glow.color, opacity),
            radius: glow.radius,
            intensity: glow.intensity,
            passes: glow.passes,
        }),
        preview_triangles: vec![],
    };
    if let Some(color) = snapshot.color_overrides.get(path).copied() {
        overlay.color = Some(color);
    }
    if let Some(background) = snapshot.background_overrides.get(path).copied() {
        overlay.background = Some(background);
    }
    overlay
}

fn color_with_alpha_mul(color: amigo_math::ColorRgba, opacity: f32) -> amigo_math::ColorRgba {
    amigo_math::ColorRgba::new(color.r, color.g, color.b, color.a * opacity.clamp(0.0, 1.0))
}
