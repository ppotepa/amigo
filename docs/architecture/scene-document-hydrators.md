# Scene document hydrators (ADR)

Status: accepted (option A), implemented. Contract in `amigo-scene` `document_hydrator.rs`; hydrators in `amigo-2d-composition` (order 10), `light-2d` (order 20) and 2D physics `collision_event_hydrator.rs` (order 30).

## Problem (historical)

Before this change `crates/engine/scene/src/hydration/plan.rs` called `hydrate_visual2d` once per
scene, before the entity loop. It reads `document.visual2d` and emits commands
for domains that `scene` should not own: DepthSpace2d, RenderLayer2d (N),
LightRoute2d (N), LightGroup2d (N). Plugin component hydrators
(`component_hydrator_registry.rs`) run per entity component only, so a
document-level section has no plugin-owned path.

Goal: domain plugins hydrate their own document sections. `scene` keeps only
the neutral loop and the post-fx tail (`plan.rs` post-fx part stays for now).

## Contract

In `crates/engine/scene`:

```rust
pub struct SceneDocumentHydrationContext<'a> {
    pub source_mod: &'a str,
    pub document: &'a SceneDocument,
    pub commands: &'a mut Vec<SceneCommand>,
}

pub trait SceneDocumentHydrator: Send + Sync {
    fn id(&self) -> &'static str;
    fn order(&self) -> i32;
    fn hydrate_document(
        &self,
        ctx: &mut SceneDocumentHydrationContext<'_>,
    ) -> SceneDocumentResult<()>;
}

pub struct SceneDocumentHydratorRegistry { /* Vec<Arc<dyn ...>>, sorted by (order, id) */ }
pub fn register_scene_document_hydrator(
    registry: &mut ServiceRegistry,
    hydrator: impl SceneDocumentHydrator + 'static,
) -> AmigoResult<()>;
```

Rules:

- The registry is a runtime service, created on first registration
  (resolve, else register), so plugin order does not matter.
- Duplicate `id` is an error, not an overwrite.
- A hydrator reads the document and appends commands. It must not read
  other hydrators' output and must not mutate the document.
- Ids are plain names without ordering prefixes, for example `composition`,
  `light-2d`. Ids must be unique across all hydrators.
- Run order is explicit: `order()` returns an `i32`. Hydrators run in
  ascending `(order, id)`; the id only breaks ties between equal orders.
  Current values: `composition` = 10, `light-2d` = 20, collision event rules = 30 (constants `*_DOCUMENT_HYDRATOR_ORDER` next to each hydrator).

## Call point and ordering

- Called in `build_scene_hydration_plan_with_component_hydrators`, exactly
  where `hydrate_visual2d` used to be called: once per scene, before the entity
  loop. Document commands therefore precede entity commands (unchanged).
- Hydrators run in ascending `(order, id)` order (the registry keeps its
  list sorted on each registration). Within the
  composition hydrator the existing order is kept: Visual2dSpatial before
  RenderLayer2d.
- The post-fx tail (`plan.rs` post-fx part) is untouched by this ADR and runs
  where it runs today.
- `graph/build.rs` reads the document, not commands, and is unaffected.

## Path without a registry

`build_scene_hydration_plan` (no registries) is used by scene unit tests.
Two options:

### Option A - no registry, no document sections

Without a registry the document hydrators do not run. Visual2d-derived
commands are absent from plans built by `build_scene_hydration_plan`. Tests
that assert such commands are moved to the plugin crates or to
`amigo-app` tests that build the plan through the runtime.

- Pro: `scene` stays free of plugin knowledge; no test-only plugin
  dependency in `scene`; minimal API change (signature unchanged).
- Con: the no-registry path silently produces a smaller plan. This is
  acceptable only because the path is test-only; document it on the function.

### Option B - registry mandatory

`build_scene_hydration_plan` takes the registry (and schemas) as required
arguments; `Option<&Registry>` goes away from the `..._with_component_hydrators`
signature.

- Pro: one path, no silent difference between tests and runtime.
- Con: every scene test must construct a registry; composition and light-2d
  hydrators live in plugin crates that depend on `scene`, so `scene` tests
  cannot register them without a dev-dependency cycle. Tests would need test
  hydrators or relocation anyway. Large churn (about 30 call sites).

## Decision

Option A (chosen). It matches the target direction (scene is neutral, plugins own
domain output) and avoids the dev-dependency cycle B forces. The behaviour
difference is confined to tests, and the existing hydration tests do not
assert visual2d commands (no `visual2d`, `RenderLayer2d`, `DepthSpace2d`,
`LightRoute2d` or `LightGroup2d` match in `hydration/tests`), so the cost is
low. Runtime coverage remains in `amigo-app` scene loading tests.

## Test impact

Option A, edits made or expected:

- `crates/engine/scene/src/hydration/tests/plans.rs` - add the C4 test with a
  test hydrator (through `..._with_component_hydrators`); other tests unchanged.
- Visual2d assertions, if found during C5/C6, move to
  `crates/2d/composition` and `plugins/lighting/light-2d` tests.
- `crates/apps/app/src/tests/scene_loading_tests/twod.rs` - already resolves
  `RenderLayer2dSceneService` and `LightGroup2dSceneService` via the runtime;
  becomes the end-to-end check for hydrator registration.
- `crates/apps/app/src/render_runtime/tests.rs`,
  `crates/apps/app/src/tests/render_runtime_tests.rs`,
  `crates/apps/app/src/tests/particles_tests/showcase.rs`,
  `crates/apps/app/src/script_runtime/test_helpers.rs` - verify only; they
  reference visual2d-related types and must keep passing.

Option B additionally touches every caller of `build_scene_hydration_plan`:
`hydration/tests/{plans,runtime,ui}.rs`,
`hydration/tests/behavior/{menu_state,motion,particles,projectile_camera,sidescroller,transitions,ui_theme}.rs`,
`hydration/mod.rs` exports, and `plan.rs`.

## Out of scope

Moving the types (C5, C6), `LightMap2DSource` (C8), post-fx tail.

Hydration helpers shared by hydrators (transform, vector, curve and colour conversions) live in `amigo_scene::hydration_support`; see `component-metadata.md`.



