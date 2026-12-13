use amigo_runtime::Runtime;
use amigo_scene::SceneService;
use amigo_scripting_api::{
    DevConsoleCommand, DevConsoleEvalResult, DevConsoleOutputLevel, DevConsoleScriptContext,
    DevConsoleState, ScriptRuntimeService,
};

use crate::{
    ConsoleCommandResult, ConsoleInputRoute, DevConsoleCommandContext,
    RuntimeConsoleCommandRegistry, parse_console_command, route_console_input,
    should_try_rhai_route,
};

pub fn dispatch_console_command(runtime: &Runtime, command: DevConsoleCommand) {
    let Ok(console) = runtime.required::<DevConsoleState>() else {
        return;
    };
    let Ok(registry) = runtime.required::<RuntimeConsoleCommandRegistry>() else {
        console.write_line("error: console command registry is not registered");
        return;
    };

    console.record_command(command.line.clone());

    let routed = route_console_input(&command.line);
    match routed.route {
        ConsoleInputRoute::Empty => return,
        ConsoleInputRoute::Rhai => {
            console.write_console_log(format!(
                "route=prefer_rhai next=eval_console source={:?}",
                routed.source
            ));
            write_console_result(console.as_ref(), eval_console_route(runtime, routed.source));
            return;
        }
        ConsoleInputRoute::Command => {}
    }

    let Some(parsed) = parse_console_command(routed.source) else {
        return;
    };
    console.write_console_log(format!(
        "route=prefer_command parsed_name={:?} args={:?}",
        parsed.name, parsed.args
    ));

    let ctx = DevConsoleCommandContext {
        runtime,
        console: console.as_ref(),
        registry: registry.as_ref(),
    };
    let result = registry
        .handler_for(&parsed)
        .map(|handler| handler.handle(&ctx, parsed.clone()))
        .unwrap_or_else(|| ConsoleCommandResult::unknown(parsed.raw.clone()));

    let result = match result {
        ConsoleCommandResult::Unknown(raw) if should_try_rhai_route(&raw) => {
            console.write_console_log(format!(
                "route=unknown_command next=eval_console raw={raw:?}"
            ));
            eval_console_route(runtime, &raw)
        }
        other => other,
    };

    write_console_result(console.as_ref(), result);
}

fn eval_console_route(runtime: &Runtime, source: &str) -> ConsoleCommandResult {
    let Some(script_runtime) = runtime.resolve::<ScriptRuntimeService>() else {
        return ConsoleCommandResult::unknown(source.to_owned());
    };

    let scene_id = runtime
        .resolve::<SceneService>()
        .and_then(|scene| scene.selected_scene())
        .map(|scene| scene.as_str().to_owned());

    let context = DevConsoleScriptContext::new(scene_id);

    match script_runtime.eval_console(context, source) {
        Ok(DevConsoleEvalResult::Unit) => ConsoleCommandResult::Silent,
        Ok(DevConsoleEvalResult::Value(value)) => ConsoleCommandResult::ok(value),
        Err(error) => ConsoleCommandResult::error(error.to_string()),
    }
}

fn write_console_result(console: &DevConsoleState, result: ConsoleCommandResult) {
    match result {
        ConsoleCommandResult::Ok(message) => {
            console.write_line_with_level(message, DevConsoleOutputLevel::Success)
        }
        ConsoleCommandResult::Error(message) => {
            console.write_line_with_level(format!("error: {message}"), DevConsoleOutputLevel::Error)
        }
        ConsoleCommandResult::Unknown(raw) => console.write_line_with_level(
            format!("unknown command: {raw}"),
            DevConsoleOutputLevel::Warning,
        ),
        ConsoleCommandResult::Silent => {}
    }
}
