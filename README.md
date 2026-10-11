# Amigo
![Amigo header preview](docs/demo.png)

Amigo is a mod-first Rust monorepo for a 2D/3D runtime engine, launcher, and in-game tooling.

## Status

Work in progress and under active refactoring. The runtime, launcher, rendering backend, and in-game editor tooling are present; the in-game editor remains a development/mockup workflow, not a complete content-authoring pipeline. See [PROJECT.md](PROJECT.md) for the maintained project-state overview and architecture risks.

The workspace uses Rust edition 2024 and declares a minimum Rust version of 1.85.

## Clone and initialize

`crates/tools/amigo-codemap` is a Git submodule and a workspace member. Clone recursively:

```sh
git clone --recurse-submodules https://github.com/ppotepa/amigo.git
cd amigo
```

For an existing clone, initialize the submodule before running Cargo workspace commands:

```sh
git submodule update --init --recursive
```

## Third-party notices

Open-source attribution and bundled third-party license notices live in
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## Repository map (short)

```text
crates/
  apps/
    app/                 Runtime host / game application
    launcher/            TUI launcher

  foundation/            Core shared types and utilities
  engine/                Scene, runtime, input, audio, rendering APIs and devtools
  platform/              Host backends and platform adapters
  scripting/             Rhai integration and scripting interfaces
  2d/                    2D rendering/domain crates
  3d/                    3D rendering/domain crates
  ui/                    Shared UI runtime + layout kernel
  audio/                 Audio API and implementations
  tools/                 Developer tools

mods/                    Runtime content (core, rotten-club, playground-2d-particles, ...)
```

## Current architecture snapshot

```text
apps/app                 = thin host
runtime/bundles          = runtime composition + backend bridges
engine/devtools          = dev console, debug overlay, diagnostics
engine/editor-api        = editor contracts for inspection, commands and previews
engine/editor-session    = editor session/document and undo-redo models
engine/editor-authoring  = lazy authoring graph (dev/editor tooling)
engine/editor-ingame     = runtime in-game editor mockup
ui/layout                = shared layout kernel (amigo-ui-layout)
ui/core                  = runtime UI state/events/bindings
engine/render-wgpu       = rendering + overlay primitives (uses layout kernel)
```

`amigo-ui-layout` is the single source of truth for UI layout flow/measure/hit-test.
Both `amigo-ui` and `render-wgpu` adapt their node trees into this kernel.

## Running the project

### 1. Build app + launcher

From repo root:

```sh
cargo check -p amigo-app
cargo check -p amigo-launcher
```

### 2. Run launcher + runtime

```sh
# launcher (TUI)
cargo run -p amigo-launcher

# direct launch example (hosted mode)
cargo run -p amigo-launcher -- --hosted --mod=rotten-club --scene=main-menu

# direct runtime (without launcher)
cargo run -p amigo-app -- --hosted --mods-root mods --mod=rotten-club --scene=main-menu
```

### 3. Run in-game editor mode

```sh
cargo run -p amigo-app -- --editor
```

`--editor` implies hosted + dev-mode defaults and starts with:

- mod: `rotten-club`
- scene: `main-menu`
- in-game editor overlay enabled

## Recommended day-to-day commands

```sh
# targeted checks
cargo check -p amigo-app
cargo check -p amigo-launcher
cargo check -p amigo-ui
cargo check -p amigo-render-wgpu

# targeted tests
cargo test -p amigo-ui layout
cargo test -p amigo-render-wgpu ui_overlay::tests::layout
cargo test -p amigo-editor-ingame
```

Codemap helpers are available as `./scripts/codemap.sh` on Linux/macOS and `./scripts/codemap.ps1` in PowerShell.

## Repository media policy

Keep large animations and captures out of the Git working tree. Publish large demos as release or external artifacts and link to them from documentation. CI rejects tracked working-tree files larger than 10 MiB.

## Good first files to explore

- `crates/apps/launcher/src/main.rs` — launcher argument parsing + profiles
- `crates/apps/app/src/main.rs` — bootstrap settings for app runtime
- `crates/apps/app/src/bootstrap.rs` — runtime composition seam in app host
- `crates/runtime/bundles/` — composed runtime capability bundles
- `crates/ui/layout/` — shared layout kernel
- `crates/ui/core/src/runtime_ui.rs` — UI input/binding runtime loop
- `crates/engine/render-wgpu/src/ui_overlay/` — overlay layout adapters + primitives
- `crates/engine/editor-authoring/` — authoring scene graph service/cache
- `crates/engine/editor-ingame/` — in-game editor overlay/input/properties

## Notes

- There is no standalone desktop editor app in this repository at the moment.
- `editor-api` and `editor-session` provide contracts and session models; they do not implement a complete standalone editor.
- In-game editor is runtime/mock oriented (no YAML save pipeline yet).
