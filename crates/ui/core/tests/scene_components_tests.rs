use std::path::PathBuf;

use amigo_runtime::ServiceRegistry;
use amigo_scene::{
    ComponentGraphProviderRegistry, ComponentHydratorRegistry, ComponentMetadataProviderRegistry,
    ComponentSchemaRegistry, SceneCommand, SceneDocument, SceneUiNodeKind,
    build_scene_hydration_plan_with_registries,
    load_scene_document_from_path_with_component_schemas,
    load_scene_document_from_str_with_component_schemas, register_scene_component_plugin_spec,
};
use amigo_ui::{
    UiDocumentSceneComponentSpec, UiModelBindingKindSceneCommand, UiModelBindingsSceneCommand,
    UiModelBindingsSceneComponentSpec, UiSceneCommand, UiThemeSetSceneCommand,
    UiThemeSetSceneComponentSpec,
};

fn registry() -> ServiceRegistry {
    let mut registry = ServiceRegistry::default();
    registry
        .register(ComponentSchemaRegistry::default())
        .unwrap();
    registry
        .register(ComponentHydratorRegistry::default())
        .unwrap();
    registry
        .register(ComponentGraphProviderRegistry::default())
        .unwrap();
    registry
        .register(ComponentMetadataProviderRegistry::default())
        .unwrap();
    register_scene_component_plugin_spec::<UiDocumentSceneComponentSpec>(&mut registry).unwrap();
    register_scene_component_plugin_spec::<UiThemeSetSceneComponentSpec>(&mut registry).unwrap();
    register_scene_component_plugin_spec::<UiModelBindingsSceneComponentSpec>(&mut registry)
        .unwrap();
    registry
}

fn hydrate_document(registry: &ServiceRegistry, document: &SceneDocument) -> Vec<SceneCommand> {
    let schemas = registry.required::<ComponentSchemaRegistry>().unwrap();
    let hydrators = registry.required::<ComponentHydratorRegistry>().unwrap();
    build_scene_hydration_plan_with_registries(
        "test-mod",
        document,
        Some(hydrators.as_ref()),
        Some(schemas.as_ref()),
        None,
    )
    .expect("hydration plan should build")
    .commands
}

fn hydrate_str(yaml: &str) -> Vec<SceneCommand> {
    let registry = registry();
    let schemas = registry.required::<ComponentSchemaRegistry>().unwrap();
    let document =
        load_scene_document_from_str_with_component_schemas(yaml, Some(schemas.as_ref()))
            .expect("scene should parse through the short aliases");
    hydrate_document(&registry, &document)
}

fn hydrate_path(relative: &str) -> Vec<SceneCommand> {
    let workspace_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|path| path.parent())
        .and_then(|path| path.parent())
        .expect("workspace root should exist")
        .to_path_buf();
    let registry = registry();
    let schemas = registry.required::<ComponentSchemaRegistry>().unwrap();
    let document = load_scene_document_from_path_with_component_schemas(
        workspace_root.join(relative),
        Some(schemas.as_ref()),
    )
    .expect("scene should parse");
    hydrate_document(&registry, &document)
}
fn plugin_payload<T: 'static>(command: &SceneCommand) -> Option<&T> {
    match command {
        SceneCommand::Plugin { command } => command.payload_as::<T>(),
        _ => None,
    }
}
#[test]
fn hydrates_ui_theme_set_and_style_class() {
    let commands = hydrate_str(
        r#####"
version: 1
scene:
  id: ui-theme-test
  label: UI Theme Test
entities:
  - id: ui
    name: playground-hud-ui
    components:
      - type: UiThemeSet
        active: space_dark
        themes:
          - id: space_dark
            palette:
              background: "#050812FF"
              surface: "#101827DD"
              surface_alt: "#172033DD"
              text: "#EAF6FFFF"
              text_muted: "#89A2B7FF"
              border: "#2A6F9EFF"
              accent: "#39D7FFFF"
              accent_text: "#001018FF"
              danger: "#FF4D6DFF"
              warning: "#FFB000FF"
              success: "#5CFF9CFF"
      - type: UiDocument
        target:
          type: screen-space
          layer: hud
        root:
          type: column
          id: root
          style_class: root
          children:
            - type: text
              id: title
              text: THEMED
              style_class: text_title
"#####,
    );

    assert!(commands.iter().any(|command| {
        plugin_payload::<UiThemeSetSceneCommand>(command).is_some_and(|command| {
            command.entity_name == "playground-hud-ui"
                && command.active.as_deref() == Some("space_dark")
                && command.themes.len() == 1
        })
    }));
    assert!(commands.iter().any(|command| {
        plugin_payload::<UiSceneCommand>(command).is_some_and(|command| {
            command.document.root.style_class.as_deref() == Some("root")
                && command.document.root.children[0].style_class.as_deref() == Some("text_title")
        })
    }));
}

#[test]
fn hydrates_native_tab_view_and_group_box() {
    let commands = hydrate_str(
        r#####"
version: 1
scene:
  id: ui-native-controls
entities:
  - id: ui
    name: ui
    components:
      - type: UiDocument
        target:
          type: screen-space
          layer: hud
        root:
          type: tab-view
          id: tabs
          selected: settings
          tabs:
            - id: overview
              label: Overview
            - id: settings
              label: Settings
          on_change:
            event: ui.tab.changed
          children:
            - type: group-box
              id: overview
              text: Overview Group
            - type: group-box
              id: settings
              text: Settings Group
"#####,
    );

    let ui = commands
        .iter()
        .find_map(plugin_payload::<UiSceneCommand>)
        .expect("ui command should be queued");
    match &ui.document.root.kind {
        SceneUiNodeKind::TabView { selected, tabs, .. } => {
            assert_eq!(selected, "settings");
            assert_eq!(tabs.len(), 2);
        }
        _ => panic!("expected tab view root"),
    }
    assert!(matches!(
        ui.document.root.children[0].kind,
        SceneUiNodeKind::GroupBox { .. }
    ));
}

#[test]
fn hydrates_curve_editor_points_and_previous_values() {
    let commands = hydrate_str(
        r#####"
version: 1
scene:
  id: ui-curve-editor
entities:
  - id: ui
    name: ui
    components:
      - type: UiDocument
        target:
          type: screen-space
          layer: hud
        root:
          type: column
          id: root
          children:
            - type: curve-editor
              id: curve
              points:
                - { t: -1.0, value: 0.25 }
                - { t: 0.5, value: 2.0 }
              on_change:
                event: ui.curve.changed
"#####,
    );
    let ui = commands
        .iter()
        .find_map(plugin_payload::<UiSceneCommand>)
        .expect("ui command should be queued");
    let curve = &ui.document.root.children[0];

    match &curve.kind {
        SceneUiNodeKind::CurveEditor { points } => {
            assert_eq!(points.len(), 4);
            assert_eq!(points[0].t, 0.0);
            assert_eq!(points[1].value, 1.0);
        }
        _ => panic!("expected curve editor"),
    }
    assert_eq!(
        curve
            .on_change
            .as_ref()
            .map(|binding| binding.event.as_str()),
        Some("ui.curve.changed")
    );
}

#[test]
fn builds_hydration_plan_for_hud_ui_showcase() {
    let commands = hydrate_path("mods/playground-hud-ui/scenes/showcase/scene.yml");

    assert!(commands.iter().any(|command| {
        plugin_payload::<UiThemeSetSceneCommand>(command).is_some_and(|command| {
            command.active.as_deref() == Some("space_dark") && command.themes.len() == 2
        })
    }));
    assert!(commands.iter().any(|command| {
        plugin_payload::<UiSceneCommand>(command)
            .is_some_and(|command| command.entity_name == "playground-hud-ui-showcase")
    }));
}

#[test]
fn hydrates_ui_model_bindings_command() {
    let commands = hydrate_str(
        r#####"
version: 1
scene:
  id: ui-model-scene
entities:
  - id: bindings
    name: ui-model-bindings
    components:
      - type: UiModelBindings
        bindings:
          - path: editor.root.spawn-rate.value
            state: editor.spawn_rate
            kind: text
            format: "spawn={value}"
          - path: editor.root.spawn-rate.slider
            state: editor.spawn_rate_normalized
            kind: value
          - path: editor.root.prompt-spacer
            state: editor.prompt_spacer_height
            kind: height
          - path: editor.root.preset.dropdown
            state: editor.selected_preset
            kind: selected
          - path: editor.root.preset.dropdown
            state: editor.preset_options
            kind: options
          - path: editor.root.swatch
            state: editor.color
            kind: background
          - path: editor.root
            state: editor.active_theme
            kind: theme
"#####,
    );

    assert!(commands.iter().any(|command| {
        plugin_payload::<UiModelBindingsSceneCommand>(command).is_some_and(|command| {
            command.entity_name == "ui-model-bindings"
                && command.bindings.len() == 7
                && command.bindings[0].format.as_deref() == Some("spawn={value}")
                && matches!(
                    command.bindings[2].kind,
                    UiModelBindingKindSceneCommand::Height
                )
                && matches!(
                    command.bindings[3].kind,
                    UiModelBindingKindSceneCommand::Selected
                )
                && matches!(
                    command.bindings[4].kind,
                    UiModelBindingKindSceneCommand::Options
                )
                && matches!(
                    command.bindings[5].kind,
                    UiModelBindingKindSceneCommand::Background
                )
                && matches!(
                    command.bindings[6].kind,
                    UiModelBindingKindSceneCommand::Theme
                )
        })
    }));
}

#[test]
fn builds_hydration_plan_for_playground_2d_screen_space_preview() {
    let commands = hydrate_path("mods/playground-2d/scenes/screen-space-preview/scene.yml");

    assert!(commands.iter().any(|command| {
        plugin_payload::<UiSceneCommand>(command)
            .is_some_and(|command| command.entity_name == "playground-2d-ui-preview")
    }));
}
