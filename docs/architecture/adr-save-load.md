# Save/load: SaveStateProvider (ADR E1)

Status: Proposed. Depends on epic B (components have owners, so serialization is per owner).

## Context

There is no save/load today. Game-relevant state lives in several services, each with its own
in-memory shape:

- `amigo-state` (`crates/engine/state/src/state/`): `SceneStateService` (scene-scoped
  `StateKey` -> `SceneStateValue` {Bool, Int, Float, String}, plus `scene_defaults`, reset by
  `clear_scene`) and `SessionStateService` (survives scene switches; `clear`). Both are `Mutex<BTreeMap>`.
- `amigo-session` (`crates/engine/session/src`): `SceneSession`, `RuntimeFrameClockService`, replay
  (`replay.rs`). Mostly transient runtime wiring, not game progress.
- `amigo-scene` entity world and per-owner components (see `component-metadata.md`).
- Audio (`AudioStateService` bus volumes), input (`InputActionService` active map): settings, not progress.

`StateScope` currently has only `Scene`; session state has no scope tag. Nothing is versioned.
Devtools/editor persist scene *documents* (authoring), which is a different concern from play state.

## Decision

1. Trait in a low crate: `amigo-runtime` (new module `save`, no new deps; `amigo-state` already depends on it):

```rust
pub struct SaveBlob { pub schema_version: u32, pub bytes: Vec<u8> } // payload is serde_json
pub trait SaveStateProvider: Send + Sync {
    fn id(&self) -> &'static str;              // stable key, e.g. "state.session"
    fn schema_version(&self) -> u32;
    fn capture(&self) -> AmigoResult<SaveBlob>;
    fn restore(&self, blob: &SaveBlob) -> AmigoResult<()>; // migrates when blob.schema_version < current
}
pub struct SaveStateRegistry { /* Vec<Arc<dyn SaveStateProvider>>, sorted by id */ }
```

   Registered through `ServiceRegistry` like `SceneDocumentHydratorRegistry`
   (`register_save_state_provider(registry, provider)`).
2. File format: one envelope `{ format: 1, engine: "<semver>", game_mod: "...", providers: { id: {schema_version, data} } }`,
   JSON (`serde_json`, already a workspace dep) first; binary framing can replace it behind the same envelope.
   Unknown provider ids are kept and written back unchanged (forward compatibility); missing ids restore defaults.
3. Providers: `amigo-state` implements two (`state.session`, `state.scene`); scene entity state is
   provided by component owners via their plugins after epic B; audio/input settings go to a separate
   `settings` envelope, not the save slot.
4. Orchestration (`save_to_slot`, `load_from_slot`, slot list) lives in `amigo-session`, which already owns
   scene switching; it quiesces on a frame boundary (between `PostUpdate` and next `PreUpdate`).
5. Devtools/editor boundary: they may call the registry (e.g. a console command `save`/`load` in
   `amigo-devtools`), but never implement providers and never write save files themselves. The editor
   keeps its own document persistence untouched.

## Consequences

- Each owner serializes only its data; the engine stays ignorant of game schemas.
- Migration burden moves to owners (`schema_version` per provider); a golden-file test per provider is required.
- Entity ids must be stable across load: restore re-hydrates the scene document, then applies provider data.
- Scripts' own variables are only saved if they live in `SessionStateService`; this is a documented rule for modders.
- Replay (`replay.rs`) remains separate and is not a save format.

## Alternatives

- Snapshot the whole `ServiceRegistry` by reflection: couples to private layouts, no migration path.
- One central serializer in `amigo-state`: forces every owner into the state key/value shape.
- Binary-only format (bincode): smaller, but opaque to diff and migrate during development.

## Plan

1. `amigo-runtime`: `SaveStateProvider`, `SaveBlob`, `SaveStateRegistry`, envelope types + tests.
2. `amigo-state`: providers for `SessionStateService` and `SceneStateService` (needs `serde` derives on `SceneStateValue`/`StateKey`); golden tests.
3. `amigo-session`: slot orchestration, frame-boundary capture/restore, scene re-hydration order.
4. `amigo-scripting-api`/rhai bindings: `save_game(slot)`, `load_game(slot)` (script commands).
5. `amigo-devtools`: console commands `save`/`load` under the `devtools` feature.
6. Component owners (after epic B): one provider per plugin that owns persistent components.
