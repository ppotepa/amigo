# Frame profiling markers (ADR E4)

Status: Proposed.

## Context

- The host frame is `tick_host_frame` in `crates/apps/app/src/host_runtime.rs`:
  `clock.begin_host_frame` -> `SystemPhase::PreUpdate` -> N x `Update` (fixed simulation ticks) -> `pump_runtime` ->
  `PostUpdate` -> `poll_hot_reload`; then `render_or_present_frame` (render extraction through
  `crate::render_runtime::build_render_frame_for_session`, wgpu present) and `clear_host_frame_transients`.
  A second loop exists in `scene_preview.rs` (`tick_runtime_frame`).
- `amigo-session` has `PerformanceMetric` (`FrameCpuMillis`, `RenderExtractionMillis`, ... in `performance.rs`) used for budgets, and
  `RuntimeFrameClockSnapshot` (`frame_clock.rs`).
- Overlay: `DebugOverlayService` (`crates/engine/devtools/src/debug_overlay_service.rs`) already records render, scheduling,
  frame clock, audio, input and particle snapshots; widgets are drawn via `amigo-overlay-api` (`UiOverlayDocument`).
- The `tracing` crate is not a dependency anywhere in the workspace today.
- Features: `amigo-app` has `devtools` (see `crates/apps/app/Cargo.toml`); the launcher `game` feature is an empty player build
  without editor or devtools.

## Decision

1. Add `tracing` (workspace dep) to the crates that own a phase. Instrumentation goes through one macro
   `frame_span!(Phase::X)` in `amigo-session` (new `profiling.rs`), which expands to
   `tracing::trace_span!("frame_phase", phase = "...")` only when `cfg(feature = "profiling")`, and to nothing otherwise.
2. Phases marked: `host_frame` (root), `pre_update`, `simulation_tick`, `pump_runtime`, `post_update`, `hot_reload`,
   `render_extract`, `render_submit`, `present`, plus `scene_hydration` and `scripts` as children where cheap to attach.
3. Feature `profiling` is off by default and not part of `game`. `devtools` implies `profiling` in `amigo-app`.
   Zero cost in `game`: no `tracing` call sites are compiled and `tracing` is not linked (it is `optional = true`).
4. Collection: `amigo-devtools` provides a small `tracing_subscriber::Layer` (`FramePhaseLayer`) that accumulates
   per-phase microseconds for the current frame into a fixed array and publishes a `FramePhaseSnapshot` to
   `DebugOverlayService::record_frame_phases` once per frame. No allocation in the hot path.
5. Overlay: a new `DebugOverlayPanel::FramePhases` renders a stacked bar and per-phase ms through `amigo-overlay-api`
   widgets, with last/avg/max over 120 frames. External profilers (tracy, chrome trace) attach as extra subscribers via
   the `profiling-export` sub-feature.
6. `PerformanceMetric::FrameCpuMillis` is fed from the root span so budgets and overlay agree.

## Consequences

- One extra dependency, only in profiling builds; CI gets a `--features profiling` check job.
- Spans in `scene_preview.rs` and the playground loop must use the same macro to stay comparable.
- Span overhead (~100 ns each) is acceptable in dev builds and absent in `game`.
- Nested phases must not double count: the layer reports self time and total time separately.

## Alternatives

- Hand-rolled `Instant` timers writing to `PerformanceMetric`: no tooling ecosystem, manual plumbing per phase.
- `puffin` or `tracy-client` directly: powerful, but a bespoke API in every crate; `tracing` lets us swap collectors.
- Always-on spans with a filter: nonzero cost in `game`, violates the profile rule.

## Plan

1. `amigo-session`: `profiling.rs` with `frame_span!` macro and `Phase` enum; feature `profiling`.
2. `amigo-app`: instrument `tick_host_frame`, `render_or_present_frame`, `scene_preview.rs`; feature wiring (`devtools` -> `profiling`).
3. `amigo-runtime-bundles`: spans on render extraction and `pump_runtime` callers.
4. `amigo-devtools`: `FramePhaseLayer`, `FramePhaseSnapshot`, `DebugOverlayService::record_frame_phases`.
5. `amigo-overlay-api` consumers in devtools: `FramePhases` panel and console toggle.
6. CI: build `game` and assert `tracing` absent in `cargo tree`; build `profiling` job.
