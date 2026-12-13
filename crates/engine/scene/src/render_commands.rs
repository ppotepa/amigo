use amigo_2d_spatial::RenderDepth2dSceneCommand;
use amigo_assets::AssetKey;
use amigo_camera::RenderContributions2dSceneCommand;
use amigo_math::{ColorRgba, Transform3, Vec2, Vec3};

use crate::*;

include!("render_commands/render_2d.rs");
include!("render_commands/physics_2d.rs");
include!("render_commands/physics_3d.rs");
include!("render_commands/motion_2d.rs");
include!("render_commands/render_3d.rs");
