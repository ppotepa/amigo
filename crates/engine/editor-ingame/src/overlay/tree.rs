use super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn left_tree_panel(
    layout: EditorLayout,
    graph: &AuthoringSceneGraph,
    selected_node_id: Option<&str>,
    tree_scroll: f32,
    tree_filter: &str,
    hit_targets: &mut Vec<EditorHitTarget>,
    state: &IngameEditorState,
    stats: &mut OverlayStats,
) -> UiOverlayNode {
    let mut node = panel("editor-left-tree", layout.left_panel.rect);
    let snapshot = state.snapshot();
    let title = match snapshot.tree_mode {
        EditorTreeMode::Scene => "SCENE GRAPH",
        EditorTreeMode::Stack => "RENDER STACK",
        EditorTreeMode::RawYaml => "RAW YAML DEBUG",
    };
    node.children.push(text("editor-tree-title", title, 14.0));
    node.children.push(text(
        "editor-tree-mode",
        match snapshot.tree_mode {
            EditorTreeMode::Scene => "[Scene]   Stack    Raw",
            EditorTreeMode::Stack => " Scene   [Stack]   Raw",
            EditorTreeMode::RawYaml => " Scene    Stack   [Raw]",
        },
        11.0,
    ));
    let tab_y = layout.left_panel.content_rect.y + ROW_H;
    let tab_w = layout.left_panel.content_rect.width / 3.0;
    for (i, (id, command)) in [
        ("editor-tree-mode-scene", "editor.tree.scene"),
        ("editor-tree-mode-stack", "editor.tree.stack"),
        ("editor-tree-mode-raw", "editor.tree.raw"),
    ]
    .into_iter()
    .enumerate()
    {
        hit_targets.push(EditorHitTarget {
            id: id.to_owned(),
            rect: EditorRect {
                x: layout.left_panel.content_rect.x + tab_w * i as f32,
                y: tab_y,
                width: tab_w,
                height: ROW_H,
            },
            action: EditorHitAction::Command {
                command: command.to_owned(),
            },
        });
    }
    let filter_label = if tree_filter.trim().is_empty() {
        "Search... use editor.tree.filter <text>".to_owned()
    } else {
        format!("Filter: {}", tree_filter.trim())
    };
    node.children
        .push(text("editor-tree-search", filter_label, 12.0));

    let mut scroll = layout.tree_scroll_layout(tree_scroll);
    let mut tree_rows = 0usize;
    if graph.nodes.is_empty() {
        node.children.push(text(
            "editor-tree-empty",
            format!(
                "No authoring nodes. mod={} scene={} root={}",
                graph.source_mod,
                graph.scene_id,
                graph.root_file.display()
            ),
            11.0,
        ));
    }
    let projection = match snapshot.tree_mode {
        EditorTreeMode::Scene => scene_objects_projection(graph),
        EditorTreeMode::Stack => render_stack_tree_projection(graph),
        EditorTreeMode::RawYaml => raw_yaml_projection(graph),
    };
    push_projected_tree_rows(
        &mut node.children,
        &projection.rows,
        &mut scroll,
        layout,
        selected_node_id,
        tree_filter,
        hit_targets,
        state,
        &mut tree_rows,
    );
    let visible_rows =
        ((layout.left_panel.content_rect.height - ROW_H * 3.0) / (ROW_H + 4.0)).max(0.0);
    stats.tree_scroll_max = ((tree_rows as f32 - visible_rows).max(0.0)) * (ROW_H + 4.0);

    node
}

#[allow(clippy::too_many_arguments)]
pub(super) fn push_projected_tree_rows(
    children: &mut Vec<UiOverlayNode>,
    rows: &[AuthoringTreeRow],
    scroll: &mut EditorScrollLayout,
    layout: EditorLayout,
    selected_node_id: Option<&str>,
    tree_filter: &str,
    hit_targets: &mut Vec<EditorHitTarget>,
    state: &IngameEditorState,
    tree_rows: &mut usize,
) {
    let filter = tree_filter.trim();
    let mut collapsed_depths: Vec<usize> = Vec::new();
    for row in rows {
        while collapsed_depths
            .last()
            .is_some_and(|depth| *depth >= row.depth)
        {
            collapsed_depths.pop();
        }
        let hidden_by_collapse = collapsed_depths.iter().any(|depth| *depth < row.depth);
        if hidden_by_collapse {
            continue;
        }
        if !filter.is_empty() && !projected_row_matches_filter(row, filter) {
            continue;
        }

        *tree_rows += 1;
        let row_rect = layout.tree_row_rect(row.depth, scroll.render_y);
        if scroll.is_visible() {
            let id = format!("select:{}", row.node_id);
            let selected = selected_node_id == Some(row.node_id.as_str());
            let mut row_node = UiOverlayNode {
                id: Some(id.clone()),
                kind: UiOverlayNodeKind::Row,
                style: UiOverlayStyle {
                    left: Some(row.depth as f32 * 14.0),
                    width: Some(row_rect.width),
                    height: Some(ROW_H),
                    gap: 6.0,
                    ..UiOverlayStyle::default()
                },
                children: vec![
                    text(
                        format!("twisty:{}", row.node_id),
                        tree_twisty(row, state),
                        11.0,
                    ),
                    text(format!("label:{}", row.node_id), tree_row_text(row), 11.0),
                ],
            };
            if selected {
                row_node.style.background = Some(ColorRgba::new(0.08, 0.20, 0.28, 0.92));
                row_node.style.border_color = Some(ColorRgba::new(0.25, 0.85, 1.0, 0.85));
                row_node.style.border_width = 1.0;
            }
            let tags = tree_row_tags(row);
            if !tags.is_empty() {
                row_node
                    .children
                    .push(text(format!("tags:{}", row.node_id), tags, 10.0));
            }
            children.push(row_node);

            if row.selectable {
                hit_targets.push(EditorHitTarget {
                    id,
                    rect: EditorRect {
                        x: row_rect.x + 18.0,
                        y: row_rect.y,
                        width: (row_rect.width - 18.0).max(0.0),
                        height: row_rect.height,
                    },
                    action: EditorHitAction::SelectNode {
                        node_id: row.node_id.clone(),
                        source_path: Some(row.source_path.clone()),
                        yaml_pointer: Some(row.yaml_pointer.clone()),
                    },
                });
            }

            if row.has_children {
                hit_targets.push(EditorHitTarget {
                    id: format!("toggle:{}", row.node_id),
                    rect: EditorRect {
                        x: row_rect.x,
                        y: row_rect.y,
                        width: 18.0,
                        height: row_rect.height,
                    },
                    action: EditorHitAction::ToggleTreeNode {
                        node_id: row.node_id.clone(),
                    },
                });
            }

            scroll.advance_rendered();
        } else {
            scroll.advance_virtual();
        }

        if filter.is_empty() && row.has_children && state.is_node_collapsed(&row.node_id) {
            collapsed_depths.push(row.depth);
        }
    }
}

pub(super) fn tree_twisty(row: &AuthoringTreeRow, state: &IngameEditorState) -> &'static str {
    if !row.has_children {
        TREE_TWISTY_LEAF
    } else if state.is_node_collapsed(&row.node_id) {
        TREE_TWISTY_COLLAPSED
    } else {
        TREE_TWISTY_EXPANDED
    }
}

pub(super) fn tree_row_text(row: &AuthoringTreeRow) -> String {
    format!("{} {}", icon_ascii(row.icon), row.label)
}

pub(super) fn tree_row_tags(row: &AuthoringTreeRow) -> String {
    format_primary_tags(&row.tags)
}

pub(super) fn projected_row_matches_filter(row: &AuthoringTreeRow, filter: &str) -> bool {
    let filter = filter.to_ascii_lowercase();
    row.node_id.to_ascii_lowercase().contains(&filter)
        || row.label.to_ascii_lowercase().contains(&filter)
        || row.yaml_pointer.to_ascii_lowercase().contains(&filter)
        || row
            .tags
            .iter()
            .any(|tag| tag.label.to_ascii_lowercase().contains(&filter))
}

#[cfg(test)]
pub(crate) fn collect_render_stack(
    graph: &AuthoringSceneGraph,
) -> Vec<amigo_editor_authoring::RenderStackLayerRow> {
    amigo_editor_authoring::render_stack_projection(graph).layers
}
#[allow(dead_code)]
pub(super) fn node_or_descendant_matches_filter(node: &AuthoringNode, filter: &str) -> bool {
    node_matches_filter(node, filter)
        || node
            .children
            .iter()
            .any(|child| node_or_descendant_matches_filter(child, filter))
}
#[allow(dead_code)]
pub(crate) fn is_tree_node_visible(
    graph: &AuthoringSceneGraph,
    node_id: &str,
    tree_filter: &str,
    collapsed_node_ids: &std::collections::BTreeSet<String>,
) -> bool {
    graph.nodes.iter().any(|node| {
        is_tree_node_visible_inner(node, node_id, tree_filter.trim(), collapsed_node_ids)
    })
}
#[allow(dead_code)]
pub(super) fn is_tree_node_visible_inner(
    node: &AuthoringNode,
    node_id: &str,
    tree_filter: &str,
    collapsed_node_ids: &std::collections::BTreeSet<String>,
) -> bool {
    if !tree_filter.is_empty() && !node_or_descendant_matches_filter(node, tree_filter) {
        return false;
    }
    if node.id == node_id {
        return true;
    }
    let force_expanded_by_filter = !tree_filter.is_empty();
    if !force_expanded_by_filter && collapsed_node_ids.contains(&node.id) {
        return false;
    }
    node.children
        .iter()
        .any(|child| is_tree_node_visible_inner(child, node_id, tree_filter, collapsed_node_ids))
}
#[allow(dead_code)]
pub(super) fn node_matches_filter(node: &AuthoringNode, filter: &str) -> bool {
    let filter = filter.to_ascii_lowercase();
    let kind = format!("{:?}", node.kind).to_ascii_lowercase();
    let origin = format!("{:?}", node.origin).to_ascii_lowercase();
    node.id.to_ascii_lowercase().contains(&filter)
        || node.label.to_ascii_lowercase().contains(&filter)
        || node.yaml_pointer.to_ascii_lowercase().contains(&filter)
        || node.value_preview.to_ascii_lowercase().contains(&filter)
        || kind.contains(&filter)
        || origin.contains(&filter)
        || node
            .semantic
            .owner_entity_name
            .as_deref()
            .unwrap_or_default()
            .to_ascii_lowercase()
            .contains(&filter)
        || node
            .semantic
            .component_type
            .as_deref()
            .unwrap_or_default()
            .to_ascii_lowercase()
            .contains(&filter)
        || node
            .semantic
            .render_layer_id
            .as_deref()
            .unwrap_or_default()
            .to_ascii_lowercase()
            .contains(&filter)
        || node
            .semantic
            .post_fx_id
            .as_deref()
            .unwrap_or_default()
            .to_ascii_lowercase()
            .contains(&filter)
        || node
            .semantic
            .light_group_id
            .as_deref()
            .unwrap_or_default()
            .to_ascii_lowercase()
            .contains(&filter)
        || node
            .semantic
            .light_route_receiver_layer
            .as_deref()
            .unwrap_or_default()
            .to_ascii_lowercase()
            .contains(&filter)
}
