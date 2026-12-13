mod hit_test;
mod input;
mod resolve;

use std::collections::BTreeMap;

use amigo_core::{AmigoError, AmigoResult};
use amigo_overlay_api::UiOverlayDocument;
use amigo_runtime::Runtime;

use crate::{UiEventBinding, UiSceneService, UiStateService, UiThemeService};

pub use self::hit_test::{dropdown_visible_option_count, find_ui_layout_node, hit_test_ui_layout};
pub use self::input::process_ui_input;
use self::resolve::resolve_ui_overlay_document;
fn required<T: Send + Sync + 'static>(runtime: &Runtime) -> AmigoResult<std::sync::Arc<T>> {
    runtime.resolve::<T>().ok_or_else(|| {
        AmigoError::Message(format!(
            "required service `{}` is not registered",
            std::any::type_name::<T>()
        ))
    })
}

pub struct ResolvedUiOverlayDocument {
    pub overlay: UiOverlayDocument,
    pub click_bindings: BTreeMap<String, UiEventBinding>,
    pub change_bindings: BTreeMap<String, UiEventBinding>,
}

pub trait UiOverlayRenderOutput {
    fn push_ui_overlay_document(&mut self, document: UiOverlayDocument);
}

pub struct UiOverlayRenderExtractor;

impl UiOverlayRenderExtractor {
    pub fn name(&self) -> &'static str {
        "ui_overlay"
    }

    pub fn extract(
        &self,
        ui_scene_service: &UiSceneService,
        ui_state_service: &UiStateService,
        ui_theme_service: &UiThemeService,
        output: &mut impl UiOverlayRenderOutput,
    ) {
        for document in
            resolve_ui_overlay_documents(ui_scene_service, ui_state_service, ui_theme_service)
        {
            output.push_ui_overlay_document(document.overlay);
        }
    }
}

pub fn resolve_ui_overlay_documents(
    ui_scene_service: &UiSceneService,
    ui_state_service: &UiStateService,
    ui_theme_service: &UiThemeService,
) -> Vec<ResolvedUiOverlayDocument> {
    let snapshot = ui_state_service.snapshot();
    let active_theme = ui_theme_service.active_theme();
    let mut documents = ui_scene_service
        .commands()
        .into_iter()
        .filter_map(|command| {
            resolve_ui_overlay_document(
                &command.entity_name,
                &command.document,
                &snapshot,
                active_theme.as_ref(),
            )
        })
        .collect::<Vec<_>>();
    documents.sort_by_key(|document| document.overlay.layer);
    documents
}
