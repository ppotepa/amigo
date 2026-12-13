//! Behavior graph and state orchestration for authored gameplay logic.
//! It stores behavior definitions and runtime state consumed by app systems and scripting.

mod component_metadata;
mod runtime_capabilities;
mod scene;
mod scene_command;
pub mod scripting;
mod systems;

use std::collections::BTreeMap;
use std::sync::Mutex;

use amigo_core::AmigoResult;
use amigo_fx::ColorRamp;
use amigo_math::Curve1d;
use amigo_runtime::{RuntimePlugin, ServiceRegistry};

pub use component_metadata::*;
pub use runtime_capabilities::*;
pub use scene::*;
pub use scene_command::*;
pub use systems::*;

include!("behavior/model.rs");
include!("behavior/service.rs");
include!("behavior/reset.rs");
include!("behavior/plugin.rs");

#[cfg(test)]
include!("behavior/tests.rs");
