//! Startup orchestration helpers for app-specific bridges.
//! This module wires auxiliary subsystems into the main runtime bootstrap path.

use super::*;
use crate::runtime_context::RuntimeContext;
use amigo_runtime_bundles::{AudioCommandQueue, AudioStateService};
use amigo_session::RuntimeSession;

mod audio_bridge;
mod console_bridge;

pub(crate) use audio_bridge::process_audio_command;
pub(crate) use console_bridge::handle_console_command;

pub(crate) fn request_asset_reload(
    asset_catalog: &AssetCatalog,
    asset_key: &str,
    priority: AssetLoadPriority,
    dev_console_state: &DevConsoleState,
) {
    match amigo_devtools::commands::request_asset_reload(asset_catalog, asset_key, priority) {
        amigo_console_api::ConsoleCommandResult::Ok(message)
        | amigo_console_api::ConsoleCommandResult::Error(message) => {
            dev_console_state.write_line(message);
        }
        amigo_console_api::ConsoleCommandResult::Unknown(raw) => {
            dev_console_state.write_line(format!("unknown command: {raw}"));
        }
        amigo_console_api::ConsoleCommandResult::Silent => {}
    }
}

const MAX_PLACEHOLDER_BRIDGE_PASSES: usize = 16;
const MAX_RUNTIME_STABILIZATION_PASSES: usize = 16;

// Internal migration seam. New host/session code should use
// `stabilize_runtime_for_session` so lifecycle state remains visible through
// `RuntimeSession`.
pub(crate) fn stabilize_runtime(runtime: &Runtime) -> AmigoResult<PlaceholderBridgeSummary> {
    stabilize_runtime_with_scene_session(runtime, None)
}

pub(crate) fn stabilize_runtime_for_session(
    session: &RuntimeSession,
) -> AmigoResult<PlaceholderBridgeSummary> {
    stabilize_runtime_with_scene_session(session.runtime(), Some(session))
}

pub(crate) fn stabilize_runtime_queues(runtime: &Runtime) -> AmigoResult<PlaceholderBridgeSummary> {
    stabilize_runtime_queues_with_scene_session(runtime, None)
}

pub(crate) fn stabilize_runtime_queues_for_session(
    session: &RuntimeSession,
) -> AmigoResult<PlaceholderBridgeSummary> {
    stabilize_runtime_queues_with_scene_session(session.runtime(), Some(session))
}

pub(crate) fn poll_runtime_hot_reload(runtime: &Runtime) -> AmigoResult<usize> {
    assets::sync_hot_reload_watches(runtime)?;
    assets::queue_hot_reload_changes(runtime)
}

fn stabilize_runtime_with_scene_session(
    runtime: &Runtime,
    session: Option<&RuntimeSession>,
) -> AmigoResult<PlaceholderBridgeSummary> {
    let mut summary = PlaceholderBridgeSummary::default();

    for _ in 0..MAX_RUNTIME_STABILIZATION_PASSES {
        merge_placeholder_bridge_summary(
            &mut summary,
            process_placeholder_bridges_with_scene_session(runtime, session)?,
        );
        assets::process_pending_asset_loads(runtime)?;
        assets::sync_hot_reload_watches(runtime)?;

        if assets::queue_hot_reload_changes(runtime)? == 0 {
            let dev_console_state = required::<DevConsoleState>(runtime)?;
            summary.console_commands = dev_console_state.command_history();
            summary.console_output = dev_console_state.output_lines();
            return Ok(summary);
        }
    }

    Err(AmigoError::Message(format!(
        "runtime stabilization exceeded the maximum of {MAX_RUNTIME_STABILIZATION_PASSES} passes"
    )))
}

fn stabilize_runtime_queues_with_scene_session(
    runtime: &Runtime,
    session: Option<&RuntimeSession>,
) -> AmigoResult<PlaceholderBridgeSummary> {
    let mut summary = PlaceholderBridgeSummary::default();

    for _ in 0..MAX_RUNTIME_STABILIZATION_PASSES {
        merge_placeholder_bridge_summary(
            &mut summary,
            process_placeholder_bridges_with_scene_session(runtime, session)?,
        );
        assets::process_pending_asset_loads(runtime)?;

        if required::<AssetCatalog>(runtime)?
            .pending_loads()
            .is_empty()
        {
            let dev_console_state = required::<DevConsoleState>(runtime)?;
            summary.console_commands = dev_console_state.command_history();
            summary.console_output = dev_console_state.output_lines();
            return Ok(summary);
        }
    }

    Err(AmigoError::Message(format!(
        "runtime queue stabilization exceeded the maximum of {MAX_RUNTIME_STABILIZATION_PASSES} passes"
    )))
}

fn merge_placeholder_bridge_summary(
    target: &mut PlaceholderBridgeSummary,
    update: PlaceholderBridgeSummary,
) {
    target
        .processed_script_commands
        .extend(update.processed_script_commands);
    target
        .processed_audio_commands
        .extend(update.processed_audio_commands);
    target
        .processed_scene_commands
        .extend(update.processed_scene_commands);
    target
        .processed_script_events
        .extend(update.processed_script_events);
    target.console_commands = update.console_commands;
    target.console_output = update.console_output;
}

// Internal migration seam. New host/session code should use
// `process_placeholder_bridges_for_session` so lifecycle state remains visible
// through `RuntimeSession`.
#[allow(dead_code)]
pub(crate) fn process_placeholder_bridges(
    runtime: &Runtime,
) -> AmigoResult<PlaceholderBridgeSummary> {
    process_placeholder_bridges_with_scene_session(runtime, None)
}
#[allow(dead_code)]
pub(crate) fn process_placeholder_bridges_for_session(
    session: &RuntimeSession,
) -> AmigoResult<PlaceholderBridgeSummary> {
    process_placeholder_bridges_with_scene_session(session.runtime(), Some(session))
}

fn process_placeholder_bridges_with_scene_session(
    runtime: &Runtime,
    session: Option<&RuntimeSession>,
) -> AmigoResult<PlaceholderBridgeSummary> {
    let ctx = RuntimeContext::new(runtime);
    let script_command_queue = ctx.required::<ScriptCommandQueue>()?;
    let script_event_queue = ctx.required::<ScriptEventQueue>()?;
    let script_lifecycle_state = ctx.required::<ScriptLifecycleState>()?;
    let script_runtime = ctx.required::<ScriptRuntimeService>()?;
    let dev_console_queue = ctx.required::<DevConsoleQueue>()?;
    let dev_console_state = ctx.required::<DevConsoleState>()?;
    let scene_command_queue = ctx.required::<SceneCommandQueue>()?;
    let scene_service = ctx.required::<SceneService>()?;
    let scene_transition_service = ctx.required::<SceneTransitionService>()?;
    let audio_command_queue = ctx.required::<AudioCommandQueue>()?;
    let audio_state_service = ctx.required::<AudioStateService>()?;
    let _diagnostics = ctx.required::<RuntimeDiagnostics>()?;
    let launch_selection = ctx.required::<LaunchSelection>()?;
    let mod_catalog = ctx.required::<ModCatalog>()?;

    let mut summary = PlaceholderBridgeSummary::default();

    for _ in 0..MAX_PLACEHOLDER_BRIDGE_PASSES {
        let mut made_progress = false;

        let script_commands = script_command_queue.drain();
        if !script_commands.is_empty() {
            made_progress = true;
        }
        for command in script_commands {
            summary
                .processed_script_commands
                .push(crate::app_helpers::format_script_command(&command));
            match session {
                Some(session) => {
                    super::script_runtime::dispatch_script_command_for_session(session, command)?
                }
                None => {
                    super::script_runtime::dispatch_script_command_with_runtime(runtime, command)?;
                }
            }
        }

        let console_commands = dev_console_queue.drain();
        if !console_commands.is_empty() {
            made_progress = true;
        }
        for command in console_commands {
            handle_console_command(runtime, command);
        }

        let script_events = script_event_queue.drain();
        if !script_events.is_empty() {
            made_progress = true;
        }
        for event in script_events {
            summary
                .processed_script_events
                .push(crate::app_helpers::format_script_event(&event));
            for command in
                scene_transition_service.observe_script_event(&event.topic, &event.payload)
            {
                scene_command_queue.submit(command);
            }
            crate::event_pipeline::run_event_pipelines_for_event(runtime, &event)?;
            crate::scripting_runtime::dispatch_script_event_to_active_scripts(
                script_runtime.as_ref(),
                mod_catalog.as_ref(),
                launch_selection.as_ref(),
                scene_service.as_ref(),
                &event,
            )?;
        }

        let audio_commands = audio_command_queue.drain();
        if !audio_commands.is_empty() {
            made_progress = true;
        }
        for command in audio_commands {
            summary
                .processed_audio_commands
                .push(amigo_runtime_bundles::format_audio_command(&command));
            process_audio_command(
                command,
                audio_state_service.as_ref(),
                dev_console_state.as_ref(),
            );
        }

        let scene_commands = scene_command_queue.drain();
        if !scene_commands.is_empty() {
            made_progress = true;
        }
        for command in scene_commands {
            summary
                .processed_scene_commands
                .push(amigo_scene::format_scene_command(&command));
            if let Some(session) = session {
                super::scene_runtime::apply_scene_command_for_session(session, command)?;
            } else {
                super::scene_runtime::apply_scene_command(runtime, command)?;
            }
        }

        if scene_command_queue.pending().is_empty()
            && crate::scripting_runtime::sync_active_scene_script_lifecycle(
                scene_service.as_ref(),
                script_lifecycle_state.as_ref(),
                script_runtime.as_ref(),
                mod_catalog.as_ref(),
                launch_selection.as_ref(),
            )?
        {
            crate::scripting_runtime::refresh_active_scripts_runtime_view(runtime)?;
            made_progress = true;
        }

        if made_progress {
            amigo_runtime_bundles::tick_ui_bindings(runtime)?;
        }

        if !made_progress {
            break;
        }
    }

    if !script_command_queue.pending().is_empty()
        || !script_event_queue.pending().is_empty()
        || !dev_console_queue.pending().is_empty()
        || !audio_command_queue.snapshot().is_empty()
        || !scene_command_queue.pending().is_empty()
    {
        return Err(AmigoError::Message(format!(
            "placeholder bridge exceeded the maximum of {MAX_PLACEHOLDER_BRIDGE_PASSES} orchestration passes"
        )));
    }

    summary.console_commands = dev_console_state.command_history();
    summary.console_output = dev_console_state.output_lines();

    Ok(summary)
}
