use std::sync::Arc;

use amigo_core::AmigoResult;
use amigo_runtime::Runtime;
use amigo_scripting_api::DevConsoleState;

use crate::{
    ConsoleCommandDescriptor, ConsoleCommandRegistry, ConsoleCommandResult, ConsoleCommandSchema,
    ConsoleCommandSpec, ParsedConsoleCommand,
};

pub trait RuntimeConsoleCommandHandler: Send + Sync {
    fn name(&self) -> &'static str;

    fn descriptors(&self) -> Vec<ConsoleCommandDescriptor>;

    fn schemas(&self) -> Vec<ConsoleCommandSchema> {
        Vec::new()
    }

    fn can_handle(&self, command: &ParsedConsoleCommand) -> bool;

    fn handle(
        &self,
        ctx: &DevConsoleCommandContext<'_>,
        command: ParsedConsoleCommand,
    ) -> ConsoleCommandResult;
}

impl<T> ConsoleCommandSpec for T
where
    T: RuntimeConsoleCommandHandler + ?Sized,
{
    fn name(&self) -> &'static str {
        RuntimeConsoleCommandHandler::name(self)
    }

    fn descriptors(&self) -> Vec<ConsoleCommandDescriptor> {
        RuntimeConsoleCommandHandler::descriptors(self)
    }

    fn schemas(&self) -> Vec<ConsoleCommandSchema> {
        RuntimeConsoleCommandHandler::schemas(self)
    }

    fn can_handle(&self, command: &ParsedConsoleCommand) -> bool {
        RuntimeConsoleCommandHandler::can_handle(self, command)
    }
}

pub type RuntimeConsoleCommandRegistry = ConsoleCommandRegistry<dyn RuntimeConsoleCommandHandler>;

pub fn register_runtime_console_command_handler<H>(
    registry: &RuntimeConsoleCommandRegistry,
    handler: H,
) where
    H: RuntimeConsoleCommandHandler + 'static,
{
    registry.register_arc(Arc::new(handler));
}

pub struct DevConsoleCommandContext<'a> {
    pub runtime: &'a Runtime,
    pub console: &'a DevConsoleState,
    pub registry: &'a RuntimeConsoleCommandRegistry,
}

impl<'a> DevConsoleCommandContext<'a> {
    pub fn required<T: Send + Sync + 'static>(&self) -> AmigoResult<Arc<T>> {
        self.runtime.required::<T>()
    }
}
