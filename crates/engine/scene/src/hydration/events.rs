use crate::*;

pub(super) fn ui_model_binding_from_document(
    binding: &SceneUiModelBindingDocument,
) -> UiModelBindingSceneCommand {
    UiModelBindingSceneCommand {
        path: binding.path.clone(),
        state_key: binding.state.clone(),
        kind: match binding.kind {
            SceneUiModelBindingKindDocument::Text => UiModelBindingKindSceneCommand::Text,
            SceneUiModelBindingKindDocument::Value => UiModelBindingKindSceneCommand::Value,
            SceneUiModelBindingKindDocument::Height => UiModelBindingKindSceneCommand::Height,
            SceneUiModelBindingKindDocument::Visible => UiModelBindingKindSceneCommand::Visible,
            SceneUiModelBindingKindDocument::Enabled => UiModelBindingKindSceneCommand::Enabled,
            SceneUiModelBindingKindDocument::Selected => UiModelBindingKindSceneCommand::Selected,
            SceneUiModelBindingKindDocument::Options => UiModelBindingKindSceneCommand::Options,
            SceneUiModelBindingKindDocument::Color => UiModelBindingKindSceneCommand::Color,
            SceneUiModelBindingKindDocument::Background => {
                UiModelBindingKindSceneCommand::Background
            }
            SceneUiModelBindingKindDocument::Theme => UiModelBindingKindSceneCommand::Theme,
        },
        format: binding.format.clone(),
    }
}
