use super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn right_panel(
    runtime: &Runtime,
    layout: EditorLayout,
    _graph: &AuthoringSceneGraph,
    selected: Option<&AuthoringNode>,
    state: &IngameEditorState,
    properties_scroll: f32,
    hit_targets: &mut Vec<EditorHitTarget>,
    stats: &mut OverlayStats,
) -> UiOverlayNode {
    right_properties_panel(
        runtime,
        layout,
        selected,
        state,
        properties_scroll,
        hit_targets,
        stats,
    )
}

pub(super) fn right_properties_panel(
    runtime: &Runtime,
    layout: EditorLayout,
    selected: Option<&AuthoringNode>,
    state: &IngameEditorState,
    properties_scroll: f32,
    hit_targets: &mut Vec<EditorHitTarget>,
    stats: &mut OverlayStats,
) -> UiOverlayNode {
    right_properties_panel_for_panel(
        runtime,
        "editor-properties",
        layout.right_panel,
        selected,
        state,
        properties_scroll,
        hit_targets,
        stats,
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn right_properties_panel_for_panel(
    runtime: &Runtime,
    id: &str,
    panel_layout: EditorPanelLayout,
    selected: Option<&AuthoringNode>,
    state: &IngameEditorState,
    properties_scroll: f32,
    hit_targets: &mut Vec<EditorHitTarget>,
    stats: &mut OverlayStats,
) -> UiOverlayNode {
    let mut node = panel(id, panel_layout.rect);
    let Some(selected) = selected else {
        node.children
            .push(text("editor-properties-empty", "Select an object", 13.0));
        node.children.push(text(
            "editor-properties-empty-hint",
            "Click a Scene Graph item or viewport object",
            10.0,
        ));
        return node;
    };

    let panel = filter_property_panel_for_view(
        build_panel_with_overrides_for_runtime(runtime, selected, |property_id| {
            state.override_value(property_id)
        }),
        InspectorViewMode::Primary,
    );
    node.children
        .push(text("editor-properties-title", panel.title.clone(), 14.0));

    if panel.groups.is_empty() {
        node.children.push(text(
            "editor-properties-no-controls",
            "No descriptor-backed controls for this selection",
            11.0,
        ));
        return node;
    }

    let mut scroll = properties_scroll_layout_for_panel(&panel_layout, properties_scroll);
    let mut property_rows = 0usize;
    for group in panel.groups {
        property_rows += 1;
        if scroll.is_visible() {
            node.children
                .push(text(format!("group:{}", group.title), group.title, 12.0));
            scroll.advance_rendered();
        } else {
            scroll.advance_virtual();
        }

        for row in group.properties {
            property_rows += property_visual_row_count(&row.editor);
            push_property_row(
                &mut node.children,
                &panel_layout,
                &mut scroll,
                row,
                hit_targets,
            );
        }
    }
    let visible_rows = ((panel_layout.content_rect.height - ROW_H * 3.0) / (ROW_H + 4.0)).max(0.0);
    stats.properties_scroll_max = ((property_rows as f32 - visible_rows).max(0.0)) * (ROW_H + 4.0);

    node
}

pub(super) fn property_visual_row_count(
    editor: &amigo_editor_authoring::AuthoringPropertyEditor,
) -> usize {
    if is_slider(editor).is_some() { 2 } else { 1 }
}

pub(super) fn property_label(row: &AuthoringProperty) -> String {
    let tags = if row.display.tags.is_empty() {
        String::new()
    } else {
        format!(" {}", format_property_tags(&row.display.tags))
    };
    format!("{}{}", row.label, tags)
}

pub(super) fn property_value_suffix(row: &AuthoringProperty) -> String {
    if let Some(value) = as_number(&row.value) {
        return format!(" = {}", display_number_with_hints(value, &row.hints));
    }
    String::new()
}

pub(super) fn source_scalar(row: &AuthoringProperty) -> Option<EditorSourceScalar> {
    let expected = row.source_value.clone()?;
    let supported = match &expected {
        serde_yaml::Value::Bool(_) | serde_yaml::Value::String(_) => true,
        serde_yaml::Value::Number(number) => {
            number.as_i64().is_none() && number.as_u64().is_none() && number.as_f64().is_some()
        }
        _ => false,
    };
    if !supported || row.source_file.is_empty() || row.yaml_pointer.is_empty() {
        return None;
    }
    Some(EditorSourceScalar {
        source_file: row.source_file.clone(),
        yaml_pointer: row.yaml_pointer.clone(),
        expected,
    })
}

pub(super) fn push_property_row(
    children: &mut Vec<UiOverlayNode>,
    panel_layout: &EditorPanelLayout,
    scroll: &mut EditorScrollLayout,
    row: AuthoringProperty,
    hit_targets: &mut Vec<EditorHitTarget>,
) {
    let row_id = format!("property:{}", row.id);
    let interactive = property_has_editable_hit_target(&row);
    let source_scalar = source_scalar(&row);
    if let (Some((min, max, step)), Some(value)) = (is_slider(&row.editor), as_number(&row.value)) {
        if scroll.is_visible() {
            children.push(text(
                format!("label:{}", row.id),
                format!("{}{}", property_label(&row), property_value_suffix(&row)),
                11.0,
            ));
            scroll.advance_rendered();
        } else {
            scroll.advance_virtual();
        }
        if scroll.is_visible() {
            let row_rect = property_row_rect_for_panel(panel_layout, scroll.render_y, ROW_H);
            children.push(slider_node(row_id.clone(), value, min, max, step));
            if interactive {
                hit_targets.push(EditorHitTarget {
                    id: row_id,
                    rect: row_rect,
                    action: EditorHitAction::Slider {
                        property_id: row.id,
                        target: row.binding,
                        source: source_scalar.clone(),
                        min,
                        max,
                        current: value,
                    },
                });
            }
            scroll.advance_rendered();
        } else {
            scroll.advance_virtual();
        }
        return;
    }
    if scroll.is_visible() {
        let row_rect = property_row_rect_for_panel(panel_layout, scroll.render_y, ROW_H);
        match &row.editor {
            amigo_editor_authoring::AuthoringPropertyEditor::Toggle => {
                if let Some(value) = as_bool(&row.value) {
                    children.push(toggle_node(row_id.clone(), value, property_label(&row)));
                    if interactive {
                        hit_targets.push(EditorHitTarget {
                            id: row_id,
                            rect: row_rect,
                            action: EditorHitAction::Toggle {
                                property_id: row.id,
                                target: row.binding,
                                source: source_scalar.clone(),
                                current: value,
                            },
                        });
                    }
                } else {
                    children.push(text(
                        row_id.clone(),
                        display_text(&property_label(&row), &row.value),
                        11.0,
                    ));
                }
            }
            amigo_editor_authoring::AuthoringPropertyEditor::Number => {
                let label = display_text(&property_label(&row), &row.value);
                children.push(text(row_id.clone(), label, 11.0));
                if interactive && let Some(value) = as_number(&row.value) {
                    let next = next_number_value(value, &row);
                    hit_targets.push(EditorHitTarget {
                        id: row_id,
                        rect: row_rect,
                        action: EditorHitAction::NumberCommit {
                            property_id: row.id,
                            target: row.binding,
                            source: source_scalar.clone(),
                            value: next,
                        },
                    });
                }
            }
            amigo_editor_authoring::AuthoringPropertyEditor::Enum { options } => {
                let label = display_text(&property_label(&row), &row.value);
                children.push(text(row_id.clone(), label, 11.0));
                if interactive && let Some(next) = next_enum_value(&row.value, options) {
                    hit_targets.push(EditorHitTarget {
                        id: row_id,
                        rect: row_rect,
                        action: EditorHitAction::EnumSelect {
                            property_id: row.id,
                            target: row.binding,
                            source: source_scalar.clone(),
                            value: next,
                        },
                    });
                }
            }
            amigo_editor_authoring::AuthoringPropertyEditor::Text => {
                children.push(text(
                    row_id.clone(),
                    display_text(&property_label(&row), &row.value),
                    11.0,
                ));
            }
            amigo_editor_authoring::AuthoringPropertyEditor::AssetPicker { .. } => {
                children.push(text(
                    row_id.clone(),
                    display_text(&property_label(&row), &row.value),
                    11.0,
                ));
            }
            _ => {
                children.push(text(
                    row_id.clone(),
                    display_text(&property_label(&row), &row.value),
                    11.0,
                ));
            }
        }
        scroll.advance_rendered();
    } else {
        scroll.advance_virtual();
    }
}

pub(super) fn build_inspector_dock_document(
    runtime: &Runtime,
    viewport: UiViewportSize,
    selected: Option<&AuthoringNode>,
    snapshot: &IngameEditorSnapshot,
    state: &IngameEditorState,
    hit_targets: &mut Vec<EditorHitTarget>,
    stats: &mut OverlayStats,
) -> UiOverlayDocument {
    let dock = inspector_dock_panel(viewport);
    UiOverlayDocument {
        entity_name: "amigo-ingame-editor-inspector".to_owned(),
        layer: UiOverlayLayer::Debug,
        viewport: Some(UiOverlayViewport {
            width: viewport.width,
            height: viewport.height,
            scaling: UiOverlayViewportScaling::Expand,
        }),
        root: UiOverlayNode {
            id: Some("editor-inspector-dock-root".to_owned()),
            kind: UiOverlayNodeKind::Stack,
            style: UiOverlayStyle {
                width: Some(viewport.width),
                height: Some(viewport.height),
                ..UiOverlayStyle::default()
            },
            children: vec![right_properties_panel_for_panel(
                runtime,
                "editor-inspector-dock",
                dock,
                selected,
                state,
                snapshot.properties_scroll,
                hit_targets,
                stats,
            )],
        },
    }
}

pub(crate) fn property_has_editable_hit_target(row: &AuthoringProperty) -> bool {
    matches!(
        row.display.apply_mode,
        AuthoringPropertyApplyMode::Live | AuthoringPropertyApplyMode::Mock
    ) && row.binding.is_some()
        && !row.read_only
        && matches!(
            row.editor,
            amigo_editor_authoring::AuthoringPropertyEditor::Slider { .. }
                | amigo_editor_authoring::AuthoringPropertyEditor::Toggle
                | amigo_editor_authoring::AuthoringPropertyEditor::Number
                | amigo_editor_authoring::AuthoringPropertyEditor::Enum { .. }
        )
}

pub(super) fn text_value(value: &amigo_editor_authoring::AuthoringPropertyValue) -> Option<String> {
    match value {
        amigo_editor_authoring::AuthoringPropertyValue::Text(value)
        | amigo_editor_authoring::AuthoringPropertyValue::AssetRef(value)
        | amigo_editor_authoring::AuthoringPropertyValue::Enum(value)
        | amigo_editor_authoring::AuthoringPropertyValue::Color(value) => Some(value.clone()),
        _ => None,
    }
}

pub(super) fn next_enum_value(
    value: &amigo_editor_authoring::AuthoringPropertyValue,
    options: &[String],
) -> Option<String> {
    let current = text_value(value)?;
    if options.is_empty() {
        return None;
    }
    let index = options.iter().position(|option| option == &current);
    Some(options[(index.map(|i| i + 1).unwrap_or(0)) % options.len()].clone())
}

pub(super) fn next_number_value(current: f32, row: &AuthoringProperty) -> f32 {
    let Some(number) = &row.hints.number else {
        return current + 1.0;
    };
    let step = number.step.unwrap_or(1.0);
    let mut next = current + step;
    if let Some(max) = number.max
        && next > max
    {
        next = number.min.unwrap_or(max);
    }
    if let Some(min) = number.min {
        next = next.max(min);
    }
    next
}
