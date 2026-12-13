use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use amigo_2d_physics::{CircleCollider2d, CircleCollider2dCommand, Physics2dSceneService};
use amigo_assets::{
    AssetCatalog, AssetKey, AssetLoadPriority, AssetLoadRequest, AssetManifest, AssetSourceKind,
    PreparedAssetKind, prepare_debug_placeholder_asset,
};
use amigo_core::{LaunchSelection, RuntimeDiagnostics};
use amigo_input_actions::{InputActionBinding, InputActionId, InputActionMap, InputActionService};
use amigo_input_api::{InputState, KeyCode};
use amigo_math::{ColorRgba, Vec2};
use amigo_modding::{DiscoveredMod, ModCatalog, ModManifest, ModSceneManifest};
use amigo_scene::{
    SceneEntityId, SceneEntityLifecycle, SceneKey, ScenePropertyValue, SceneService,
};
use amigo_scripting_api::{
    DevConsoleQueue, ScriptCommand, ScriptCommandQueue, ScriptEventQueue, ScriptTraceService,
    ScriptValue,
};
use amigo_state::{SceneStateService, SceneTimerService, SessionStateService};
use amigo_ui::{UiTheme, UiThemePalette, UiThemeService};

use crate::{RhaiFrameClock, RhaiScriptRuntime};
use amigo_scripting_api::ScriptRuntime;

mod component_lifecycle_tests;
mod import_resolver_tests;
mod lifecycle_source_tests;
mod package_tests;
mod world_api_lifecycle;
mod world_api_motion;
mod world_api_queries;

fn discovered_mod(id: &str, capabilities: &[&str], scenes: &[&str]) -> DiscoveredMod {
    DiscoveredMod {
        manifest: ModManifest {
            id: id.to_owned(),
            name: id.to_owned(),
            version: "0.1.0".to_owned(),
            description: None,
            authors: Vec::new(),
            dependencies: Vec::new(),
            capabilities: capabilities
                .iter()
                .map(|capability| (*capability).to_owned())
                .collect(),
            scripting: None,
            runtime: Default::default(),
            scenes: scenes
                .iter()
                .map(|scene_id| ModSceneManifest {
                    id: (*scene_id).to_owned(),
                    label: scene_id.to_string(),
                    description: None,
                    path: format!("scenes/{scene_id}"),
                    document: None,
                    script: None,
                    launcher_visible: true,
                })
                .collect(),
        },
        root_path: PathBuf::from(format!("mods/{id}")),
    }
}
