mod command_runtime;
mod completion;
mod console;
mod registry;

pub use command_runtime::{
    DevConsoleCommandContext, RuntimeConsoleCommandHandler, RuntimeConsoleCommandRegistry,
    register_runtime_console_command_handler,
};
pub use completion::{
    ConsoleCompletionContext, ConsoleCompletionEdit, ConsoleCompletionKind,
    ConsoleCompletionProvider, ConsoleCompletionProviderRegistry, ConsoleCompletionSnapshot,
    ConsoleCompletionSuggestion, ConsoleRhaiSymbol, ConsoleRhaiValueKind,
};
pub use console::{
    ConsoleArgKind, ConsoleArgSpec, ConsoleCommandDescriptor, ConsoleCommandForm,
    ConsoleCommandResult, ConsoleCommandSchema, ParsedConsoleCommand, parse_console_command,
};
pub use registry::{ConsoleCommandRegistry, ConsoleCommandSpec};
