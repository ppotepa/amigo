use super::*;

pub struct PanelsPlugin;
impl RuntimePlugin for PanelsPlugin {
    fn name(&self) -> &'static str {
        "amigo-panels"
    }
    fn register(&self, registry: &mut ServiceRegistry) -> amigo_core::AmigoResult<()> {
        registry.register(PanelService::default())?;
        registry.register(crate::PresetService::default())?;
        registry.required::<SystemRegistry>()?.register_fn(
            SystemPhase::PreUpdate,
            "panel_commands",
            |runtime| tick_panels(runtime),
        );
        registry.required::<SystemRegistry>()?.register_fn(
            SystemPhase::PreUpdate,
            "panel_embedded_input",
            |runtime| tick_embedded_panel_input(runtime),
        );
        Ok(())
    }
}
pub(super) fn tick_panels(runtime: &Runtime) -> amigo_core::AmigoResult<()> {
    let panels = runtime.required::<PanelService>()?;
    if let (Some(session), Some(mods)) = (
        runtime.resolve::<amigo_session::SceneSessionService>(),
        runtime.resolve::<amigo_modding::ModCatalog>(),
    ) {
        let snapshot = session.snapshot();
        if let Some(doc) = snapshot.loaded_scene_document() {
            if let Some(source) = mods.mod_by_id(&doc.source_mod) {
                let key = format!(
                    "{}:{}:{}",
                    doc.source_mod,
                    doc.scene_id,
                    snapshot.lifecycle_summary().clear_count
                );
                if let Err(e) = panels.load_scene(
                    Some(key),
                    &source.root_path,
                    &source.root_path.join(&doc.relative_path),
                ) {
                    panels.state.lock().unwrap().error = Some(e);
                    panels.report_diagnostics(runtime);
                    return Ok(());
                }
                let project = source
                    .root_path
                    .parent()
                    .and_then(|p| p.parent())
                    .unwrap_or(Path::new("."));
                runtime.required::<crate::PresetService>()?.set_directory(
                    project
                        .join(".amigo/presets")
                        .join(&doc.source_mod)
                        .join(&doc.scene_id),
                );
            }
        } else {
            let _ = panels.load_scene(None, Path::new("."), Path::new("."));
        }
    }
    panels.tick_with_assets(
        runtime.required::<RuntimeControlService>()?.as_ref(),
        runtime.required::<ScriptEventQueue>()?.as_ref(),
        runtime.required::<crate::PresetService>()?.as_ref(),
        runtime.resolve::<amigo_assets::AssetCatalog>().as_deref(),
    );
    panels.report_diagnostics(runtime);
    Ok(())
}
pub(super) fn tick_embedded_panel_input(runtime: &Runtime) -> amigo_core::AmigoResult<()> {
    let Some(viewport) = runtime
        .resolve::<amigo_ui::UiInputViewportState>()
        .and_then(|state| state.get())
    else {
        return Ok(());
    };
    let Some(input) = runtime.resolve::<amigo_ui::UiInputService>() else {
        return Ok(());
    };
    let input = input.snapshot();
    let Some(mouse) = input.mouse_position else {
        return Ok(());
    };
    let panels = runtime.required::<PanelService>()?;
    let controls = runtime.required::<RuntimeControlService>()?;
    let events = runtime.required::<ScriptEventQueue>()?;
    let presets = runtime.required::<crate::PresetService>()?;
    let assets = runtime.resolve::<amigo_assets::AssetCatalog>();
    let snapshots = panels
        .snapshots_with_assets(controls.as_ref(), presets.as_ref(), assets.as_deref())
        .map_err(amigo_core::AmigoError::Message)?;
    let state = panels.state.lock().unwrap();
    let tabs = state.embedded_tabs.clone();
    let collapsed = state.embedded_collapsed.clone();
    let dropdowns = state.embedded_dropdowns.clone();
    let dropdown_scrolls = state.embedded_dropdown_scrolls.clone();
    let scroll_offsets = state.embedded_scroll_offsets.clone();
    drop(state);
    for snapshot in &snapshots {
        panels.set_embedded_hovered(&snapshot.document.id, None);
    }
    if input.mouse_left_released {
        panels.close_embedded_dropdowns();
    }
    for snapshot in snapshots.iter().rev() {
        let overlay = crate::overlay(
            snapshot,
            &tabs,
            &collapsed,
            &Default::default(),
            &dropdowns,
            &dropdown_scrolls,
            &scroll_offsets,
        );
        let layout = build_ui_layout_tree(viewport, &overlay);
        let Some(path) = amigo_ui::hit_test_ui_layout(&layout, mouse.x, mouse.y) else {
            continue;
        };
        let Some(layout_node) = amigo_ui::find_ui_layout_node(&layout, &path) else {
            continue;
        };
        if input.mouse_wheel_y.abs() > f32::EPSILON
            && !expanded_dropdown_owns_wheel(&layout_node.node.kind)
        {
            if let Some(max_offset) = embedded_scroll_area_max_offset_at(&layout, mouse.x, mouse.y)
            {
                panels.set_embedded_scroll_offset(
                    &snapshot.document.id,
                    scroll_offsets
                        .get(&snapshot.document.id)
                        .copied()
                        .unwrap_or_default()
                        - input.mouse_wheel_y * 36.0,
                    max_offset,
                );
                break;
            }
        }
        let Some(id) = layout_node.node.id.as_deref() else {
            continue;
        };
        let hovered = crate::choice_value_for_id(snapshot, id)
            .is_some()
            .then(|| id.to_owned());
        panels.set_embedded_hovered(&snapshot.document.id, hovered);
        if input.mouse_left_released {
            if let Some((control, value)) = crate::choice_value_for_id(snapshot, id) {
                panels
                    .apply_interaction(
                        PanelInteraction::Edit {
                            panel_id: snapshot.document.id.clone(),
                            generation: snapshot.generation,
                            revision: snapshot.revision,
                            control,
                            value: amigo_runtime_control::ControlValue::String(value),
                        },
                        controls.as_ref(),
                        events.as_ref(),
                    )
                    .map_err(amigo_core::AmigoError::Message)?;
                break;
            }
        }
        let Some(node) = crate::node_by_id(snapshot, id) else {
            continue;
        };
        if node.kind == amigo_scene::SceneUiNodeTypeComponentDocument::GroupBox
            && input.mouse_left_released
        {
            let value = !crate::group_is_collapsed(snapshot, node, &collapsed);
            panels.set_embedded_collapsed(&snapshot.document.id, id, value);
            break;
        }
        if let UiOverlayNodeKind::Dropdown {
            options,
            expanded,
            scroll_offset,
            ..
        } = &layout_node.node.kind
        {
            if *expanded && input.mouse_wheel_y.abs() > f32::EPSILON {
                panels.set_embedded_dropdown_scroll(
                    &snapshot.document.id,
                    id,
                    *scroll_offset - input.mouse_wheel_y * 0.65,
                    options.len(),
                );
                break;
            }
            if input.mouse_left_released {
                if !expanded {
                    panels.set_embedded_dropdown(&snapshot.document.id, id, true);
                } else if let Some(value) =
                    dropdown_value_from_mouse(layout_node.rect, options, *scroll_offset, mouse.y)
                {
                    panels
                        .apply_interaction(
                            PanelInteraction::Edit {
                                panel_id: snapshot.document.id.clone(),
                                generation: snapshot.generation,
                                revision: snapshot.revision,
                                control: id.to_owned(),
                                value: amigo_runtime_control::ControlValue::String(value),
                            },
                            controls.as_ref(),
                            events.as_ref(),
                        )
                        .map_err(amigo_core::AmigoError::Message)?;
                }
            }
            break;
        }
        let interaction = match &layout_node.node.kind {
            UiOverlayNodeKind::TabView { tabs, .. } if input.mouse_left_released => {
                amigo_overlay_api::tab_view_tab_from_mouse(
                    layout_node.rect,
                    &layout_node.node,
                    tabs,
                    mouse.x,
                    mouse.y,
                )
                .map(|tab| {
                    panels.set_embedded_tab(&snapshot.document.id, id, tab);
                    return None;
                })
                .flatten()
            }
            UiOverlayNodeKind::Button { .. } if input.mouse_left_released => {
                Some(PanelInteraction::Click {
                    panel_id: snapshot.document.id.clone(),
                    generation: snapshot.generation,
                    revision: snapshot.revision,
                    control: id.into(),
                })
            }
            UiOverlayNodeKind::Toggle { checked, .. } if input.mouse_left_released => {
                crate::editable_value(snapshot, node).map(|_| PanelInteraction::Edit {
                    panel_id: snapshot.document.id.clone(),
                    generation: snapshot.generation,
                    revision: snapshot.revision,
                    control: id.into(),
                    value: amigo_runtime_control::ControlValue::Bool(!checked),
                })
            }
            UiOverlayNodeKind::OptionSet {
                selected, options, ..
            } if input.mouse_left_released => {
                crate::editable_value(snapshot, node).and_then(|_| {
                    next_option(options, selected).map(|value| PanelInteraction::Edit {
                        panel_id: snapshot.document.id.clone(),
                        generation: snapshot.generation,
                        revision: snapshot.revision,
                        control: id.into(),
                        value: amigo_runtime_control::ControlValue::String(value),
                    })
                })
            }
            UiOverlayNodeKind::Slider { min, max, step, .. } if input.mouse_left_down => {
                crate::editable_value(snapshot, node).and_then(|property| {
                    let width = layout_node.rect.width;
                    (width > f32::EPSILON).then(|| {
                        let t = ((mouse.x - layout_node.rect.x) / width).clamp(0.0, 1.0);
                        let raw = min + (max - min) * t;
                        let value = (raw / step.max(f32::EPSILON)).round() * step.max(f32::EPSILON);
                        let value = match property.value {
                            amigo_runtime_control::ControlValue::I64(_) => {
                                amigo_runtime_control::ControlValue::I64(value.round() as i64)
                            }
                            amigo_runtime_control::ControlValue::U64(_) => {
                                amigo_runtime_control::ControlValue::U64(
                                    value.max(0.0).round() as u64
                                )
                            }
                            _ => amigo_runtime_control::ControlValue::F64(value as f64),
                        };
                        PanelInteraction::Edit {
                            panel_id: snapshot.document.id.clone(),
                            generation: snapshot.generation,
                            revision: snapshot.revision,
                            control: id.into(),
                            value,
                        }
                    })
                })
            }
            _ => None,
        };
        if let Some(interaction) = interaction {
            panels
                .apply_interaction(interaction, controls.as_ref(), events.as_ref())
                .map_err(amigo_core::AmigoError::Message)?;
        }
        break;
    }
    Ok(())
}
pub(super) fn next_option(options: &[String], selected: &str) -> Option<String> {
    (!options.is_empty()).then(|| {
        let current = options
            .iter()
            .position(|option| option == selected)
            .unwrap_or(0);
        options[(current + 1) % options.len()].clone()
    })
}

pub(super) fn expanded_dropdown_owns_wheel(kind: &UiOverlayNodeKind) -> bool {
    matches!(kind, UiOverlayNodeKind::Dropdown { expanded: true, .. })
}

pub(super) fn embedded_scroll_area_max_offset_at(
    layout: &amigo_overlay_api::UiLayoutNode,
    mouse_x: f32,
    mouse_y: f32,
) -> Option<f32> {
    let contains = mouse_x >= layout.rect.x
        && mouse_x <= layout.rect.x + layout.rect.width
        && mouse_y >= layout.rect.y
        && mouse_y <= layout.rect.y + layout.rect.height;
    if !contains {
        return None;
    }
    if let UiOverlayNodeKind::ScrollArea { .. } = layout.node.kind {
        let content_bottom = layout
            .children
            .iter()
            .map(|child| child.rect.y + child.rect.height)
            .fold(layout.rect.y + layout.rect.height, f32::max);
        return layout
            .node
            .id
            .as_deref()
            .map(|_| (content_bottom - (layout.rect.y + layout.rect.height)).max(0.0));
    }
    layout
        .children
        .iter()
        .find_map(|child| embedded_scroll_area_max_offset_at(child, mouse_x, mouse_y))
}

pub(super) fn dropdown_value_from_mouse(
    rect: amigo_overlay_api::UiRect,
    options: &[String],
    scroll_offset: f32,
    mouse_y: f32,
) -> Option<String> {
    let row_height = 38.0_f32.min(rect.height.max(0.0));
    if row_height <= f32::EPSILON {
        return None;
    }
    let row = ((mouse_y - rect.y) / row_height).floor();
    let index = (scroll_offset + row - 1.0).floor();
    (row >= 1.0 && index.is_finite() && index >= 0.0)
        .then(|| options.get(index as usize).cloned())
        .flatten()
}
