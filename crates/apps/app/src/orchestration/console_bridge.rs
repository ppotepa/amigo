use super::*;

#[cfg(feature = "devtools")]
pub(crate) fn handle_console_command(
    runtime: &Runtime,
    command: amigo_scripting_api::DevConsoleCommand,
) {
    amigo_devtools::dispatch_console_command(runtime, command);
}

/// The game profile has no developer console: queued commands are discarded.
#[cfg(not(feature = "devtools"))]
pub(crate) fn handle_console_command(
    _runtime: &Runtime,
    _command: amigo_scripting_api::DevConsoleCommand,
) {
}
