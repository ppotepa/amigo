use amigo_core::AmigoResult;
use amigo_runtime::{RuntimePlugin, ServiceRegistry};

use crate::commands::IngameEditorConsoleCommandHandler;
use crate::state::IngameEditorState;
use amigo_editor_api::{EditorCommandProviderRegistry, EditorRuntimeApplyProviderRegistry};

pub struct IngameEditorPlugin {
    enabled: bool,
}

impl IngameEditorPlugin {
    pub fn new(enabled: bool) -> Self {
        Self { enabled }
    }
}

impl RuntimePlugin for IngameEditorPlugin {
    fn name(&self) -> &'static str {
        "amigo-editor-ingame"
    }

    fn register(&self, registry: &mut ServiceRegistry) -> AmigoResult<()> {
        registry.register(IngameEditorState::new(self.enabled))?;
        if !registry.has::<EditorCommandProviderRegistry>() {
            registry.register(EditorCommandProviderRegistry::default())?;
        }
        if !registry.has::<EditorRuntimeApplyProviderRegistry>() {
            registry.register(EditorRuntimeApplyProviderRegistry::default())?;
        }

        if let Some(console_registry) =
            registry.resolve::<amigo_console_api::RuntimeConsoleCommandRegistry>()
        {
            amigo_console_api::register_runtime_console_command_handler(
                console_registry.as_ref(),
                IngameEditorConsoleCommandHandler,
            );
        } else {
            let console_registry = amigo_console_api::RuntimeConsoleCommandRegistry::default();
            amigo_console_api::register_runtime_console_command_handler(
                &console_registry,
                IngameEditorConsoleCommandHandler,
            );
            registry.register(console_registry)?;
        }

        Ok(())
    }
}
