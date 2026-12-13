use amigo_scene::{
    PluginComponentHydrationContext, PluginComponentHydrator, SceneCommand, SceneDocumentError,
    SceneDocumentResult, ui_document_from_component, ui_theme_from_component,
};

use super::support::UI_PLUGIN_ID;
use super::{
    SceneUiModelBindingDocument, SceneUiModelBindingKindDocument, UI_DOCUMENT_COMPONENT_TYPE,
    UI_MODEL_BINDINGS_COMPONENT_TYPE, UI_THEME_SET_COMPONENT_TYPE, UiDocumentComponentDocument,
    UiModelBindingKindSceneCommand, UiModelBindingSceneCommand, UiModelBindingsComponentDocument,
    UiModelBindingsSceneCommand, UiSceneCommand, UiThemeSetComponentDocument,
    UiThemeSetSceneCommand, ui_document_plugin_scene_command,
    ui_model_bindings_plugin_scene_command, ui_theme_set_plugin_scene_command,
};

fn wrong_payload(
    ctx: &PluginComponentHydrationContext<'_>,
    component_kind: &str,
) -> SceneDocumentError {
    SceneDocumentError::Hydration {
        scene_id: ctx.document.scene.id.clone(),
        entity_id: ctx.entity.id.clone(),
        component_kind: ctx.component_type.to_owned(),
        message: format!("{component_kind} plugin hydrator received wrong payload"),
    }
}

#[derive(Default)]
pub struct UiDocumentPluginComponentHydrator;

impl PluginComponentHydrator for UiDocumentPluginComponentHydrator {
    fn provider_id(&self) -> &'static str {
        UI_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        UI_DOCUMENT_COMPONENT_TYPE
    }

    fn hydrate_plugin_payload(
        &self,
        ctx: PluginComponentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let Some(document) = ctx
            .payload
            .as_any()
            .downcast_ref::<UiDocumentComponentDocument>()
        else {
            return Err(wrong_payload(&ctx, "UiDocument"));
        };

        let command = UiSceneCommand {
            source_mod: ctx.source_mod.to_owned(),
            entity_name: ctx.entity_name.to_owned(),
            document: ui_document_from_component(
                &document.target,
                &document.root,
                &ctx.document.scene.id,
                &ctx.entity.id,
                "UiDocument",
            )?,
        };
        ctx.commands.push(SceneCommand::Plugin {
            command: ui_document_plugin_scene_command(command),
        });
        Ok(())
    }
}

#[derive(Default)]
pub struct UiThemeSetPluginComponentHydrator;

impl PluginComponentHydrator for UiThemeSetPluginComponentHydrator {
    fn provider_id(&self) -> &'static str {
        UI_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        UI_THEME_SET_COMPONENT_TYPE
    }

    fn hydrate_plugin_payload(
        &self,
        ctx: PluginComponentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let Some(document) = ctx
            .payload
            .as_any()
            .downcast_ref::<UiThemeSetComponentDocument>()
        else {
            return Err(wrong_payload(&ctx, "UiThemeSet"));
        };

        let command = UiThemeSetSceneCommand {
            source_mod: ctx.source_mod.to_owned(),
            entity_name: ctx.entity_name.to_owned(),
            active: document.active.clone(),
            themes: document
                .themes
                .iter()
                .map(|theme| {
                    ui_theme_from_component(
                        theme,
                        &ctx.document.scene.id,
                        &ctx.entity.id,
                        "UiThemeSet",
                    )
                })
                .collect::<SceneDocumentResult<Vec<_>>>()?,
        };
        ctx.commands.push(SceneCommand::Plugin {
            command: ui_theme_set_plugin_scene_command(command),
        });
        Ok(())
    }
}

#[derive(Default)]
pub struct UiModelBindingsPluginComponentHydrator;

impl PluginComponentHydrator for UiModelBindingsPluginComponentHydrator {
    fn provider_id(&self) -> &'static str {
        UI_PLUGIN_ID
    }

    fn component_type(&self) -> &'static str {
        UI_MODEL_BINDINGS_COMPONENT_TYPE
    }

    fn hydrate_plugin_payload(
        &self,
        ctx: PluginComponentHydrationContext<'_>,
    ) -> SceneDocumentResult<()> {
        let Some(document) = ctx
            .payload
            .as_any()
            .downcast_ref::<UiModelBindingsComponentDocument>()
        else {
            return Err(wrong_payload(&ctx, "UiModelBindings"));
        };

        ctx.commands.push(SceneCommand::Plugin {
            command: ui_model_bindings_plugin_scene_command(UiModelBindingsSceneCommand {
                source_mod: ctx.source_mod.to_owned(),
                entity_name: ctx.entity_name.to_owned(),
                bindings: document
                    .bindings
                    .iter()
                    .map(ui_model_binding_from_document)
                    .collect(),
            }),
        });
        Ok(())
    }
}

fn ui_model_binding_from_document(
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
