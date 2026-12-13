//! Scene hydration pipeline that turns authored documents into runtime work.
//! It expands document data into scene commands, events, and supporting runtime plans.

/// Shared hydration helpers used across domain-specific builders.
mod common;
/// Planning logic that turns documents into scene command batches.
mod plan;
mod post_fx;
/// Style conversion helpers used by UI and render hydration.
mod style;
/// UI hydration helpers for runtime document state.
mod ui;

pub use common::{entity_selector_from_document, scene_key_from_document};
pub use plan::{
    SceneHydrationPlan, build_scene_hydration_plan, build_scene_hydration_plan_for_runtime,
    build_scene_hydration_plan_with_registries,
};
pub use post_fx::component_post_fx_host_id;
pub use style::ui_theme_from_component;
pub use ui::ui_document_from_component;

use crate::hydration_support::{
    transform3_for_entity, transform3_from_document, transform3_from_transform2_document,
    vec2_from_document,
};
use common::*;

#[cfg(test)]
mod tests;
