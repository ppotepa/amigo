# Gamepad input (ADR E2)

Status: Proposed.

## Context

- `amigo-input-api` (`crates/platform/input-api/src/lib.rs`): `KeyCode`, `MouseButton`, `InputEvent`,
  `InputModifiers`, and `InputState` (key/mouse/cursor/wheel state, `clear_frame_transients`). No gamepad concept.
- `amigo-input-winit` (`crates/platform/input-winit/src/lib.rs`): translates winit events into `InputState`. Depends on `winit` only.
- `amigo-input-actions` (`crates/engine/input-actions/src/lib.rs`): `InputActionMap { id, actions: BTreeMap<InputActionId, InputActionBinding> }`,
  `InputActionBinding::{Axis{positive,negative: Vec<KeyCode>}, Button{pressed: Vec<KeyCode>}}`, `InputActionService::{axis,down,pressed}`.
  Bindings are keyboard-only.
- `gilrs` is not in the workspace.

## Decision

1. Extend `amigo-input-api` (backend-neutral, no new deps): `GamepadId(u32)`, `GamepadButton` (south/east/west/north,
   shoulders, triggers, dpad, start/select, sticks), `GamepadAxis` (left/right stick x/y, triggers), and in `InputState`:
   `set_gamepad_button`, `set_gamepad_axis`, `is_gamepad_down`, `gamepad_axis`, `connected_gamepads`, plus
   `InputEvent::GamepadConnected/Disconnected`. Transients (`was_pressed`) cleared by the existing `clear_frame_transients`.
2. Backend: new crate `crates/platform/input-gilrs` (`amigo-input-gilrs`), not inside `input-winit`, so winit stays
   a windowing concern and the dependency is optional. It polls `gilrs::Gilrs::next_event` once per host frame
   (before `SystemPhase::PreUpdate` in `tick_host_frame`, `crates/apps/app/src/host_runtime.rs`) and writes to `InputState`.
3. Hot-plug: connect/disconnect events update `connected_gamepads` and emit `InputEvent`; the first connected pad is
   "player 1" until the game assigns others. Bindings reference pads by slot, not by device id.
4. Mapping: add `InputActionBinding` variants `GamepadAxis { axis, deadzone, invert }` and `GamepadButton { buttons }`
   (and allow a binding list so a map can combine keys and pad). `InputActionService::axis` returns the value with
   the largest magnitude across sources, deadzone applied radially for sticks. Scene YAML for action maps gains the
   same fields, parsed next to `parse_key_code`.
5. Cargo: feature `gamepad` on `amigo-app` (`gamepad = ["dep:amigo-input-gilrs"]`), default-on in `full`, and
   opt-in for the `game` profile of the launcher. Without it, gamepad API types exist but never receive data.

## Consequences

- Games write one action map for keyboard and pad; no per-device code in scripts.
- `InputActionBinding` gains non-`Eq` data (f32 deadzone): the derive must drop `Eq` or use fixed-point.
- gilrs needs platform libs on Linux (udev); the feature keeps this out of default CI jobs.
- Rebinding UI and rumble are out of scope (separate ADR).

## Alternatives

- Put gilrs into `input-winit`: fewer crates, but ties pad lifetime to the window backend and forces the dep on all builds.
- SDL2 gamecontroller: better mapping database, heavy native dependency.
- winit gamepad: not available.

## Plan

1. `amigo-input-api`: gamepad types, `InputState` storage and events, unit tests.
2. `amigo-input-actions`: new bindings, deadzone, merge rule, YAML parsing, tests with a fake `InputState`.
3. `amigo-input-gilrs`: new crate, poll function, hot-plug handling, button/axis mapping table.
4. `amigo-app`: feature `gamepad`, call poll in `tick_host_frame`; `amigo-launcher` feature pass-through.
5. `amigo-devtools`: input debug panel shows connected pads (`record_input_snapshot` in `debug_overlay_service.rs`).
