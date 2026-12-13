use amigo_assets::{
    AssetCatalog, AssetLoadPriority, AssetLoadRequest, AssetManifest, AssetSourceKind,
};
use amigo_editor_authoring::{
    AuthoringNode, AuthoringProperty, AuthoringPropertyApplyMode, AuthoringSceneGraph,
    AuthoringSceneGraphService, AuthoringTreeIcon, AuthoringTreeRow, InspectorViewMode,
    filter_property_panel_for_view, raw_yaml_projection, render_stack_tree_projection,
    scene_objects_projection,
};
use amigo_math::ColorRgba;
use amigo_overlay_api::{
    UiLayoutNode, UiOverlayDocument, UiOverlayLayer, UiOverlayNode, UiOverlayNodeKind,
    UiOverlayStyle, UiOverlayViewport, UiOverlayViewportScaling, UiRect, UiViewportSize,
    build_ui_layout_tree,
};
use amigo_runtime::Runtime;
use amigo_ui::UiInputViewportState;

use crate::inspect::process_pending_inspect_requests;
use crate::layout::{
    EditorLayout, EditorPanelLayout, EditorScrollLayout, GAME_VIEWPORT_LOGICAL_H,
    GAME_VIEWPORT_LOGICAL_W, PAD, ROW_H, inspector_dock_panel, properties_scroll_layout_for_panel,
    property_row_rect_for_panel,
};
use crate::properties::{
    as_bool, as_number, build_panel_with_overrides_for_runtime, display_number_with_hints,
    display_text, is_slider,
};
use crate::state::{
    EditorHitAction, EditorHitTarget, EditorOpenMode, EditorRect, EditorSourceScalar,
    EditorTreeMode, IngameEditorSnapshot, IngameEditorState,
};
use crate::theme::{
    editor_icon_font, format_primary_tags, format_property_tags, icon_ascii, icon_glyph,
};

const TREE_TWISTY_LEAF: &str = " ";
mod chrome;
pub(crate) mod properties;
pub(crate) mod tree;

use chrome::*;
use properties::*;
use tree::*;

const TREE_TWISTY_COLLAPSED: &str = "+";
const TREE_TWISTY_EXPANDED: &str = "-";

pub trait EditorOverlayRenderOutput {
    fn push_editor_overlay_document(&mut self, document: UiOverlayDocument);
}

pub fn append_editor_overlay(runtime: &Runtime, output: &mut impl EditorOverlayRenderOutput) {
    let Some(state) = runtime.resolve::<IngameEditorState>() else {
        return;
    };

    let _ = process_pending_inspect_requests(runtime, state.as_ref());

    if !state.is_open() {
        return;
    }

    ensure_editor_icon_font_asset(runtime);

    let viewport = runtime
        .resolve::<UiInputViewportState>()
        .and_then(|viewport| viewport.get())
        .unwrap_or_else(|| UiViewportSize::new(1280.0, 720.0));

    let graph = match runtime
        .resolve::<AuthoringSceneGraphService>()
        .map(|authoring| authoring.graph_for_current_scene(runtime))
    {
        Some(Ok(graph)) => graph,
        Some(Err(error)) => {
            state.set_status(format!("editor graph error: {error}"));
            empty_authoring_graph()
        }
        None => {
            state.set_status("editor authoring service is not registered");
            empty_authoring_graph()
        }
    };

    let snapshot = state.snapshot();
    let selected_id = snapshot
        .selection
        .as_ref()
        .map(|selection| selection.node_id.clone());
    let selected_node = selected_id.as_deref().and_then(|id| graph.find_node(id));

    let mut hit_targets = Vec::new();
    let mut stats = OverlayStats::default();
    let document = match snapshot.open_mode {
        EditorOpenMode::Full => build_editor_document(
            runtime,
            viewport,
            &graph,
            selected_node,
            snapshot.status.as_str(),
            &state,
            &mut hit_targets,
            &mut stats,
        ),
        EditorOpenMode::InspectorDock => build_inspector_dock_document(
            runtime,
            viewport,
            selected_node,
            &snapshot,
            &state,
            &mut hit_targets,
            &mut stats,
        ),
    };
    sync_hit_targets_from_layout(viewport, &document, &mut hit_targets);

    state.set_scroll_bounds(stats.tree_scroll_max, stats.properties_scroll_max);
    state.set_hit_targets(hit_targets);
    output.push_editor_overlay_document(document);
}

pub(crate) fn ensure_editor_icon_font_asset(runtime: &Runtime) {
    let Some(asset_catalog) = runtime.resolve::<AssetCatalog>() else {
        return;
    };
    let key = editor_icon_font();
    if !asset_catalog.contains(&key) {
        asset_catalog.register_manifest(AssetManifest {
            key: key.clone(),
            source: AssetSourceKind::Mod("core".to_owned()),
            tags: vec!["font".to_owned(), "editor".to_owned()],
        });
    }
    if !asset_catalog.is_loaded(&key)
        && !asset_catalog.is_prepared(&key)
        && !asset_catalog.is_failed(&key)
    {
        asset_catalog.request_load(AssetLoadRequest::new(key, AssetLoadPriority::Interactive));
    }
}

pub(crate) fn build_editor_document(
    runtime: &Runtime,
    viewport: UiViewportSize,
    graph: &AuthoringSceneGraph,
    selected: Option<&AuthoringNode>,
    status: &str,
    state: &IngameEditorState,
    hit_targets: &mut Vec<EditorHitTarget>,
    stats: &mut OverlayStats,
) -> UiOverlayDocument {
    let layout = EditorLayout::new(viewport);
    let snapshot = state.snapshot();
    let root_children = vec![
        top_bar(
            layout,
            graph,
            snapshot.has_pending_source_patch,
            hit_targets,
        ),
        left_tree_panel(
            layout,
            graph,
            snapshot.selection.as_ref().map(|s| s.node_id.as_str()),
            snapshot.tree_scroll,
            snapshot.tree_filter.as_str(),
            hit_targets,
            state,
            stats,
        ),
        center_viewport_panel(layout, &snapshot),
        right_panel(
            runtime,
            layout,
            graph,
            selected,
            state,
            snapshot.properties_scroll,
            hit_targets,
            stats,
        ),
        bottom_bar(layout, status, &snapshot),
    ];

    UiOverlayDocument {
        entity_name: "amigo-ingame-editor".to_owned(),
        layer: UiOverlayLayer::Debug,
        viewport: Some(UiOverlayViewport {
            width: viewport.width,
            height: viewport.height,
            scaling: UiOverlayViewportScaling::Expand,
        }),
        root: UiOverlayNode {
            id: Some("editor-root".to_owned()),
            kind: UiOverlayNodeKind::Stack,
            style: UiOverlayStyle {
                width: Some(viewport.width),
                height: Some(viewport.height),
                ..UiOverlayStyle::default()
            },
            children: root_children,
        },
    }
}

#[derive(Default)]
pub(crate) struct OverlayStats {
    pub(crate) tree_scroll_max: f32,
    pub(crate) properties_scroll_max: f32,
}

pub(crate) fn sync_hit_targets_from_layout(
    viewport: UiViewportSize,
    document: &UiOverlayDocument,
    hit_targets: &mut Vec<EditorHitTarget>,
) {
    let layout = build_ui_layout_tree(viewport, document);
    hit_targets.retain_mut(|target| {
        if let Some(layout_node) = find_layout_node_by_overlay_id(&layout, &target.id) {
            target.rect = editor_rect_from_ui_rect(layout_node.rect);
            true
        } else if matches!(target.action, EditorHitAction::ToggleTreeNode { .. }) {
            true
        } else {
            false
        }
    });
}

fn empty_authoring_graph() -> AuthoringSceneGraph {
    AuthoringSceneGraph {
        source_mod: "<none>".to_owned(),
        scene_id: "<none>".to_owned(),
        root_file: "<none>".into(),
        source_files: Vec::new(),
        nodes: Vec::new(),
    }
}

fn find_layout_node_by_overlay_id<'a>(
    node: &'a UiLayoutNode,
    id: &str,
) -> Option<&'a UiLayoutNode> {
    if node.node.id.as_deref() == Some(id) {
        return Some(node);
    }
    node.children
        .iter()
        .find_map(|child| find_layout_node_by_overlay_id(child, id))
}

fn editor_rect_from_ui_rect(rect: UiRect) -> EditorRect {
    EditorRect {
        x: rect.x,
        y: rect.y,
        width: rect.width,
        height: rect.height,
    }
}

fn panel(id: impl Into<String>, rect: EditorRect) -> UiOverlayNode {
    UiOverlayNode {
        id: Some(id.into()),
        kind: UiOverlayNodeKind::Column,
        style: UiOverlayStyle {
            left: Some(rect.x),
            top: Some(rect.y),
            width: Some(rect.width.max(0.0)),
            height: Some(rect.height.max(0.0)),
            padding: PAD,
            gap: 4.0,
            background: Some(ColorRgba::new(0.02, 0.025, 0.035, 0.86)),
            border_color: Some(ColorRgba::new(0.15, 0.75, 0.95, 0.35)),
            border_width: 1.0,
            border_radius: 6.0,
            ..UiOverlayStyle::default()
        },
        children: Vec::new(),
    }
}

fn text(id: impl Into<String>, content: impl Into<String>, font_size: f32) -> UiOverlayNode {
    UiOverlayNode {
        id: Some(id.into()),
        kind: UiOverlayNodeKind::Text {
            content: content.into(),
            font: None,
        },
        style: UiOverlayStyle {
            height: Some(ROW_H),
            color: Some(ColorRgba::new(0.82, 0.92, 1.0, 1.0)),
            font_size,
            fit_to_width: false,
            word_wrap: true,
            ..UiOverlayStyle::default()
        },
        children: Vec::new(),
    }
}
#[allow(dead_code)]
fn icon_text_node(id: impl Into<String>, icon: AuthoringTreeIcon, font_size: f32) -> UiOverlayNode {
    UiOverlayNode {
        id: Some(id.into()),
        kind: UiOverlayNodeKind::Text {
            content: icon_glyph(icon).to_owned(),
            font: Some(editor_icon_font()),
        },
        style: UiOverlayStyle {
            width: Some(18.0),
            height: Some(ROW_H),
            color: Some(ColorRgba::new(0.94, 0.78, 0.36, 1.0)),
            font_size,
            fit_to_width: false,
            word_wrap: false,
            ..UiOverlayStyle::default()
        },
        children: Vec::new(),
    }
}

fn slider_node(id: impl Into<String>, value: f32, min: f32, max: f32, step: f32) -> UiOverlayNode {
    UiOverlayNode {
        id: Some(id.into()),
        kind: UiOverlayNodeKind::Slider {
            value,
            min,
            max,
            step,
        },
        style: UiOverlayStyle {
            height: Some(ROW_H),
            width: Some(220.0),
            ..UiOverlayStyle::default()
        },
        children: Vec::new(),
    }
}

fn toggle_node(
    id: impl Into<String>,
    checked: bool,
    text_value: impl Into<String>,
) -> UiOverlayNode {
    UiOverlayNode {
        id: Some(id.into()),
        kind: UiOverlayNodeKind::Toggle {
            checked,
            text: text_value.into(),
            font: None,
        },
        style: UiOverlayStyle {
            height: Some(ROW_H),
            width: Some(220.0),
            ..UiOverlayStyle::default()
        },
        children: Vec::new(),
    }
}

fn button_node(id: impl Into<String>, text_value: impl Into<String>) -> UiOverlayNode {
    UiOverlayNode {
        id: Some(id.into()),
        kind: UiOverlayNodeKind::Button {
            text: text_value.into(),
            font: None,
        },
        style: UiOverlayStyle {
            width: Some(126.0),
            height: Some(ROW_H),
            ..UiOverlayStyle::default()
        },
        children: Vec::new(),
    }
}
