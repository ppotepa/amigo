use super::*;

pub(super) fn top_bar(
    layout: EditorLayout,
    graph: &AuthoringSceneGraph,
    has_pending_source_patch: bool,
    hit_targets: &mut Vec<EditorHitTarget>,
) -> UiOverlayNode {
    let mut node = panel("editor-top-bar", layout.top_bar.rect);
    node.kind = UiOverlayNodeKind::Stack;
    node.children.push(text(
        "editor-title",
        format!(
            "AMIGO EDITOR MOCKUP | mod {} | scene {} | F3 / Ctrl+E toggle | ` console",
            graph.source_mod, graph.scene_id
        ),
        13.0,
    ));
    if has_pending_source_patch {
        let save_id = "editor-save-source";
        let mut save_button = button_node(save_id, "Save source edit");
        save_button.style.left = Some((layout.top_bar.content_rect.width - 260.0).max(0.0));
        save_button.style.top = Some(0.0);
        node.children.push(save_button);
        hit_targets.push(EditorHitTarget {
            id: save_id.to_owned(),
            rect: EditorRect {
                x: layout.top_bar.content_rect.x + layout.top_bar.content_rect.width - 260.0,
                y: layout.top_bar.content_rect.y,
                width: 126.0,
                height: ROW_H,
            },
            action: EditorHitAction::Command {
                command: "editor.save_source_edit".to_owned(),
            },
        });
        let discard_id = "editor-discard-source";
        let mut discard_button = button_node(discard_id, "Discard draft");
        discard_button.style.left = Some((layout.top_bar.content_rect.width - 130.0).max(0.0));
        discard_button.style.top = Some(0.0);
        node.children.push(discard_button);
        hit_targets.push(EditorHitTarget {
            id: discard_id.to_owned(),
            rect: EditorRect {
                x: layout.top_bar.content_rect.x + layout.top_bar.content_rect.width - 130.0,
                y: layout.top_bar.content_rect.y,
                width: 126.0,
                height: ROW_H,
            },
            action: EditorHitAction::Command {
                command: "editor.discard_source_edit".to_owned(),
            },
        });
    }
    if graph.nodes.iter().any(has_npr_settings_component) {
        let save_id = "editor-save-npr-document";
        let mut save_button = button_node(save_id, "Save NPR scene");
        save_button.style.left = Some((layout.top_bar.content_rect.width - 390.0).max(0.0));
        save_button.style.top = Some(0.0);
        node.children.push(save_button);
        hit_targets.push(EditorHitTarget {
            id: save_id.to_owned(),
            rect: EditorRect {
                x: layout.top_bar.content_rect.x + layout.top_bar.content_rect.width - 390.0,
                y: layout.top_bar.content_rect.y,
                width: 126.0,
                height: ROW_H,
            },
            action: EditorHitAction::Command {
                command: "editor.save_npr_document".to_owned(),
            },
        });
    }
    node
}

pub(super) fn has_npr_settings_component(node: &AuthoringNode) -> bool {
    matches!(
        node.semantic.component_type.as_deref(),
        Some("amigo.gfx.npr-playground.NprSettings" | "NprSettings")
    ) || node.children.iter().any(has_npr_settings_component)
}

pub(super) fn center_viewport_panel(
    layout: EditorLayout,
    snapshot: &IngameEditorSnapshot,
) -> UiOverlayNode {
    let mut node = UiOverlayNode {
        id: Some("editor-center-viewport".to_owned()),
        kind: UiOverlayNodeKind::Stack,
        style: UiOverlayStyle {
            left: Some(layout.center_panel.rect.x),
            top: Some(layout.center_panel.rect.y),
            width: Some(layout.center_panel.rect.width),
            height: Some(layout.center_panel.rect.height),
            ..UiOverlayStyle::default()
        },
        children: Vec::new(),
    };

    let game_layout = layout.game_viewport_layout();
    let game_rect = game_layout.rect;
    node.children.push(UiOverlayNode {
        id: Some("editor-game-viewport-wrapper".to_owned()),
        kind: UiOverlayNodeKind::Stack,
        style: UiOverlayStyle {
            left: Some(game_rect.x),
            top: Some(game_rect.y),
            width: Some(game_rect.width),
            height: Some(game_rect.height),
            background: Some(ColorRgba::new(0.0, 0.0, 0.0, 0.0)),
            border_color: Some(ColorRgba::new(0.25, 0.85, 1.0, 0.28)),
            border_width: 1.0,
            ..UiOverlayStyle::default()
        },
        children: Vec::new(),
    });

    if let Some(bounds) = snapshot
        .selection
        .as_ref()
        .and_then(|selection| selection.logical_bounds)
    {
        let screen_bounds = game_layout.logical_rect_to_screen_with_view(
            bounds,
            snapshot.viewport_pan_x,
            snapshot.viewport_pan_y,
            snapshot.viewport_zoom,
        );
        node.children.push(UiOverlayNode {
            id: Some("editor-selected-bounds".to_owned()),
            kind: UiOverlayNodeKind::Stack,
            style: UiOverlayStyle {
                left: Some(screen_bounds.x),
                top: Some(screen_bounds.y),
                width: Some(screen_bounds.width),
                height: Some(screen_bounds.height),
                background: Some(ColorRgba::new(0.10, 0.45, 1.0, 0.12)),
                border_color: Some(ColorRgba::new(0.25, 0.85, 1.0, 0.92)),
                border_width: 2.0,
                ..UiOverlayStyle::default()
            },
            children: Vec::new(),
        });
    }

    node
}

pub(super) fn bottom_bar(
    layout: EditorLayout,
    status: &str,
    snapshot: &IngameEditorSnapshot,
) -> UiOverlayNode {
    let mut node = panel("editor-bottom-bar", layout.bottom_bar.rect);
    let game_rect = layout.game_viewport_rect();
    node.children.push(text(
        "editor-status",
        format!(
            "status: {status} | game viewport {:.0}x{:.0} -> {:.0}x{:.0} | pan {:.1},{:.1} zoom {:.2} | MMB drag: pan viewport",
            GAME_VIEWPORT_LOGICAL_W,
            GAME_VIEWPORT_LOGICAL_H,
            game_rect.width,
            game_rect.height,
            snapshot.viewport_pan_x,
            snapshot.viewport_pan_y,
            snapshot.viewport_zoom
        ),
        11.0,
    ));
    node
}
