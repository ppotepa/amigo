//! Behavior graph and state orchestration for authored gameplay logic.
//! It stores behavior definitions and runtime state consumed by app systems and scripting.

pub mod api;
mod component_metadata;
pub mod diagnostics;
pub mod plugin;
mod render;
mod runtime;
mod runtime_capabilities;
mod scene;
mod scene_command;
pub mod scripting;

pub use api::*;
pub use component_metadata::*;
pub use plugin::BehaviorPlugin;
pub use runtime::*;
pub use runtime_capabilities::*;
pub use scene::*;
pub use scene_command::*;
