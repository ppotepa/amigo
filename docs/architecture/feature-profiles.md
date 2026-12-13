# Feature profiles and crate boundaries

## Cargo features

`crates/runtime/bundles` (`amigo-runtime-bundles`) and `crates/apps/app` (`amigo-app`) share the same feature names; `app` forwards each to `bundles`.

| Feature | Adds |
|---|---|
| `devtools` | `amigo-devtools`: dev console, debug overlay |
| `editor` | implies `devtools`; in-game editor, authoring, panels (egui), Rhai editor bindings |
| `npr` | `amigo-render-npr`, `amigo-render-wgpu-npr` (world pass extension), NPR playground plugin |
| `playground` | playground native/API/Tauri host, render and scripting playground support |
| `full` | `editor` + `npr` + `playground`; the default |

`amigo-launcher` has `default = ["full"]`, `editor`, `full` and `game`. `game` is an empty feature: build with `--no-default-features --features game` for a player build without the editor, devtools, NPR, playground or Tauri.

## Boundaries that make the profiles possible

- `amigo-render-api` has no NPR types. Domains attach per-frame data through `RenderPacketExtensions` (type-keyed slot); `amigo-render-wgpu` exposes `WgpuWorldPassExtension`, which `amigo-render-wgpu-npr` implements. The generic world pass knows nothing about NPR commands.
- `amigo-overlay-api`: render-output traits (`DebugOverlayRenderOutput`, `DevConsoleOverlayRenderOutput`, `EditorOverlayRenderOutput`), overlay UI documents and `EmergencyNoticeService`. The renderer depends on it, not on devtools or the editor.
- `amigo-console-api`: console command contracts (`ConsoleCommandSpec`, `ConsoleCommandRegistry`, `RuntimeConsoleCommandHandler`). Plugins register commands here, never in `amigo-devtools`.
- `amigo-editor-api`: capability, command and runtime-apply provider registries. Plugins register editor providers here, never in `amigo-editor-ingame`.
- Scripting: plugins install Rhai namespaces through the `rhai-api` registry; `crates/scripting` does not depend on plugins.

## Architecture lint

`.architecture-lint.toml` (checked by `scripts/architecture-lint.py`) holds 11 `[[forbid]]` rules:

1. `apps/app` -> `plugins/` (compose through `runtime/bundles`)
2. `engine/` -> `apps/`
3. `render-api` -> `render-wgpu`
4. `render-api` -> `plugins/`
5. `render-wgpu` -> `plugins/`
6. `plugins/` -> `apps/`
7. `plugins/` -> `render-wgpu`
8. `plugins/` -> `editor-ingame`
9. `plugins/` -> `devtools`
10. `scripting/` -> `plugins/`
11. `plugins/` -> `plugins/`, with an `allow` list

Allowed plugin -> plugin edges (the camera family is one design unit; gameplay composes effects):

- `gameplay/behavior` -> `camera/camera-core`, `vfx/particles-2d`, `camera/shutter-motion`
- `camera/camera-core` -> `camera/camera-optics`, `camera/camera-profiles`
- `camera/focus-depth` -> `camera/camera-core`
- `camera/camera-optics` -> `camera/camera-profiles`

Any other plugin-to-plugin dependency must go through an engine `*-api` crate or a registry.
