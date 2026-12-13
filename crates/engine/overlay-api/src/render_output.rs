use crate::UiOverlayDocument;

pub trait DebugOverlayRenderOutput {
    fn push_debug_overlay_document(&mut self, document: UiOverlayDocument);
}

pub trait DevConsoleOverlayRenderOutput {
    fn push_dev_console_overlay_document(&mut self, document: UiOverlayDocument);
}

pub trait EditorOverlayRenderOutput {
    fn push_editor_overlay_document(&mut self, document: UiOverlayDocument);
}
